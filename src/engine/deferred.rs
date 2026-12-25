//! Diagnostics found in pass one and emitted in pass two. Occurrences can far
//! outnumber the distinct keys of the context, so they are not kept as values.
use crate::{JsonlSink, ReportError, ValidationError, ValidationSink};
use std::{
    error::Error,
    io::{self, BufRead, BufReader, BufWriter, Seek},
};
use tempfile::SpooledTempFile;

/// Operational buffer, not a normative limit: beyond it the diagnostics move to
/// an unnamed account-private temporary file, gone with its last handle.
const IN_MEMORY: usize = 1 << 20;

/// Pass one visits traces in schema order and lines in file order, which is
/// the ratified emission order: appending already sorts.
pub(super) struct DeferredDiagnostics {
    sink: Option<JsonlSink<BufWriter<SpooledTempFile>>>,
    count: u64,
}
impl DeferredDiagnostics {
    pub fn new() -> Self {
        Self {
            sink: None,
            count: 0,
        }
    }
    pub fn count(&self) -> u64 {
        self.count
    }
    pub fn push(&mut self, error: &ValidationError) -> Result<(), ReportError> {
        self.sink
            .get_or_insert_with(|| {
                JsonlSink::new(BufWriter::new(tempfile::spooled_tempfile(IN_MEMORY)))
            })
            .on_error(error)?;
        self.count += 1; // one per input line, whose counter is checked
        Ok(())
    }
    /// Consumes the spool, decoding one diagnostic at a time.
    pub fn read(self) -> Result<DeferredReader, ReportError> {
        let reader = match self.sink {
            None => None,
            Some(sink) => {
                let mut file = sink
                    .finish()?
                    .into_inner()
                    .map_err(|e| ReportError::Write(e.into_error()))?;
                file.rewind().map_err(ReportError::Write)?;
                Some(BufReader::new(file))
            }
        };
        Ok(DeferredReader {
            reader,
            line: 0,
            buffer: Vec::new(),
        })
    }
}
pub(super) struct DeferredReader {
    reader: Option<BufReader<SpooledTempFile>>,
    line: u64,
    buffer: Vec<u8>,
}
impl DeferredReader {
    pub fn next(&mut self) -> Result<ValidationError, Box<dyn Error + Send + Sync>> {
        self.buffer.clear();
        self.line += 1;
        let read = match &mut self.reader {
            Some(reader) => reader.read_until(b'\n', &mut self.buffer)?,
            None => 0,
        };
        if read == 0 {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
        }
        Ok(crate::report::xlsx::read_canonical_diagnostic(
            &self.buffer,
            self.line,
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    fn duplicate(line: u64) -> ValidationError {
        crate::engine::error_factory::ErrorFactory {
            flow_id: &FlowId("SYNTHETIC".into()),
            schema_version: &SchemaVersion("v1".into()),
            trace_id: &TraceId("T1".into()),
            encoding: &EncodingSpec::Utf8,
        }
        .duplicate_record_key_error(
            line,
            &RecordIdentity {
                fiscal_code: Some("SINTETICO \"é\"\n".into()),
                technical_ids: [("ID".into(), "A".into())].into(),
                ..Default::default()
            },
            &ValidationCode::DuplicateRecordKey,
            1,
        )
    }

    /// T-UR-010: with one repeated key the context stays constant while the
    /// occurrences grow; beyond the buffer they are no longer held in memory,
    /// and reading them back changes nothing.
    #[test]
    fn repeated_occurrences_leave_memory_and_come_back_unchanged() {
        for (occurrences, spilled) in [(0, false), (3, false), (10_000, true)] {
            let mut deferred = DeferredDiagnostics::new();
            for line in 0..occurrences {
                deferred.push(&duplicate(line + 2)).unwrap();
            }
            assert_eq!(deferred.count(), occurrences);
            assert_eq!(
                deferred
                    .sink
                    .as_ref()
                    .is_some_and(|sink| sink.get_ref().get_ref().is_rolled()),
                spilled
            );
            let mut reader = deferred.read().unwrap();
            for line in 0..occurrences {
                assert_eq!(reader.next().unwrap(), duplicate(line + 2));
            }
            assert!(reader.next().is_err());
        }
    }
}
