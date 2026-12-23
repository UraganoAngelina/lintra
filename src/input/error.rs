use std::{error::Error, fmt, io};

/// Recognized Unicode byte signatures; recognition does not select an encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BomKind {
    Utf8,
    Utf16Le,
    Utf16Be,
    Utf32Le,
    Utf32Be,
}
impl BomKind {
    pub(crate) fn bytes(self) -> &'static [u8] {
        match self {
            Self::Utf8 => b"\xef\xbb\xbf",
            Self::Utf16Le => b"\xff\xfe",
            Self::Utf16Be => b"\xfe\xff",
            Self::Utf32Le => b"\xff\xfe\x00\x00",
            Self::Utf32Be => b"\x00\x00\xfe\xff",
        }
    }
}
impl fmt::Display for BomKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Utf8 => "UTF-8",
            Self::Utf16Le => "UTF-16LE",
            Self::Utf16Be => "UTF-16BE",
            Self::Utf32Le => "UTF-32LE",
            Self::Utf32Be => "UTF-32BE",
        })
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum InputError {
    Audit(super::audit::InputAuditError),
    /// Source preflight failure, before record framing has started.
    Read(io::Error),
    /// Framing failed after this many complete records; the partial row is not valid.
    RecordRead {
        last_completed_line: u64,
        source: io::Error,
    },
    BomRejected(BomKind),
    LineNumberOverflow,
    PreviousFailure,
}
impl InputError {
    /// One-based failing record, when available. Preflight has no record number.
    pub fn line_number(&self) -> Option<u64> {
        match self {
            Self::RecordRead {
                last_completed_line,
                ..
            } => last_completed_line.checked_add(1),
            _ => None,
        }
    }
}
impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Audit(_) => f.write_str("controllo del file di input non riuscito"),
            Self::Read(_) => f.write_str("impossibile leggere il file di input"),
            Self::RecordRead {
                last_completed_line,
                ..
            } => match self.line_number() {
                Some(line) => write!(f, "impossibile leggere il record alla riga {line}"),
                None => write!(
                    f,
                    "impossibile leggere il record dopo la riga {last_completed_line}"
                ),
            },
            Self::BomRejected(kind) => write!(
                f,
                "il file inizia con un marcatore BOM {kind}, non ammesso: salva il file senza BOM"
            ),
            Self::LineNumberOverflow => f.write_str("il numero di record supera il limite gestito"),
            Self::PreviousFailure => f.write_str("la lettura non può riprendere dopo un errore"),
        }
    }
}
impl Error for InputError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Audit(source) => Some(source),
            Self::Read(source) | Self::RecordRead { source, .. } => Some(source),
            _ => None,
        }
    }
}
