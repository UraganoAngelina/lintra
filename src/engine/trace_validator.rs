//! Common streaming trace execution; Full pass-one collection is internal.
use super::{
    error_factory::ErrorFactory,
    expression_evaluator::{
        EvaluationContext, ExpressionEvaluator, LocalEvaluationContext, TruthValue,
    },
};
use crate::{
    BomPolicy, CompiledFlowSchema, CompiledRecordSchema, InputAuditSession, InputError, JoinKey,
    JoinKeyError, NewlinePolicy, RecordValidationError, RecordValidator, RecordView, TraceId,
    ValidationSink, ValidationSummaryBuilder, build_join_key, input::reader::RecordReader,
    preflight_bom,
};
use std::{
    collections::HashMap,
    error::Error,
    fmt,
    io::{BufRead, BufReader},
    path::Path,
};

/// Controlled completion is separate from technical errors and global RunStatus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceCompletion {
    Completed { count: u64 },
    Cancelled { count: u64 },
}
/// Bounded application execution uses a private result so existing public
/// TraceCompletion/TraceControl callers retain their exact unlimited contract.
pub(crate) struct TraceRunCompletion {
    pub(crate) completion: crate::domain::ExecutionStop,
    pub(crate) count: u64,
}
impl TraceRunCompletion {
    fn into_unlimited(self) -> Result<TraceCompletion, TraceValidationError> {
        use crate::domain::ExecutionStop;
        match self.completion {
            ExecutionStop::Completed => Ok(TraceCompletion::Completed { count: self.count }),
            ExecutionStop::Cancelled => Ok(TraceCompletion::Cancelled { count: self.count }),
            ExecutionStop::ErrorLimit => Err(TraceValidationError::PreviousFailure),
        }
    }
}
/// Neutral engine notifications; application maps them to ProgressEvent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceEvent {
    Started { trace_id: TraceId },
    RecordsProcessed { trace_id: TraceId, count: u64 },
    Completed { trace_id: TraceId, count: u64 },
}
/// Borrow adapters rather than importing application cancellation/progress types.
/// Callbacks are synchronous; no thread, timer or observer state is owned here.
pub struct TraceControl<'a> {
    pub is_cancelled: &'a dyn Fn() -> bool,
    pub on_event: &'a mut dyn FnMut(TraceEvent),
}
#[derive(Debug)]
pub enum TraceValidationError {
    Input(InputError),
    Record(RecordValidationError),
    PreviousFailure,
    Collection(Box<dyn Error + Send + Sync>),
}
impl fmt::Display for TraceValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Collection(_) => "raccolta dei record collegati non riuscita",
            Self::Input(_) => "lettura del tracciato non riuscita",
            Self::Record(_) => "elaborazione di un record del tracciato non riuscita",
            Self::PreviousFailure => {
                "il controllo del tracciato non può riprendere dopo un errore tecnico"
            }
        })
    }
}
impl Error for TraceValidationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Collection(e) => Some(e.as_ref()),
            Self::Input(e) => Some(e),
            Self::Record(e) => Some(e),
            Self::PreviousFailure => None,
        }
    }
}

/// One compiled trace, one reusable record buffer per invocation. Errors are
/// streamed; RecordValidator alone owns processed/valid/invalid record counts.
pub struct TraceValidator<'schema> {
    flow: &'schema CompiledFlowSchema,
    record: TraceRecordExecution<'schema>,
    trace_id: TraceId,
    newline: NewlinePolicy,
    failed: bool,
}
enum TraceRecordExecution<'a> {
    Local(RecordValidator<'a>),
    Reference {
        validator: crate::ReferenceRecordValidator<'a, 'a>,
        observer: &'a mut dyn crate::ReferenceEvaluationObserver,
    },
}
impl<'schema> TraceValidator<'schema> {
    pub fn new(
        flow: &'schema CompiledFlowSchema,
        trace: &TraceId,
        newline: NewlinePolicy,
    ) -> Result<Self, TraceValidationError> {
        Ok(Self {
            flow,
            record: TraceRecordExecution::Local(
                RecordValidator::new(flow, trace).map_err(TraceValidationError::Record)?,
            ),
            trace_id: trace.clone(),
            newline,
            failed: false,
        })
    }
    /// Same framing/audit/cancellation path; evidence is immutable and prepared
    /// before opening the input. Observer aggregates once per compiled control.
    pub fn with_reference_data(
        flow: &'schema CompiledFlowSchema,
        trace: &TraceId,
        newline: NewlinePolicy,
        prepared: &'schema crate::PreparedReferenceEvidence,
        observer: &'schema mut dyn crate::ReferenceEvaluationObserver,
    ) -> Result<Self, TraceValidationError> {
        Ok(Self {
            flow,
            record: TraceRecordExecution::Reference {
                validator: crate::ReferenceRecordValidator::new(flow, trace, prepared)
                    .map_err(TraceValidationError::Record)?,
                observer,
            },
            trace_id: trace.clone(),
            newline,
            failed: false,
        })
    }
    pub fn with_run_context(
        mut self,
        context: &crate::VerifiedRunContext<'_>,
    ) -> Result<Self, TraceValidationError> {
        self.record = match self.record {
            TraceRecordExecution::Local(validator) => TraceRecordExecution::Local(
                validator
                    .with_run_context(context)
                    .map_err(TraceValidationError::Record)?,
            ),
            TraceRecordExecution::Reference {
                validator,
                observer,
            } => TraceRecordExecution::Reference {
                validator: validator
                    .with_run_context(context)
                    .map_err(TraceValidationError::Record)?,
                observer,
            },
        };
        Ok(self)
    }
    fn missing_bindings(&self) -> usize {
        match &self.record {
            TraceRecordExecution::Local(v) => v.missing_bindings(),
            TraceRecordExecution::Reference { validator, .. } => validator.missing_bindings(),
        }
    }
    /// Caller may supply an audited reader. BOM Reject is the existing input
    /// baseline; hashing, if enabled, stays below this preflight and framing.
    pub fn validate_reader<R: BufRead>(
        &mut self,
        reader: R,
        sink: &mut dyn ValidationSink,
        summary: &mut ValidationSummaryBuilder,
        control: &mut TraceControl<'_>,
    ) -> Result<TraceCompletion, TraceValidationError> {
        if self.failed || summary.error_budget().is_some() {
            return Err(TraceValidationError::PreviousFailure);
        }
        let result = self
            .run(reader, sink, summary, control, None)
            .and_then(TraceRunCompletion::into_unlimited);
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    /// Open once through the authoritative audit session, then use exactly the
    /// same streaming path. Opening registers size/name; cancellation never
    /// reads extra source bytes just to complete a digest.
    pub fn validate_path(
        &mut self,
        path: &Path,
        sink: &mut dyn ValidationSink,
        summary: &mut ValidationSummaryBuilder,
        control: &mut TraceControl<'_>,
        audits: &InputAuditSession,
    ) -> Result<TraceCompletion, TraceValidationError> {
        if self.failed || summary.error_budget().is_some() {
            return Err(TraceValidationError::PreviousFailure);
        }
        let source = match audits.open(self.trace_id.clone(), path) {
            Ok(source) => source,
            Err(error) => {
                self.failed = true;
                return Err(TraceValidationError::Input(InputError::Audit(error)));
            }
        };
        self.validate_reader(BufReader::new(source), sink, summary, control)
    }
    /// The application-only bounded adapter shares framing/audits with Full;
    /// a limit is a controlled stop, never a fake cancellation or report error.
    pub(crate) fn validate_controlled_path(
        &mut self,
        path: &Path,
        sink: &mut dyn ValidationSink,
        summary: &mut ValidationSummaryBuilder,
        control: &mut TraceControl<'_>,
        audits: &InputAuditSession,
    ) -> Result<TraceRunCompletion, TraceValidationError> {
        if self.failed {
            return Err(TraceValidationError::PreviousFailure);
        }
        let result = (|| {
            let source = audits
                .open(self.trace_id.clone(), path)
                .map_err(|e| TraceValidationError::Input(InputError::Audit(e)))?;
            self.run(BufReader::new(source), sink, summary, control, None)
        })();
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    pub(crate) fn validate_full_path(
        &mut self,
        path: &Path,
        ports: TracePassOnePorts<'_, '_>,
    ) -> Result<TraceRunCompletion, TraceValidationError> {
        if self.failed {
            return Err(TraceValidationError::PreviousFailure);
        }
        let result = (|| {
            let source = ports
                .audits
                .open(self.trace_id.clone(), path)
                .map_err(|error| TraceValidationError::Input(InputError::Audit(error)))?;
            self.run(
                BufReader::new(source),
                ports.sink,
                ports.summary,
                ports.control,
                Some(ports.collector),
            )
        })();
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    /// Checkpoints precede every source preflight/record read. A record already
    /// acquired is processed atomically with respect to cooperative cancellation.
    fn run<R: BufRead>(
        &mut self,
        reader: R,
        sink: &mut dyn ValidationSink,
        summary: &mut ValidationSummaryBuilder,
        control: &mut TraceControl<'_>,
        mut collector: Option<&mut dyn FullRecordCollector>,
    ) -> Result<TraceRunCompletion, TraceValidationError> {
        (control.on_event)(TraceEvent::Started {
            trace_id: self.trace_id.clone(),
        });
        if summary.error_limit_reached() {
            return Ok(TraceRunCompletion {
                completion: crate::domain::ExecutionStop::ErrorLimit,
                count: 0,
            });
        }
        if (control.is_cancelled)() {
            summary.cancel();
            return Ok(TraceRunCompletion {
                completion: crate::domain::ExecutionStop::Cancelled,
                count: 0,
            });
        }
        let source =
            preflight_bom(reader, BomPolicy::Reject).map_err(TraceValidationError::Input)?;
        let mut reader = RecordReader::new(BufReader::new(source), self.newline);
        let mut buffer = Vec::new();
        let mut count = 0;
        let mut notified = 0;
        let mut unique = UniqueKeys::new(self.flow, &self.trace_id);
        loop {
            if summary.error_limit_reached() {
                self.notify_count(control, count, &mut notified);
                return Ok(TraceRunCompletion {
                    completion: crate::domain::ExecutionStop::ErrorLimit,
                    count,
                });
            }
            if (control.is_cancelled)() {
                summary.cancel();
                self.notify_count(control, count, &mut notified);
                return Ok(TraceRunCompletion {
                    completion: crate::domain::ExecutionStop::Cancelled,
                    count,
                });
            }
            let Some(record) = reader
                .read_next(&mut buffer)
                .map_err(TraceValidationError::Input)?
            else {
                // Empty input is not proof that an unavailable binding ran.
                if count == 0 {
                    for _ in 0..self.missing_bindings() {
                        summary.binding_skipped().map_err(|e| {
                            TraceValidationError::Record(RecordValidationError::Summary(e))
                        })?;
                    }
                }
                self.notify_count(control, count, &mut notified);
                (control.on_event)(TraceEvent::Completed {
                    trace_id: self.trace_id.clone(),
                    count,
                });
                return Ok(TraceRunCompletion {
                    completion: crate::domain::ExecutionStop::Completed,
                    count,
                });
            };
            let mut local = match &mut self.record {
                TraceRecordExecution::Local(validator) => {
                    if collector.is_some() {
                        validator.validate_full_pass_one(record, sink, summary)
                    } else {
                        validator.validate_local(record, sink, summary)
                    }
                }
                TraceRecordExecution::Reference {
                    validator,
                    observer,
                } => validator
                    .validate_phase(
                        record,
                        sink,
                        summary,
                        *observer,
                        if collector.is_some() {
                            super::record_validator::RecordPhase::FullPassOne
                        } else {
                            super::record_validator::RecordPhase::LocalOnly
                        },
                    )
                    .map(|result| crate::LocalRecordValidationArtifacts {
                        identity: result.identity,
                        valid: !result.normative_violations_detected,
                    }),
            }
            .map_err(TraceValidationError::Record)?;
            let namespace_compatible = match &self.record {
                TraceRecordExecution::Local(v) => v.namespace_compatible(),
                TraceRecordExecution::Reference { validator, .. } => {
                    validator.namespace_compatible()
                }
            };
            if namespace_compatible {
                unique
                    .check(record, &mut local, sink, summary)
                    .map_err(TraceValidationError::Collection)?;
            }
            if let Some(collector) = &mut collector {
                collector
                    .collect(
                        record,
                        local,
                        namespace_compatible,
                        match &self.record {
                            TraceRecordExecution::Local(v) => v.operand_validity(),
                            TraceRecordExecution::Reference { validator, .. } => {
                                validator.operand_validity()
                            }
                        },
                        sink,
                        summary,
                    )
                    .map_err(TraceValidationError::Collection)?;
            }
            // RecordReader already checks line-counter overflow; no unchecked
            // second processed counter or summary increment is needed here.
            count = record.line_number;
            if summary.error_limit_reached() {
                self.notify_count(control, count, &mut notified);
                return Ok(TraceRunCompletion {
                    completion: crate::domain::ExecutionStop::ErrorLimit,
                    count,
                });
            }
            if count.is_multiple_of(1024) {
                self.notify_count(control, count, &mut notified);
            }
        }
    }
    /// Batch at 1024 and at a terminal checkpoint. Never send a fake count for
    /// a record whose validation failed technically, or duplicate final counts.
    fn notify_count(&self, control: &mut TraceControl<'_>, count: u64, notified: &mut u64) {
        if count != *notified {
            (control.on_event)(TraceEvent::RecordsProcessed {
                trace_id: self.trace_id.clone(),
                count,
            });
            *notified = count;
        }
    }
}
/// Declared `unique_keys` of one input, for LocalOnly and Full alike. Memory
/// grows with the records only when the schema declares such keys.
struct UniqueKeys<'a> {
    flow: &'a CompiledFlowSchema,
    schema: Option<&'a CompiledRecordSchema>,
    seen: Vec<HashMap<JoinKey, u64>>,
}
impl<'a> UniqueKeys<'a> {
    fn new(flow: &'a CompiledFlowSchema, trace: &TraceId) -> Self {
        let schema = flow
            .trace(trace)
            .filter(|schema| !schema.unique_keys().is_empty());
        Self {
            flow,
            seen: vec![HashMap::new(); schema.map_or(0, |s| s.unique_keys().len())],
            schema,
        }
    }
    /// Like a duplicate record key, the later occurrence is the invalid one. A
    /// record without one of the key values has nothing to compare, and neither
    /// has one on which the condition of the key is not known to hold.
    fn check(
        &mut self,
        record: crate::RawRecord<'_>,
        local: &mut crate::LocalRecordValidationArtifacts,
        sink: &mut dyn ValidationSink,
        summary: &mut ValidationSummaryBuilder,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let Some(schema) = self.schema else {
            return Ok(());
        };
        if record.bytes.len() != schema.record_length() {
            return Ok(());
        }
        let view = RecordView::new(record.bytes);
        let local_fields = LocalEvaluationContext {
            record: &view,
            schema,
        };
        let context = EvaluationContext {
            fields: &local_fields,
        };
        for (plan, seen) in schema.unique_keys().iter().zip(&mut self.seen) {
            if summary.error_limit_reached() {
                return Ok(());
            }
            if plan.when.as_ref().is_some_and(|when| {
                ExpressionEvaluator.evaluate(when, &context) != TruthValue::True
            }) {
                continue;
            }
            let key = match build_join_key(&view, &plan.field_indexes, schema) {
                Ok(key) => key,
                Err(JoinKeyError::MissingComponent(_)) => continue,
                Err(error) => return Err(Box::new(error)),
            };
            let Some(&first) = seen.get(&key) else {
                seen.insert(key, record.line_number);
                continue;
            };
            let error = ErrorFactory {
                flow_id: &self.flow.key().flow_id,
                schema_version: &self.flow.key().version,
                trace_id: schema.id(),
                encoding: self.flow.encoding(),
            }
            .duplicate_unique_key_error(
                &view,
                record.line_number,
                local.identity.as_ref().unwrap_or(&Default::default()),
                schema,
                plan,
                first,
            );
            sink.on_error(&error)?;
            summary.error_emitted(&error.code)?;
            if std::mem::take(&mut local.valid) {
                summary.invalidate_previously_valid_record()?;
            }
        }
        Ok(())
    }
}
/// Lower-level testable entry point, sharing implementation with validate_path.
pub fn validate_reader<R: BufRead>(
    reader: R,
    flow: &CompiledFlowSchema,
    trace: &TraceId,
    newline: NewlinePolicy,
    sink: &mut dyn ValidationSink,
    summary: &mut ValidationSummaryBuilder,
    control: &mut TraceControl<'_>,
) -> Result<TraceCompletion, TraceValidationError> {
    TraceValidator::new(flow, trace, newline)?.validate_reader(reader, sink, summary, control)
}

/// Synchronous hook sees borrowed original bytes only after local counters and
/// errors have been acknowledged. Implementations retain selected projections.
pub(crate) trait FullRecordCollector {
    fn collect(
        &mut self,
        record: crate::RawRecord<'_>,
        local: crate::LocalRecordValidationArtifacts,
        namespace_compatible: bool,
        operands: &[super::record_validator::OperandValidity],
        sink: &mut dyn ValidationSink,
        summary: &mut ValidationSummaryBuilder,
    ) -> Result<(), Box<dyn Error + Send + Sync>>;
}
pub(crate) struct TracePassOnePorts<'a, 'control> {
    pub sink: &'a mut dyn ValidationSink,
    pub summary: &'a mut ValidationSummaryBuilder,
    pub control: &'a mut TraceControl<'control>,
    pub audits: &'a InputAuditSession,
    pub collector: &'a mut dyn FullRecordCollector,
}
