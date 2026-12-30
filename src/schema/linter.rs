//! Structural and explicit authoring lint; an empty result is not executable approval.

use super::{
    compatibility::{EngineCapabilities, SchemaFormatVersion},
    raw::{RawFlowSchema, RawLexical, RawPhysical, RawRecordSchema},
};
use crate::domain::{FieldId, FlowId, TraceId};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaIssueSeverity {
    Error,
    Warning,
}

/// Codes shared by schema lint and compiler diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SchemaIssueCode {
    InvalidIdentifier,
    UnsupportedSchemaFormat,
    EmptySchema,
    DuplicateTraceId,
    DuplicateFieldId,
    InvalidPosition,
    ZeroLength,
    RangeOverflow,
    InvalidFieldOrder,
    Gap,
    Overlap,
    RecordLengthMismatch,
    InvalidTypeParameters,
    MissingEncodingBinding,
    UnsupportedEncoding,
    MissingCapability,
    UnsupportedCapability,
    UnsupportedConstruct,
    InvalidSchemaValue,
    InvalidRegex,
    ConstraintTypeMismatch,
    SelfReferentialRule,
    PresenceConflict,
    InvalidRecordKey,
    MissingFieldReference,
    MissingTraceReference,
    MissingParameterReference,
    MissingDerivedValueReference,
    MissingReferenceDatasetDeclaration,
    InvalidDiagnosticCode,
    InternalCompilerInvariant,
    UnreviewedImportedNote,
    InvalidImportedNoteReview,
    ContradictoryConstraints,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaIssue {
    pub severity: SchemaIssueSeverity,
    pub code: SchemaIssueCode,
    pub flow_id: Option<FlowId>,
    pub trace_id: Option<TraceId>,
    pub field_id: Option<FieldId>,
    pub message: String,
    pub source_note: Option<String>,
}

struct Diagnostics<'a> {
    raw: &'a RawFlowSchema,
    issues: Vec<SchemaIssue>,
}

impl Diagnostics<'_> {
    fn error(
        &mut self,
        code: SchemaIssueCode,
        trace: Option<&str>,
        field: Option<&str>,
        message: impl Into<String>,
    ) {
        self.issues.push(SchemaIssue {
            severity: SchemaIssueSeverity::Error,
            code,
            flow_id: Some(FlowId(self.raw.flow_id.clone())),
            trace_id: trace.map(|s| TraceId(s.to_owned())),
            field_id: field.map(|s| FieldId(s.to_owned())),
            message: message.into(),
            // Open metadata is not a standardized source-note contract.
            source_note: None,
        });
    }

    fn identifier(&mut self, id: &str, trace: Option<&str>, field: Option<&str>) {
        if id.is_empty() || id.trim() != id {
            self.error(
                SchemaIssueCode::InvalidIdentifier,
                trace,
                field,
                "l’identificativo non può essere vuoto o avere spazi ai bordi",
            );
        }
    }

    fn record(&mut self, record: &RawRecordSchema) {
        let trace = Some(record.id.as_str());
        let mut ids = HashSet::new();
        // Each field owns its diagnostics; emission below follows declaration order,
        // even though coverage is computed in source-position order.
        let mut field_issues = vec![Vec::new(); record.fields.len()];
        let mut intervals = Vec::new();
        let mut previous_start = None;
        for (index, field) in record.fields.iter().enumerate() {
            let issues = &mut field_issues[index];
            if field.id.is_empty() || field.id.trim() != field.id {
                issues.push((
                    SchemaIssueCode::InvalidIdentifier,
                    "l’identificativo del campo non può essere vuoto o avere spazi ai bordi"
                        .to_owned(),
                ));
            }
            if !ids.insert(field.id.as_str()) {
                issues.push((
                    SchemaIssueCode::DuplicateFieldId,
                    "identificativo del campo duplicato nel tracciato".to_owned(),
                ));
            }
            let (start, length) = match &field.physical {
                RawPhysical::Numeric {
                    start,
                    length,
                    lexical,
                    ..
                }
                | RawPhysical::Alphanumeric {
                    start,
                    length,
                    lexical,
                    ..
                } => {
                    if let RawLexical::ByteSet {
                        allowed_bytes,
                        lowercase_bytes,
                    } = lexical
                    {
                        let allowed: HashSet<_> = allowed_bytes.iter().collect();
                        let lower: HashSet<_> = lowercase_bytes.iter().collect();
                        if allowed.is_empty()
                            || allowed.len() != allowed_bytes.len()
                            || lower.len() != lowercase_bytes.len()
                            || !lower.is_subset(&allowed)
                        {
                            issues.push((SchemaIssueCode::InvalidTypeParameters, "i byte ammessi devono essere unici, allowed_bytes non vuoto e lowercase_bytes un suo sottoinsieme".to_owned()));
                        }
                    }
                    (*start, *length)
                }
                RawPhysical::Decimal {
                    start,
                    length,
                    scale,
                    ..
                } => {
                    if !(2..=3).contains(&self.raw.schema_format_version) {
                        issues.push((
                            SchemaIssueCode::UnsupportedConstruct,
                            "il tipo decimale richiede schema_format_version 2 o 3".to_owned(),
                        ));
                    }
                    if *length < 4 || *scale != 2 {
                        issues.push((
                            SchemaIssueCode::InvalidTypeParameters,
                            "un importo decimale richiede almeno 4 byte e 2 cifre decimali"
                                .to_owned(),
                        ));
                    }
                    (*start, *length)
                }
                RawPhysical::Date { start, length, .. } => {
                    if *length != 8 {
                        issues.push((
                            SchemaIssueCode::InvalidTypeParameters,
                            "una data GGMMAAAA richiede esattamente otto byte".to_owned(),
                        ));
                    }
                    (*start, *length)
                }
            };
            if start == 0 {
                issues.push((
                    SchemaIssueCode::InvalidPosition,
                    "la posizione iniziale deve essere maggiore di zero".to_owned(),
                ));
            }
            if length == 0 {
                issues.push((
                    SchemaIssueCode::ZeroLength,
                    "la lunghezza del campo deve essere maggiore di zero".to_owned(),
                ));
            }
            if previous_start.is_some_and(|previous| start < previous) {
                issues.push((
                    SchemaIssueCode::InvalidFieldOrder,
                    "i campi vanno dichiarati nell’ordine del tracciato".to_owned(),
                ));
            }
            previous_start = Some(start);
            if start > 0 && length > 0 {
                let runtime_end = usize::try_from(start)
                    .ok()
                    .zip(usize::try_from(length).ok())
                    .and_then(|(start, length)| checked_source_end(start, length).ok());
                if runtime_end.is_none() {
                    issues.push((
                        SchemaIssueCode::RangeOverflow,
                        "la posizione del campo supera il limite gestito".to_owned(),
                    ));
                }
                // Source coordinates stay one-based and inclusive. No ByteRange is
                // constructed here; the compiler owns the runtime conversion.
                intervals.push((
                    u64::from(start),
                    u64::from(start) + u64::from(length) - 1,
                    index,
                ));
            }
        }
        intervals.sort_by_key(|&(start, _, index)| (start, index));
        let mut covered_end = 0;
        for (start, end, index) in intervals {
            if start > covered_end + 1 {
                field_issues[index].push((
                    SchemaIssueCode::Gap,
                    format!(
                        "byte non dichiarati da {} a {} prima del campo",
                        covered_end + 1,
                        start - 1
                    ),
                ));
            }
            if start <= covered_end {
                field_issues[index].push((
                    SchemaIssueCode::Overlap,
                    "il campo si sovrappone a uno precedente".to_owned(),
                ));
            }
            covered_end = covered_end.max(end);
        }
        for (field, issues) in record.fields.iter().zip(field_issues) {
            for (code, message) in issues {
                self.error(code, trace, Some(&field.id), message);
            }
        }
        if record.record_length == 0
            || record.fields.is_empty()
            || covered_end != u64::from(record.record_length)
        {
            self.error(
                SchemaIssueCode::RecordLengthMismatch,
                trace,
                None,
                format!(
                    "record_length {} è diversa dalla fine dell’ultimo campo, {covered_end}",
                    record.record_length
                ),
            );
        }
    }
}

// Numeric source endpoint equals the zero-based exclusive endpoint, without
// converting or storing a runtime range. Checked on the actual target usize.
fn checked_source_end(start: usize, length: usize) -> Result<usize, SchemaIssueCode> {
    length
        .checked_sub(1)
        .and_then(|tail| start.checked_add(tail))
        .ok_or(SchemaIssueCode::RangeOverflow)
}

/// Checks format identity, physical layout and parameters of the format-1/2 types.
///
/// Order: flow issues, then traces in declaration order; trace identity before
/// fields, fields in declaration order, then record length and authoring issues. No hash-map
/// iteration determines diagnostics. References, constraint compatibility,
/// encoding binding and supported runtime capabilities require compiler stages.
pub fn lint_raw_schema(raw: &RawFlowSchema) -> Vec<SchemaIssue> {
    let mut diagnostics = Diagnostics {
        raw,
        issues: Vec::new(),
    };
    if let Err((code, message)) = crate::schema::namespace_binding::compile(raw) {
        diagnostics.error(code, None, None, message);
    }
    if let Err((code, message)) =
        super::compiled::compiler::persistence_profile::declared_group(raw)
    {
        diagnostics.error(code, None, None, message);
    }
    diagnostics.identifier(&raw.flow_id, None, None);
    diagnostics.identifier(&raw.schema_version, None, None);
    if let Some(message) = EngineCapabilities::current()
        .incompatibility_message(SchemaFormatVersion(raw.schema_format_version))
    {
        diagnostics.error(
            SchemaIssueCode::UnsupportedSchemaFormat,
            None,
            None,
            message,
        );
    }
    if raw.traces.is_empty() {
        diagnostics.error(
            SchemaIssueCode::EmptySchema,
            None,
            None,
            "il flusso deve contenere almeno un tracciato",
        );
    }
    let mut traces = HashSet::new();
    for record in &raw.traces {
        diagnostics.identifier(&record.id, Some(&record.id), None);
        if !traces.insert(record.id.as_str()) {
            diagnostics.error(
                SchemaIssueCode::DuplicateTraceId,
                Some(&record.id),
                None,
                "identificativo del tracciato duplicato nel flusso",
            );
        }
        diagnostics.record(record);
        for id in record.named_conditions.keys() {
            diagnostics.identifier(id, Some(&record.id), None);
        }
        lint_authoring(raw, record, &mut diagnostics.issues);
    }
    diagnostics.issues
}

/// Inspect only the importer's owned note namespace; arbitrary metadata is not DSL.
fn lint_authoring(raw: &RawFlowSchema, record: &RawRecordSchema, issues: &mut Vec<SchemaIssue>) {
    use super::{
        authoring::{ImportedNoteReview, is_note_hash, note_hash, valid_disposition},
        raw::{RawConstraint, RawConstraintAllowedValuesTarget, RawPresenceBase},
    };
    use std::collections::BTreeSet;
    for field in &record.fields {
        let mut emit = |code, severity, message: &str, note: Option<&str>| {
            issues.push(SchemaIssue {
                code,
                severity,
                flow_id: Some(FlowId(raw.flow_id.clone())),
                trace_id: Some(TraceId(record.id.clone())),
                field_id: Some(FieldId(field.id.clone())),
                message: message.into(),
                source_note: note.map(str::to_owned),
            })
        };
        if let Some(metadata) = &field.regulatory_metadata
            && let Some(note) = metadata
                .get("xlsx_source")
                .and_then(|v| v.get("notes_original"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
        {
            if metadata.get("source_note").and_then(|v| v.as_str()) != Some(note) {
                emit(
                    SchemaIssueCode::InvalidImportedNoteReview,
                    SchemaIssueSeverity::Error,
                    "La nota mostrata non corrisponde all’originale importato",
                    Some(note),
                );
            } else {
                match metadata.get("xlsx_note_review") {
                    None => emit(
                        SchemaIssueCode::UnreviewedImportedNote,
                        SchemaIssueSeverity::Warning,
                        "La nota importata attende una classificazione; nessuna regola è stata dedotta",
                        Some(note),
                    ),
                    Some(value) => {
                        match serde_json::from_value::<ImportedNoteReview>(value.clone()) {
                            Ok(review)
                                if is_note_hash(&review.note_sha256)
                                    && review.note_sha256 != note_hash(note) =>
                            {
                                emit(
                                    SchemaIssueCode::UnreviewedImportedNote,
                                    SchemaIssueSeverity::Warning,
                                    "La nota è cambiata dopo la revisione: va rivista di nuovo",
                                    Some(note),
                                )
                            }
                            Ok(review)
                                if is_note_hash(&review.note_sha256)
                                    && valid_disposition(&review.disposition, &record.rules) => {}
                            _ => emit(
                                SchemaIssueCode::InvalidImportedNoteReview,
                                SchemaIssueSeverity::Error,
                                "La revisione della nota è malformata o cita regole assenti o ambigue",
                                Some(note),
                            ),
                        }
                    }
                }
            }
        }
        // Constraints are conjunctive. Compare only domains on the same byte view.
        for target in [
            RawConstraintAllowedValuesTarget::Raw,
            RawConstraintAllowedValuesTarget::Logical,
        ] {
            let mut intersection: Option<BTreeSet<&str>> = None;
            let mut count = 0;
            for constraint in &field.constraints {
                if let RawConstraint::AllowedValues { values, target: t } = constraint
                    && *t == target
                {
                    count += 1;
                    let values: BTreeSet<_> = values.iter().map(String::as_str).collect();
                    intersection = Some(match intersection {
                        None => values,
                        Some(current) => current.intersection(&values).copied().collect(),
                    });
                }
            }
            if count > 1 && intersection.as_ref().is_some_and(BTreeSet::is_empty) {
                let severity = if field.presence.base == RawPresenceBase::Required
                    && field.presence.forbidden_if.is_empty()
                {
                    SchemaIssueSeverity::Error
                } else {
                    SchemaIssueSeverity::Warning
                };
                emit(
                    SchemaIssueCode::ContradictoryConstraints,
                    severity,
                    match target {
                        RawConstraintAllowedValuesTarget::Raw => {
                            "I vincoli sui valori ammessi (campo intero) non hanno alcun valore in comune"
                        }
                        RawConstraintAllowedValuesTarget::Logical => {
                            "I vincoli sui valori ammessi (valore logico) non hanno alcun valore in comune"
                        }
                    },
                    None,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_source_endpoint_handles_machine_boundaries() {
        assert_eq!(checked_source_end(1, 1), Ok(1));
        assert_eq!(checked_source_end(usize::MAX, 1), Ok(usize::MAX));
        assert_eq!(
            checked_source_end(usize::MAX, 2),
            Err(SchemaIssueCode::RangeOverflow)
        );
        assert_eq!(
            checked_source_end(1, 0),
            Err(SchemaIssueCode::RangeOverflow)
        );
        // Raw u32 components cannot overflow a 64-bit usize; they can on 32-bit.
        let end = usize::try_from(u32::MAX)
            .ok()
            .and_then(|n| checked_source_end(n, n).ok());
        assert_eq!(end.is_none(), usize::BITS == 32);
    }
}
