//! Shared error projection for CSV and the post-analysis XLSX writer (DET A.2).
use crate::ValidationError;
use std::borrow::Cow;

use crate::input::encoding::original_text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorColumn {
    Code,
    Flow,
    SchemaVersion,
    Trace,
    Line,
    RecordId,
    FiscalCode,
    FieldId,
    FieldName,
    Start,
    End,
    Actual,
    Expected,
    Message,
}

/// The sole ordered list of the fourteen error columns specified by DET A.2.
pub const ERROR_COLUMNS: [ErrorColumn; 14] = [
    ErrorColumn::Code,
    ErrorColumn::Flow,
    ErrorColumn::SchemaVersion,
    ErrorColumn::Trace,
    ErrorColumn::Line,
    ErrorColumn::RecordId,
    ErrorColumn::FiscalCode,
    ErrorColumn::FieldId,
    ErrorColumn::FieldName,
    ErrorColumn::Start,
    ErrorColumn::End,
    ErrorColumn::Actual,
    ErrorColumn::Expected,
    ErrorColumn::Message,
];

impl ErrorColumn {
    pub const fn header(self) -> &'static str {
        match self {
            Self::Code => "Codice",
            Self::Flow => "Flusso",
            Self::SchemaVersion => "Versione schema",
            Self::Trace => "Tracciato",
            Self::Line => "Riga",
            Self::RecordId => "ID record",
            Self::FiscalCode => "Codice fiscale",
            Self::FieldId => "ID campo",
            Self::FieldName => "Nome campo",
            Self::Start => "Inizio",
            Self::End => "Fine",
            Self::Actual => "Valore",
            Self::Expected => "Valore atteso",
            Self::Message => "Messaggio",
        }
    }

    /// Caller validates the diagnostic before output. No value is trimmed,
    /// padded, converted to a number or interpreted as a spreadsheet formula.
    pub fn value(self, error: &ValidationError) -> Result<Cow<'_, str>, crate::InvalidDiagnostic> {
        let field = error.field.as_ref();
        let text = match self {
            Self::Code => error
                .code
                .as_symbol()
                .map_err(crate::InvalidDiagnostic::InvalidCode)?,
            Self::Flow => &error.flow_id.0,
            Self::SchemaVersion => &error.schema_version.0,
            Self::Trace => &error.trace_id.0,
            Self::Line => return Ok(Cow::Owned(error.line_number.to_string())),
            Self::RecordId => error
                .record_identity
                .sioc_record_id
                .as_deref()
                .unwrap_or(""),
            Self::FiscalCode => error.record_identity.fiscal_code.as_deref().unwrap_or(""),
            Self::FieldId => field.map_or("", |f| f.id.0.as_str()),
            Self::FieldName => field.map_or("", |f| f.name.as_ref()),
            Self::Start => {
                return Ok(field.map_or(Cow::Borrowed(""), |f| {
                    Cow::Owned(f.start_one_based.to_string())
                }));
            }
            Self::End => {
                return Ok(field.map_or(Cow::Borrowed(""), |f| {
                    Cow::Owned(f.end_one_based_inclusive.to_string())
                }));
            }
            Self::Actual => {
                return Ok(error
                    .actual
                    .as_ref()
                    .map_or(Cow::Borrowed(""), original_text));
            }
            Self::Expected => error.expected.as_deref().unwrap_or(""),
            Self::Message => &error.message,
        };
        Ok(Cow::Borrowed(text))
    }
}
