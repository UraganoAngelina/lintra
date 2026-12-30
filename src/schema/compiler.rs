//! Incremental compiler. CNF-COMPILER-01 permits only the verified local subset.
use super::*;
use crate::domain::{FlowId, SchemaVersion, ValidationCode};
use crate::schema::coordinates::source_range;
use crate::schema::{
    linter::{SchemaIssue, SchemaIssueCode as Code, SchemaIssueSeverity, lint_raw_schema},
    raw::*,
};
#[path = "history_existence.rs"]
mod history_existence;
#[path = "joins.rs"]
mod joins;
#[path = "persistence_profile.rs"]
pub(crate) mod persistence_profile;
#[path = "projection.rs"]
mod projection;
#[path = "reference.rs"]
mod reference;
#[path = "temporal.rs"]
mod temporal;
pub(crate) use persistence_profile::CanonicalKeyField;
pub use persistence_profile::CompiledPersistenceProfile;

/// DEC-18 tooling validates only reference declarations. No CompiledFlowSchema
/// is produced, so this cannot make an unsupported schema executable.
pub fn compile_reference_dependencies(
    raw: &[RawReferenceDataDependency],
) -> Result<Vec<ReferenceDependency>, ReferenceDeclarationError> {
    reference::compile_dependencies(raw)
        .map_err(|(code, message)| ReferenceDeclarationError { code, message })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceDeclarationError {
    pub code: Code,
    pub message: String,
}
impl fmt::Display for ReferenceDeclarationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl Error for ReferenceDeclarationError {}

use std::{
    collections::{BTreeMap, HashSet},
    error::Error,
    fmt,
};

/// Per-compilation cache only: immutable regex programs (or their parse errors).
type RegexPlans = BTreeMap<String, Result<regex::bytes::Regex, String>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaCompilationError {
    pub issues: Vec<SchemaIssue>,
}
impl fmt::Display for SchemaCompilationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "compilazione dello schema non riuscita, problemi: {}",
            self.issues.len()
        )
    }
}
impl Error for SchemaCompilationError {}

/// Compiles only supported AST constructs, not a declaration of full local.v1.
#[derive(Debug, Clone, Copy, Default)]
pub struct SchemaCompiler;

struct Checks<'a> {
    raw: &'a RawFlowSchema,
    issues: Vec<SchemaIssue>,
    regexes: RegexPlans,
}
impl Checks<'_> {
    fn error(
        &mut self,
        code: Code,
        trace: Option<&str>,
        field: Option<&str>,
        message: impl Into<String>,
    ) {
        self.issues.push(SchemaIssue {
            severity: SchemaIssueSeverity::Error,
            code,
            flow_id: Some(FlowId(self.raw.flow_id.clone())),
            trace_id: trace.map(|id| TraceId(id.to_owned())),
            field_id: field.map(|id| FieldId(id.to_owned())),
            message: message.into(),
            source_note: None,
        });
    }
    fn unsupported(&mut self, present: bool, trace: Option<&str>, field: Option<&str>, name: &str) {
        if present {
            self.error(
                Code::UnsupportedConstruct,
                trace,
                field,
                format!("{name} non è supportato da questo compilatore"),
            );
        }
    }
    fn record(&mut self, record: &RawRecordSchema, trace_index: usize, joins: &[CompiledJoinSpec]) {
        let trace = Some(record.id.as_str());
        if record.name.is_empty() {
            self.error(
                Code::InvalidSchemaValue,
                trace,
                None,
                "il nome del tracciato non può essere vuoto",
            );
        }
        self.unsupported(
            !record.repeated_groups.is_empty(),
            trace,
            None,
            "repeated_groups",
        );
        if let Err((code, message)) =
            crate::schema::reference_binding::ReferenceBindings::cross(self.raw, trace_index, joins)
                .and_then(|bindings| crate::schema::derived::compile_scoped(&bindings))
        {
            self.error(code, trace, None, message);
        }
        // Validate every declared definition, including unused ones. Presence
        // policies below retain their fully lowered conditions; unsupported
        // expression nodes still prevent a successful compiled schema.
        for expression in record.named_conditions.values() {
            if let Err((code, message)) =
                crate::schema::reference_binding::ReferenceBindings::cross(
                    self.raw,
                    trace_index,
                    joins,
                )
                .and_then(|bindings| crate::schema::expression::compile_expr(expression, &bindings))
            {
                self.error(code, trace, None, message);
            }
        }
        self.rules(record, trace_index, joins);
        // Resolve identity like other local references. A destination can hold
        // only one value: reject collisions instead of silently overwriting.
        let mut identity_targets = HashSet::new();
        for binding in &record.identity {
            self.reference(record, &binding.field);
            match identity_target(binding) {
                Ok(target) => {
                    let key = match target {
                        IdentityTarget::SiocRecordId => (0, String::new()),
                        IdentityTarget::FiscalCode => (1, String::new()),
                        IdentityTarget::EpisodeId => (2, String::new()),
                        IdentityTarget::Technical(name) => (3, name.to_string()),
                    };
                    if !identity_targets.insert(key) {
                        self.error(
                            Code::InvalidSchemaValue,
                            trace,
                            Some(&binding.field),
                            "la destinazione dell’identità deve essere unica",
                        );
                    }
                }
                Err((code, message)) => self.error(code, trace, Some(&binding.field), message),
            }
        }
        if record.unique_keys.is_some() && self.raw.schema_format_version != 3 {
            self.error(
                Code::InvalidSchemaValue,
                trace,
                None,
                "unique_keys richiede il formato 3",
            );
        }
        if record.record_key.when.is_some() {
            self.error(
                Code::InvalidRecordKey,
                trace,
                None,
                "record_key vale per ogni record e non ammette when",
            );
        }
        let mut derived = record.derived_values.values();
        if derived.any(|raw| matches!(raw, RawDerived::CalendarQuarter { .. }))
            && self.raw.schema_format_version != 3
        {
            self.error(
                Code::MissingCapability,
                trace,
                None,
                "calendar_quarter richiede il formato 3",
            );
        }
        for (label, key) in std::iter::once(("record_key", &record.record_key)).chain(
            record
                .unique_keys
                .iter()
                .flatten()
                .map(|key| ("unique_keys", key)),
        ) {
            if key.fields.is_empty() {
                self.error(
                    Code::InvalidRecordKey,
                    trace,
                    None,
                    format!("{label} deve contenere almeno un campo"),
                );
            }
            let mut fields = HashSet::new();
            for id in &key.fields {
                if !fields.insert(id) {
                    self.error(
                        Code::InvalidRecordKey,
                        trace,
                        Some(id),
                        format!("campo duplicato in {label}"),
                    );
                }
                self.reference(record, id);
            }
            if key.error_code.parse::<ValidationCode>().is_err() {
                self.error(
                    Code::InvalidDiagnosticCode,
                    trace,
                    None,
                    format!("codice di errore non valido in {label}"),
                );
            }
            if let Some(Err((code, message))) = key
                .when
                .as_ref()
                .map(|when| crate::schema::expression::compile_local_expr(when, record))
            {
                self.error(code, trace, None, message);
            }
        }
        let mut deferred_ids = HashSet::new();
        for rule in &record.documented_non_executable_rules {
            if rule.id.is_empty()
                || rule.id.trim() != rule.id
                || !deferred_ids.insert(&rule.id)
                || rule.reason.is_empty()
                || rule.decision_reference.is_empty()
            {
                self.error(Code::InvalidSchemaValue, trace, None, "le regole rinviate richiedono identificativi unici, reason e decision_reference");
            }
            let mut fields = HashSet::new();
            for id in &rule.fields {
                if !fields.insert(id) {
                    self.error(
                        Code::InvalidSchemaValue,
                        trace,
                        Some(id),
                        "campo duplicato in una regola rinviata",
                    );
                }
                self.reference(record, id);
            }
        }
        for field in &record.fields {
            let id = Some(field.id.as_str());
            if field.name.is_empty() {
                self.error(
                    Code::InvalidSchemaValue,
                    trace,
                    id,
                    "il nome del campo non può essere vuoto",
                );
            }
            for expression in field
                .presence
                .required_if
                .iter()
                .chain(&field.presence.forbidden_if)
            {
                if let Err((code, message)) =
                    crate::schema::expression::compile_local_expr(expression, record)
                {
                    self.error(code, trace, id, message);
                }
            }
            if let Err((Code::PresenceConflict, message)) =
                crate::schema::presence::compile_presence(&field.presence, record)
            {
                self.error(Code::PresenceConflict, trace, id, message);
            }
            let length = match &field.physical {
                RawPhysical::Date { length, .. } | RawPhysical::Decimal { length, .. } => *length,
                RawPhysical::Numeric {
                    length, alignment, ..
                }
                | RawPhysical::Alphanumeric {
                    length, alignment, ..
                } => {
                    let fill = match alignment {
                        RawAlignment::RightPad { fill_byte, .. }
                        | RawAlignment::LeftPad { fill_byte, .. } => Some(fill_byte),
                        RawAlignment::Exact {} => None,
                    };
                    if matches!(self.raw.encoding.resolved, Some(RawResolvedEncoding::Utf8))
                        && fill.is_some_and(|b| !b.is_ascii())
                    {
                        self.error(
                            Code::InvalidTypeParameters,
                            trace,
                            id,
                            "il riempimento UTF-8 deve essere un solo byte completo",
                        );
                    }
                    *length
                }
            };
            self.constraints(field, length, trace);
            let values = match &field.missing_value {
                RawMissing::Exact { raw } => vec![raw],
                RawMissing::AnyOf { raw_values } => {
                    let unique: HashSet<_> = raw_values.iter().collect();
                    if raw_values.is_empty() || unique.len() != raw_values.len() {
                        self.error(
                            Code::InvalidSchemaValue,
                            trace,
                            id,
                            "any_of per i valori mancanti richiede valori unici e non vuoti",
                        );
                    }
                    raw_values.iter().collect()
                }
                RawMissing::Spaces {} | RawMissing::NeverMissing {} => Vec::new(),
            };
            // Literal encoding checks require the explicit binding; no UTF-8 default.
            if matches!(self.raw.encoding.resolved, Some(RawResolvedEncoding::Utf8)) {
                for value in values {
                    if u64::try_from(value.len()).ok() != Some(u64::from(length)) {
                        self.error(
                            Code::InvalidTypeParameters,
                            trace,
                            id,
                            "il valore che indica l’assenza deve avere la stessa lunghezza in byte del campo",
                        );
                    }
                }
            }
        }
    }
    /// Check the delivered byte-domain, integer-range and calendar subset. Unsupported nodes
    /// remain blocking issues, even when another constraint is supported.
    /// Literal checks use the explicit UTF-8 binding currently accepted by the
    /// compiler; there is no implicit encoding selection for other profiles.
    /// Type mismatches are distinct from malformed parameters: Date requires
    /// Date, integer Range requires Numeric (never Decimal). Byte-domain and
    /// Regex predicates apply to any implemented type, on their declared target.
    fn constraints(&mut self, field: &RawFieldSpec, width: u32, trace: Option<&str>) {
        let id = Some(field.id.as_str());
        let alignment = match &field.physical {
            RawPhysical::Numeric { alignment, .. }
            | RawPhysical::Alphanumeric { alignment, .. } => alignment,
            RawPhysical::Date { .. } | RawPhysical::Decimal { .. } => &RawAlignment::Exact {},
        };
        for constraint in &field.constraints {
            if let RawConstraint::ReferenceData {
                datasets,
                fallback_values,
                metadata_bindings,
            } = constraint
            {
                self.reference_constraint(datasets, metadata_bindings, trace, id);
                if !fallback_values.is_empty() {
                    let mut fallback = field.clone();
                    fallback.constraints = vec![RawConstraint::AllowedValues {
                        values: fallback_values.clone(),
                        target: RawConstraintAllowedValuesTarget::Logical,
                    }];
                    self.constraints(&fallback, width, trace);
                }
                continue;
            }
            if let RawConstraint::Regex { pattern, .. } = constraint {
                // Compile each distinct pattern once per schema, including
                // failures. Programs are cloned cheaply into frozen field plans.
                let result = self
                    .regexes
                    .entry(pattern.clone())
                    .or_insert_with(|| {
                        if pattern.is_empty() {
                            Err("l’espressione regolare non può essere vuota".to_owned())
                        } else {
                            regex::bytes::Regex::new(pattern).map_err(|_| {
                                format!(
                                    "espressione regolare non valida o non supportata: {pattern}"
                                )
                            })
                        }
                    })
                    .clone();
                if let Err(message) = result {
                    self.error(Code::InvalidRegex, trace, id, message);
                }
                continue;
            }
            if let RawConstraint::Date { calendar_valid, .. } = constraint {
                if !matches!(field.physical, RawPhysical::Date { .. }) {
                    self.error(
                        Code::ConstraintTypeMismatch,
                        trace,
                        id,
                        "il vincolo sulla data richiede un campo data",
                    );
                }
                if !calendar_valid {
                    self.error(
                        Code::InvalidSchemaValue,
                        trace,
                        id,
                        "il controllo del calendario non può essere disattivato",
                    );
                }
                continue;
            }
            if let RawConstraint::NumericRange { min, max } = constraint {
                if !matches!(field.physical, RawPhysical::Numeric { .. }) {
                    self.error(
                        Code::ConstraintTypeMismatch,
                        trace,
                        id,
                        "numeric_range richiede un campo numerico",
                    );
                }
                let min = min.0.to_string().parse::<IntegerLiteral>();
                let max = max.0.to_string().parse::<IntegerLiteral>();
                match (min, max) {
                    (Ok(min), Ok(max)) if min <= max => (),
                    _ => self.error(
                        Code::InvalidSchemaValue,
                        trace,
                        id,
                        "numeric_range richiede interi con min <= max",
                    ),
                }
                continue;
            }
            let RawConstraint::AllowedValues { values, target } = constraint else {
                self.unsupported(true, trace, id, "tipo di vincolo");
                continue;
            };
            let unique: HashSet<_> = values.iter().collect();
            if values.is_empty() || unique.len() != values.len() {
                self.error(
                    Code::InvalidSchemaValue,
                    trace,
                    id,
                    "allowed_values richiede valori unici e non vuoti",
                );
            }
            if !matches!(self.raw.encoding.resolved, Some(RawResolvedEncoding::Utf8)) {
                continue; // Binding errors are emitted globally; no wrong encoding is assumed.
            }
            let Ok(width) = usize::try_from(width) else {
                self.error(
                    Code::RangeOverflow,
                    trace,
                    id,
                    "lunghezza del campo troppo grande per il dominio",
                );
                continue;
            };
            let fixed = matches!(target, RawConstraintAllowedValuesTarget::Raw)
                || matches!(
                    alignment,
                    RawAlignment::Exact {}
                        | RawAlignment::RightPad {
                            content_policy: RawAlignmentRightPadContentPolicy::PreserveWidth,
                            ..
                        }
                        | RawAlignment::LeftPad {
                            content_policy: RawAlignmentLeftPadContentPolicy::PreserveWidth,
                            ..
                        }
                );
            for value in values {
                let bytes = value.as_bytes();
                if (fixed && bytes.len() != width) || (!fixed && bytes.len() > width) {
                    self.error(
                        Code::InvalidTypeParameters,
                        trace,
                        id,
                        "la lunghezza di un valore del dominio non è compatibile con il campo",
                    );
                }
                // A logical literal is never padded/stripped by the compiler.
                // A fill on its stripping edge cannot occur in any extracted
                // logical value, so reject this unreachable literal as schema.
                if matches!(target, RawConstraintAllowedValuesTarget::Logical) {
                    let noncanonical = match alignment {
                        RawAlignment::RightPad {
                            fill_byte,
                            content_policy: RawAlignmentRightPadContentPolicy::StripTrailingFill,
                        } => bytes.last() == Some(fill_byte),
                        RawAlignment::LeftPad {
                            fill_byte,
                            content_policy: RawAlignmentLeftPadContentPolicy::StripLeadingFill,
                        } => bytes.first() == Some(fill_byte),
                        _ => false,
                    };
                    if noncanonical {
                        self.error(Code::InvalidTypeParameters, trace, id, "un valore logico del dominio deve essere già scritto nella forma dichiarata");
                    }
                }
            }
        }
    }

    fn reference(&mut self, record: &RawRecordSchema, id: &str) {
        if !record.fields.iter().any(|field| field.id == id) {
            self.error(
                Code::MissingFieldReference,
                Some(&record.id),
                Some(id),
                "il campo indicato non esiste nel tracciato",
            );
        }
    }
    fn finish(mut self) -> (Vec<SchemaIssue>, RegexPlans) {
        // Stable merge of structural and compiler diagnostics. Field IDs are lookup
        // labels, never lexical sort keys. Invalid duplicate IDs keep insertion ties.
        self.issues.sort_by_key(|issue| {
            let trace = issue
                .trace_id
                .as_ref()
                .and_then(|id| self.raw.traces.iter().position(|t| t.id == id.0));
            let trace_order = trace.map_or(0, |index| index + 1);
            let field_order = match (trace, &issue.field_id) {
                (Some(index), Some(id)) => self.raw.traces[index]
                    .fields
                    .iter()
                    .position(|f| f.id == id.0)
                    .map_or(usize::MAX - 1, |i| i + 1),
                (Some(_), None) if issue.code == Code::RecordLengthMismatch => usize::MAX,
                _ => 0,
            };
            (trace_order, field_order)
        });
        (self.issues, self.regexes)
    }
}

impl SchemaCompiler {
    /// True when `compile` takes this profile's policy itself: no policy, a
    /// namespace binding only, or read-only temporal checks.
    pub(crate) fn ordinary_policy(raw: &RawFlowSchema) -> bool {
        raw.persistence_policy.is_none()
            || crate::schema::namespace_binding::binding_only(raw)
            || temporal::read_only(raw)
    }
    pub fn compile(
        &self,
        raw: RawFlowSchema,
    ) -> Result<CompiledFlowSchema, SchemaCompilationError> {
        self.compile_ordinary(raw, &[])
    }
    /// `compile` with the sources of the other versions of a declared group.
    pub(crate) fn compile_ordinary(
        &self,
        raw: RawFlowSchema,
        other_versions: &[RawFlowSchema],
    ) -> Result<CompiledFlowSchema, SchemaCompilationError> {
        if crate::schema::namespace_binding::binding_only(&raw) || temporal::read_only(&raw) {
            let profile = self.compile_persistence_profile(&raw, other_versions)?;
            self.compile_scoped(raw, profile.policy().cloned())
        } else {
            self.compile_scoped(raw, None)
        }
    }
    /// A checked historical or namespace-only profile supplies policy metadata.
    /// Snapshot/historical producers remain gated; read-only temporal checks use
    /// the existing second pass. A namespace binding alone authorizes neither.
    pub(crate) fn compile_scoped(
        &self,
        raw: RawFlowSchema,
        audit_policy: Option<PersistencePolicy>,
    ) -> Result<CompiledFlowSchema, SchemaCompilationError> {
        let mut checks = Checks {
            raw: &raw,
            issues: lint_raw_schema(&raw),
            regexes: RegexPlans::new(),
        };
        if raw.regulatory_version.is_empty()
            || raw.regulatory_version.trim() != raw.regulatory_version
        {
            checks.error(
                Code::InvalidIdentifier,
                None,
                None,
                "regulatory_version non può essere vuota o avere spazi ai bordi",
            );
        }
        match &raw.encoding.resolved {
            None => checks.error(
                Code::MissingEncodingBinding,
                None,
                None,
                "la codifica va indicata in modo esplicito",
            ),
            Some(RawResolvedEncoding::Utf8) => (),
            Some(_) => checks.error(
                Code::UnsupportedEncoding,
                None,
                None,
                "il compilatore supporta solo UTF-8 esplicito",
            ),
        }
        if !raw
            .required_capabilities
            .contains(&RawFlowSchemaRequiredCapabilitiesItem::LocalV1)
        {
            checks.error(
                Code::MissingCapability,
                None,
                None,
                "la struttura fisica richiede local.v1",
            );
        }
        for record in &raw.traces {
            use RawFlowSchemaRequiredCapabilitiesItem as Need;
            let expressions = !record.named_conditions.is_empty()
                || !record.rules.is_empty()
                || record.fields.iter().any(|field| {
                    !field.presence.required_if.is_empty()
                        || !field.presence.forbidden_if.is_empty()
                })
                || (record.unique_keys.iter().flatten()).any(|key| key.when.is_some());
            let derived = record.derived_values.values().map(|plan| match plan {
                RawDerived::Substring { .. } => Need::DerivedSubstringV1,
                RawDerived::AgeInCompletedYears { .. } => Need::DerivedAgeInCompletedYearsV1,
                RawDerived::CalendarYearDelta { .. } => Need::DerivedCalendarYearDeltaV1,
                RawDerived::CalendarQuarter { .. } => Need::DerivedCalendarQuarterV1,
            });
            let mut needs = expressions
                .then_some(Need::ExpressionsV1)
                .into_iter()
                .chain(derived)
                .collect::<Vec<_>>();
            needs.dedup();
            for need in needs {
                if !raw.required_capabilities.contains(&need) {
                    checks.error(
                        Code::MissingCapability,
                        Some(&record.id),
                        None,
                        format!("le operazioni dichiarate richiedono la funzionalità {need:?}"),
                    );
                }
            }
        }
        for (index, capability) in raw.required_capabilities.iter().enumerate() {
            if raw.required_capabilities[..index].contains(capability) {
                checks.error(
                    Code::InvalidSchemaValue,
                    None,
                    None,
                    "funzionalità richiesta duplicata",
                );
            }
            if !matches!(
                capability,
                RawFlowSchemaRequiredCapabilitiesItem::LocalV1
                    | RawFlowSchemaRequiredCapabilitiesItem::ExpressionsV1
                    | RawFlowSchemaRequiredCapabilitiesItem::JoinsV1
                    | RawFlowSchemaRequiredCapabilitiesItem::JoinsSetsV1
                    | RawFlowSchemaRequiredCapabilitiesItem::JoinsConsensusV1
                    | RawFlowSchemaRequiredCapabilitiesItem::DerivedSubstringV1
                    | RawFlowSchemaRequiredCapabilitiesItem::DerivedAgeInCompletedYearsV1
                    | RawFlowSchemaRequiredCapabilitiesItem::DerivedCalendarYearDeltaV1
                    | RawFlowSchemaRequiredCapabilitiesItem::DerivedCalendarQuarterV1
                    | RawFlowSchemaRequiredCapabilitiesItem::ParametersCompareV1
                    | RawFlowSchemaRequiredCapabilitiesItem::PersistenceNamespaceBindingV1
            ) && !(audit_policy.is_some()
                && *capability == RawFlowSchemaRequiredCapabilitiesItem::PersistenceAuditV1)
                && !(*capability == RawFlowSchemaRequiredCapabilitiesItem::PersistenceCrossRunV1
                    && audit_policy.as_ref().is_some_and(|p| p.cross_run_validation.is_some()))
                && !(audit_policy.is_some()
                    && matches!(
                        capability,
                        RawFlowSchemaRequiredCapabilitiesItem::TemporalIntervalsV1
                            | RawFlowSchemaRequiredCapabilitiesItem::TemporalAfterDateV1
                            | RawFlowSchemaRequiredCapabilitiesItem::TemporalInactivityV1
                    ))
                // Internal inactivity qualification needs an actual checked
                // period/snapshot plan. An audit-only policy must not enable
                // a declared but unimplemented snapshot capability.
                && !(*capability == RawFlowSchemaRequiredCapabilitiesItem::HistoryExistenceV1
                    && audit_policy.as_ref().is_some_and(|policy| policy.snapshot.is_some()))
                && !(*capability == RawFlowSchemaRequiredCapabilitiesItem::PersistenceSnapshotV1
                    && audit_policy.as_ref().is_some_and(|policy| policy.snapshot.is_some()))
            {
                checks.error(
                    Code::UnsupportedCapability,
                    None,
                    None,
                    format!(
                        "la funzionalità {} non è supportata da questo compilatore",
                        serde_json::to_value(capability)
                            .ok()
                            .as_ref()
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_default()
                    ),
                );
            }
        }
        checks.unsupported(
            raw.persistence_policy.is_some() && audit_policy.is_none(),
            None,
            None,
            "persistence_policy",
        );
        let namespace_bindings = match crate::schema::namespace_binding::compile(&raw) {
            Ok(bindings) => bindings,
            Err((code, message)) => {
                checks.error(code, None, None, message);
                vec![]
            }
        };
        let dependencies = match reference::compile_dependencies(&raw.reference_data) {
            Ok(dependencies) => dependencies,
            Err((code, message)) => {
                checks.error(code, None, None, message);
                vec![]
            }
        };
        let parameters = match joins::compile_parameters(&raw.parameters) {
            Ok(parameters) => parameters,
            Err((code, message)) => {
                checks.error(code, None, None, message);
                vec![]
            }
        };
        let joins = match joins::compile_joins(&raw) {
            Ok(joins) => joins,
            Err((code, message)) => {
                checks.error(code, None, None, message);
                vec![]
            }
        };
        for (trace_index, record) in raw.traces.iter().enumerate() {
            checks.record(record, trace_index, &joins);
        }
        let (issues, regexes) = checks.finish();
        if issues
            .iter()
            .any(|issue| issue.severity == SchemaIssueSeverity::Error)
        {
            return Err(SchemaCompilationError { issues });
        }
        let fail = |trace: Option<&str>, field: Option<&str>, code, message: String| {
            SchemaCompilationError {
                issues: vec![SchemaIssue {
                    severity: SchemaIssueSeverity::Error,
                    code,
                    flow_id: Some(FlowId(raw.flow_id.clone())),
                    trace_id: trace.map(|s| TraceId(s.to_owned())),
                    field_id: field.map(|s| FieldId(s.to_owned())),
                    message,
                    source_note: None,
                }],
            }
        };
        let derived_tables = raw
            .traces
            .iter()
            .enumerate()
            .map(|(index, _)| {
                crate::schema::reference_binding::ReferenceBindings::cross(&raw, index, &joins)
                    .and_then(|bindings| crate::schema::derived::compile_scoped(&bindings))
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|(code, message)| fail(None, None, code, message))?;
        let mut local_rules = vec![Vec::new(); raw.traces.len()];
        let mut cross_rules = Vec::new();
        let mut cross_fields = vec![std::collections::BTreeSet::new(); raw.traces.len()];
        for (trace_index, record) in raw.traces.iter().enumerate() {
            let bindings = crate::schema::reference_binding::ReferenceBindings::cross(
                &raw,
                trace_index,
                &joins,
            )
            .map_err(|(code, message)| fail(Some(&record.id), None, code, message))?;
            for rule in rules::compile_rules(record, &regexes, &raw.reference_data, &bindings)
                .map_err(|(code, message)| fail(Some(&record.id), None, code, message))?
            {
                let dependencies = crate::schema::rule_dependencies::RuleDependencies::collect(
                    &rule,
                    trace_index,
                    &joins,
                    &derived_tables,
                )
                .map_err(|(code, message)| fail(Some(&record.id), None, code, message))?;
                if dependencies.joins.is_empty() && !dependencies.parameters {
                    local_rules[trace_index].push(rule);
                } else {
                    for &index in &dependencies.joins {
                        let join = joins.get(index).ok_or_else(|| {
                            fail(
                                Some(&record.id),
                                None,
                                Code::InternalCompilerInvariant,
                                "collegamento fra tracciati non coerente".into(),
                            )
                        })?;
                        joins::check_unbound_templates(join).map_err(|(code, message)| {
                            fail(Some(&record.id), None, code, message)
                        })?;
                    }
                    if rule.assertions.iter().any(|assertion| {
                        matches!(
                            assertion,
                            CompiledAssertion::Constraint {
                                constraint: CompiledConstraint::ReferenceData { .. },
                                ..
                            }
                        )
                    }) {
                        return Err(fail(
                            Some(&record.id),
                            None,
                            Code::UnsupportedConstruct,
                            "i dati di riferimento nelle regole fra tracciati non sono supportati"
                                .into(),
                        ));
                    }
                    for (trace, field) in dependencies.fields {
                        cross_fields
                            .get_mut(trace)
                            .ok_or_else(|| {
                                fail(
                                    None,
                                    None,
                                    Code::InternalCompilerInvariant,
                                    "tracciato non coerente nei controlli fra tracciati".into(),
                                )
                            })?
                            .insert(field);
                    }
                    cross_rules.push(CompiledCrossRecordRule {
                        source_trace: trace_index,
                        rule,
                    });
                }
            }
        }
        // Temporal declarations join the existing deterministic second pass.
        // Reuse its dependency closure, observer, sink and interruption gates.
        if let Some(policy) = &audit_policy {
            for (index, plan) in policy.temporal_rules.iter().enumerate() {
                let (owner, when, error_code, assertion, kind, message) = match plan {
                    TemporalPlan::IntervalExclusion(plan) => (
                        plan.owner_trace,
                        &plan.when,
                        &plan.error_code,
                        CompiledAssertion::IntervalExclusion(plan.clone()),
                        "interval_exclusion",
                        "La data cade all’interno di un periodo escluso, estremi non compresi.",
                    ),
                    TemporalPlan::AfterDateRestriction(plan) => (
                        plan.owner_trace,
                        &plan.when,
                        &plan.error_code,
                        CompiledAssertion::AfterDateRestriction(Box::new(plan.clone())),
                        "after_date_restriction",
                        "Valore non ammesso dopo la data di conclusione.",
                    ),
                    TemporalPlan::InactivityWithPauses(plan) => (
                        plan.owner_trace,
                        &CompiledExpr::Const(true),
                        &plan.error_code,
                        CompiledAssertion::InactivityWithPauses(plan.clone()),
                        "inactivity_with_pauses",
                        "Superata la soglia di inattività: manca la chiusura amministrativa prevista.",
                    ),
                };
                let rule = CompiledRule {
                    id: format!("temporal.{kind}.{index}").into(),
                    when: when.clone(),
                    assertions: vec![assertion],
                    error_code: error_code.clone(),
                    message_template: message.into(),
                };
                if raw.traces[owner]
                    .rules
                    .iter()
                    .any(|r| r.id == rule.id.as_ref())
                {
                    return Err(fail(
                        None,
                        None,
                        Code::InvalidSchemaValue,
                        "l’ID del controllo temporale coincide con quello di una regola".into(),
                    ));
                }
                let deps = crate::schema::rule_dependencies::RuleDependencies::collect(
                    &rule,
                    owner,
                    &joins,
                    &derived_tables,
                )
                .map_err(|(code, message)| fail(None, None, code, message))?;
                for &index in &deps.joins {
                    joins::check_unbound_templates(&joins[index])
                        .map_err(|(code, message)| fail(None, None, code, message))?;
                }
                for (trace, field) in deps.fields {
                    cross_fields[trace].insert(field);
                }
                cross_rules.push(CompiledCrossRecordRule {
                    source_trace: owner,
                    rule,
                });
            }
        }
        let mut traces = Vec::with_capacity(raw.traces.len());
        for (trace_index, ((record, rules), derived)) in raw
            .traces
            .iter()
            .zip(local_rules)
            .zip(derived_tables)
            .enumerate()
        {
            traces.push(
                compile_record(
                    record,
                    &regexes,
                    &raw.reference_data,
                    RecordLowering {
                        trace_index,
                        joins: &joins,
                        rules,
                        derived,
                        additional_fields: cross_fields[trace_index].iter().copied().collect(),
                    },
                )
                .map_err(|(code, message)| fail(Some(&record.id), None, code, message))?,
            );
        }
        let history_existence = history_existence::compile(&raw, &traces, &joins, &cross_rules)
            .map_err(|(code, message)| fail(None, None, code, message))?;
        CompiledFlowSchema::from_parts(FlowParts {
            key: SchemaKey {
                flow_id: FlowId(raw.flow_id.clone()),
                version: SchemaVersion(raw.schema_version.clone()),
            },
            schema_format_version: raw.schema_format_version,
            regulatory_version: raw.regulatory_version.clone().into(),
            source: raw.source.clone(),
            encoding: EncodingSpec::Utf8, // Only reachable after validating the explicit binding.
            traces,
            required_reference_data: dependencies,
            cross_record_plan: CrossRecordValidationPlan {
                // Format 3 honors an explicit Unknown policy for unavailable
                // targets. The explicit snapshot/history producer also admits
                // source omissions with recorded consent, without fake empty
                // files. Ordinary execution and formats1/2 retain their gate.
                required_traces: (0..raw.traces.len())
                    .filter(|index| {
                        // A rule on a run parameter has no join, but reads its own trace.
                        cross_rules.iter().any(|rule: &CompiledCrossRecordRule| {
                            rule.source_trace == *index && history_existence.is_empty()
                        }) || joins.iter().any(|join| {
                            (join.source_trace == *index && history_existence.is_empty())
                                || (join.target_trace == *index
                                    && (raw.schema_format_version != 3
                                        || !matches!(
                                            join.on_missing_trace,
                                            RelatedPolicy::Unknown { .. }
                                        )))
                        })
                    })
                    .collect(),
                joins,
                rules: cross_rules,
            },
            parameters,
            required_capabilities: raw
                .required_capabilities
                .iter()
                .map(|capability| {
                    Ok(match capability {
                        RawFlowSchemaRequiredCapabilitiesItem::LocalV1 => Capability::LocalV1,
                        RawFlowSchemaRequiredCapabilitiesItem::JoinsConsensusV1 => {
                            Capability::JoinConsensusV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::JoinsV1 => Capability::JoinsV1,
                        RawFlowSchemaRequiredCapabilitiesItem::JoinsSetsV1 => {
                            Capability::JoinSetsV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::ExpressionsV1 => {
                            Capability::ExpressionsV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::DerivedSubstringV1 => {
                            Capability::DerivedSubstringV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::DerivedAgeInCompletedYearsV1 => {
                            Capability::DerivedAgeInCompletedYearsV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::DerivedCalendarYearDeltaV1 => {
                            Capability::DerivedCalendarYearDeltaV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::DerivedCalendarQuarterV1 => {
                            Capability::DerivedCalendarQuarterV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::ParametersCompareV1 => {
                            Capability::ParametersCompareV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::PersistenceNamespaceBindingV1 => {
                            Capability::PersistenceNamespaceBindingV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::TemporalIntervalsV1
                            if audit_policy.is_some() =>
                        {
                            Capability::TemporalIntervalsV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::TemporalAfterDateV1
                            if audit_policy.is_some() =>
                        {
                            Capability::TemporalAfterDateV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::TemporalInactivityV1
                            if audit_policy.is_some() =>
                        {
                            Capability::TemporalInactivityV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::HistoryExistenceV1
                            if audit_policy
                                .as_ref()
                                .is_some_and(|policy| policy.snapshot.is_some()) =>
                        {
                            Capability::HistoryExistenceV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::PersistenceSnapshotV1
                            if audit_policy
                                .as_ref()
                                .is_some_and(|policy| policy.snapshot.is_some()) =>
                        {
                            Capability::PersistenceSnapshotV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::PersistenceCrossRunV1
                            if audit_policy
                                .as_ref()
                                .is_some_and(|p| p.cross_run_validation.is_some()) =>
                        {
                            Capability::PersistenceCrossRunV1
                        }
                        RawFlowSchemaRequiredCapabilitiesItem::PersistenceAuditV1
                            if audit_policy.is_some() =>
                        {
                            Capability::PersistenceAuditV1
                        }
                        _ => {
                            return Err(fail(
                                None,
                                None,
                                Code::UnsupportedCapability,
                                "funzionalità non supportata arrivata alla compilazione".into(),
                            ));
                        }
                    })
                })
                .collect::<Result<Vec<_>, SchemaCompilationError>>()?,
            persistence_policy: audit_policy,
            namespace_bindings,
            history_existence,
        })
        .map_err(|error| {
            fail(
                None,
                None,
                Code::InternalCompilerInvariant,
                error.to_string(),
            )
        })
    }
}

fn alignment(raw: &RawAlignment) -> AlignmentRule {
    match raw {
        RawAlignment::Exact {} => AlignmentRule::Exact,
        RawAlignment::RightPad {
            fill_byte,
            content_policy,
        } => AlignmentRule::RightPad {
            fill: *fill_byte,
            content_policy: match content_policy {
                RawAlignmentRightPadContentPolicy::StripTrailingFill => {
                    ContentBoundaryPolicy::StripTrailingFill
                }
                RawAlignmentRightPadContentPolicy::PreserveWidth => {
                    ContentBoundaryPolicy::PreserveWidth
                }
            },
        },
        RawAlignment::LeftPad {
            fill_byte,
            content_policy,
        } => AlignmentRule::LeftPad {
            fill: *fill_byte,
            content_policy: match content_policy {
                RawAlignmentLeftPadContentPolicy::StripLeadingFill => {
                    ContentBoundaryPolicy::StripLeadingFill
                }
                RawAlignmentLeftPadContentPolicy::PreserveWidth => {
                    ContentBoundaryPolicy::PreserveWidth
                }
            },
        },
    }
}
fn lexical(raw: &RawLexical) -> LexicalPlan {
    match raw {
        RawLexical::EncodedText {} => LexicalPlan::EncodedText,
        RawLexical::ByteSet {
            allowed_bytes,
            lowercase_bytes,
        } => {
            let mut class = ByteClass {
                allowed: [false; 256],
                lowercase: [false; 256],
            };
            for &byte in allowed_bytes {
                class.allowed[usize::from(byte)] = true;
            }
            for &byte in lowercase_bytes {
                class.lowercase[usize::from(byte)] = true;
            }
            LexicalPlan::ByteSet(Box::new(class))
        }
    }
}
fn compile_field(
    raw: &RawFieldSpec,
    regexes: &RegexPlans,
    record: &RawRecordSchema,
    dependencies: &[RawReferenceDataDependency],
) -> Result<CompiledFieldSpec, Code> {
    let (start, length, field_type, raw_alignment, raw_lexical) = match &raw.physical {
        RawPhysical::Numeric {
            start,
            length,
            alignment,
            lexical,
        } => (
            *start,
            *length,
            FieldType::Numeric,
            alignment,
            Some(lexical),
        ),
        RawPhysical::Alphanumeric {
            start,
            length,
            alignment,
            lexical,
        } => (
            *start,
            *length,
            FieldType::Alphanumeric,
            alignment,
            Some(lexical),
        ),
        RawPhysical::Decimal {
            start,
            length,
            scale,
            decimal_separator,
            sign_policy,
            ..
        } => (
            *start,
            *length,
            FieldType::Decimal(
                DecimalSpec::new(
                    usize::try_from(*length).map_err(|_| Code::RangeOverflow)?,
                    usize::try_from(*scale).map_err(|_| Code::RangeOverflow)?,
                    match decimal_separator {
                        RawPhysicalDecimalDecimalSeparator::Dot => b'.',
                    },
                    match sign_policy {
                        RawPhysicalDecimalSignPolicy::Unsigned => SignPolicy::Unsigned,
                    },
                )
                .ok_or(Code::InvalidTypeParameters)?,
            ),
            &RawAlignment::Exact {},
            None,
        ),
        RawPhysical::Date {
            start,
            length,
            format,
            ..
        } => (
            *start,
            *length,
            FieldType::Date(match format {
                RawPhysicalDateFormat::Ddmmyyyy => DateFormat::DdMmYyyy,
            }),
            &RawAlignment::Exact {},
            None,
        ),
    };
    let missing_value_policy = match &raw.missing_value {
        RawMissing::Spaces {} => MissingValuePolicy::Spaces,
        RawMissing::NeverMissing {} => MissingValuePolicy::NeverMissing,
        RawMissing::Exact { raw } => MissingValuePolicy::Exact(raw.as_bytes().to_vec()),
        RawMissing::AnyOf { raw_values } => {
            MissingValuePolicy::AnyOf(raw_values.iter().map(|s| s.as_bytes().to_vec()).collect())
        }
    };
    Ok(CompiledFieldSpec {
        id: FieldId(raw.id.clone()),
        name: raw.name.clone().into(),
        range: source_range(start, length)?,
        field_type,
        missing_value_policy,
        presence_policy: crate::schema::presence::compile_presence(&raw.presence, record)
            .map_err(|(code, _)| code)?,
        alignment: alignment(raw_alignment),
        lexical: raw_lexical.map(lexical),
        // Preflight checked shape/encoding/width; lower each literal once,
        // preserving bytes, target and declared order. Keep a typed refusal
        // here as well instead of silently dropping a future unsupported node.
        constraints: raw
            .constraints
            .iter()
            .filter(|constraint| !matches!(constraint, RawConstraint::ReferenceData { .. }))
            .chain(
                raw.constraints
                    .iter()
                    .filter(|constraint| matches!(constraint, RawConstraint::ReferenceData { .. })),
            )
            .map(|constraint| compile_constraint(constraint, regexes, dependencies))
            .collect::<Result<_, _>>()?,
        regulatory_metadata: raw.regulatory_metadata.clone(),
    })
}
fn compile_constraint(
    constraint: &RawConstraint,
    regexes: &RegexPlans,
    dependencies: &[RawReferenceDataDependency],
) -> Result<CompiledConstraint, Code> {
    match constraint {
        RawConstraint::ReferenceData {
            datasets,
            fallback_values,
            metadata_bindings,
        } => {
            if !metadata_bindings.is_empty() {
                return Err(Code::UnsupportedConstruct);
            }
            if datasets.is_empty() {
                return Err(Code::InvalidSchemaValue);
            }
            Ok(CompiledConstraint::ReferenceData {
                dataset_indexes: datasets
                    .iter()
                    .map(|id| {
                        dependencies
                            .iter()
                            .position(|d| d.id == *id)
                            .ok_or(Code::MissingReferenceDatasetDeclaration)
                    })
                    .collect::<Result<_, _>>()?,
                fallback_values: fallback_values
                    .iter()
                    .map(|value| value.as_bytes().to_vec())
                    .collect(),
                metadata_bindings: vec![],
            })
        }
        RawConstraint::AllowedValues { values, target } => Ok(CompiledConstraint::AllowedValues {
            values: values
                .iter()
                .map(|value| value.as_bytes().to_vec())
                .collect(),
            target: match target {
                RawConstraintAllowedValuesTarget::Raw => ValueTarget::Raw,
                RawConstraintAllowedValuesTarget::Logical => ValueTarget::Logical,
            },
        }),
        RawConstraint::NumericRange { min, max } => Ok(CompiledConstraint::Range {
            min: min
                .0
                .to_string()
                .parse()
                .map_err(|_| Code::InvalidSchemaValue)?,
            max: max
                .0
                .to_string()
                .parse()
                .map_err(|_| Code::InvalidSchemaValue)?,
        }),
        RawConstraint::Regex {
            pattern,
            r#match,
            target,
        } => Ok(CompiledConstraint::Regex {
            regex: regexes
                .get(pattern)
                .ok_or(Code::InternalCompilerInvariant)?
                .as_ref()
                .map_err(|_| Code::InvalidRegex)?
                .clone(),
            mode: match r#match {
                RawConstraintRegexMatch::Required => RegexMatch::Required,
                RawConstraintRegexMatch::Forbidden => RegexMatch::Forbidden,
            },
            target: match target {
                RawConstraintAllowedValuesTarget::Raw => ValueTarget::Raw,
                RawConstraintAllowedValuesTarget::Logical => ValueTarget::Logical,
            },
        }),
        RawConstraint::Date { format, .. } => Ok(CompiledConstraint::Date {
            format: match format {
                RawPhysicalDateFormat::Ddmmyyyy => DateFormat::DdMmYyyy,
            },
        }),
        _ => Err(Code::UnsupportedConstruct),
    }
}

fn index(record: &RawRecordSchema, id: &str) -> Result<usize, (Code, String)> {
    record
        .fields
        .iter()
        .position(|field| field.id == id)
        .ok_or((
            Code::MissingFieldReference,
            "il campo indicato non esiste nel tracciato".to_owned(),
        ))
}
/// Match the approved raw target vocabulary without deriving identity from a
/// field name. Only technical targets accept a nonempty technical_name.
fn identity_target(raw: &RawIdentitySpec) -> Result<IdentityTarget, (Code, String)> {
    match (&raw.target, &raw.technical_name) {
        (RawIdentitySpecTarget::SiocRecordId, None) => Ok(IdentityTarget::SiocRecordId),
        (RawIdentitySpecTarget::FiscalCode, None) => Ok(IdentityTarget::FiscalCode),
        (RawIdentitySpecTarget::EpisodeId, None) => Ok(IdentityTarget::EpisodeId),
        (RawIdentitySpecTarget::Technical, Some(name)) if !name.is_empty() => {
            Ok(IdentityTarget::Technical(name.as_str().into()))
        }
        _ => Err((
            Code::InvalidSchemaValue,
            "technical_name dell’identità serve solo per le destinazioni tecniche e non può essere vuoto"
                .into(),
        )),
    }
}
fn compile_key(raw: &RawRecordSchema, key: &RawRecordKey) -> Result<RecordKeyPlan, (Code, String)> {
    Ok(RecordKeyPlan {
        field_indexes: key
            .fields
            .iter()
            .map(|id| index(raw, id))
            .collect::<Result<_, _>>()?,
        error_code: key.error_code.parse().map_err(|_| {
            (
                Code::InvalidDiagnosticCode,
                "codice di errore della chiave non valido".to_owned(),
            )
        })?,
        when: key
            .when
            .as_ref()
            .map(|when| crate::schema::expression::compile_local_expr(when, raw))
            .transpose()?,
    })
}
struct RecordLowering<'a> {
    trace_index: usize,
    joins: &'a [CompiledJoinSpec],
    rules: Vec<CompiledRule>,
    derived: Vec<DerivedValuePlan>,
    additional_fields: Vec<usize>,
}
fn compile_record(
    raw: &RawRecordSchema,
    regexes: &RegexPlans,
    dependencies: &[RawReferenceDataDependency],
    lowering: RecordLowering<'_>,
) -> Result<CompiledRecordSchema, (Code, String)> {
    let fields = raw
        .fields
        .iter()
        .map(|field| compile_field(field, regexes, raw, dependencies))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|code| {
            (
                code,
                "creazione del campo non riuscita dopo i controlli preliminari".to_owned(),
            )
        })?;
    let key = compile_key(raw, &raw.record_key)?;
    let unique_keys = raw
        .unique_keys
        .iter()
        .flatten()
        .map(|key| compile_key(raw, key))
        .collect::<Result<Vec<_>, _>>()?;
    let derived_values = lowering.derived;
    for expression in unique_keys.iter().filter_map(|key| key.when.as_ref()) {
        if !crate::schema::derived::expression_is_local(expression, &derived_values)? {
            return Err((
                Code::UnsupportedConstruct,
                "la condizione di unique_keys non può dipendere da un altro tracciato".into(),
            ));
        }
    }
    for field in &fields {
        for expression in field
            .presence_policy()
            .required_if
            .iter()
            .chain(&field.presence_policy().forbidden_if)
        {
            if !crate::schema::derived::expression_is_local(expression, &derived_values)? {
                return Err((
                    Code::UnsupportedConstruct,
                    "l’obbligatorietà che dipende da un altro tracciato richiede una regola di secondo passaggio".into(),
                ));
            }
        }
    }
    let projection_plan = projection::compile(
        raw,
        lowering.trace_index,
        lowering.joins,
        &derived_values,
        &key.field_indexes,
        &lowering.additional_fields,
    )?;
    let deferred = raw
        .documented_non_executable_rules
        .iter()
        .map(|rule| {
            Ok(DocumentedNonExecutableRule {
                id: rule.id.clone().into(),
                field_indexes: rule
                    .fields
                    .iter()
                    .map(|id| index(raw, id))
                    .collect::<Result<Vec<_>, _>>()?,
                reason: rule.reason.clone().into(),
                decision_reference: rule.decision_reference.clone().into(),
            })
        })
        .collect::<Result<Vec<_>, (Code, String)>>()?;
    CompiledRecordSchema::from_parts(RecordParts {
        id: TraceId(raw.id.clone()),
        name: raw.name.clone().into(),
        record_length: usize::try_from(raw.record_length).map_err(|_| {
            (
                Code::RangeOverflow,
                "record_length supera il limite gestito".to_owned(),
            )
        })?,
        fields,
        local_rules: lowering.rules,
        derived_values,
        identity_plan: IdentityExtractionPlan {
            // Preflight checked targets and references; retain typed defensive
            // failures here rather than dropping an unresolved binding.
            bindings: raw
                .identity
                .iter()
                .map(|binding| {
                    Ok(IdentityBinding {
                        target: identity_target(binding)?,
                        field_index: index(raw, &binding.field)?,
                    })
                })
                .collect::<Result<Vec<_>, (Code, String)>>()?,
        },
        projection_plan,
        record_key: key,
        unique_keys,
        repeated_groups: vec![],
        documented_non_executable_rules: deferred,
    })
    .map_err(|error| (Code::InternalCompilerInvariant, error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_coordinates_are_checked_once_at_the_conversion_boundary() {
        assert_eq!(source_range(1, 3).unwrap(), ByteRange::new(0, 3).unwrap());
        assert_eq!(source_range(4, 2).unwrap(), ByteRange::new(3, 2).unwrap());
        assert_eq!(source_range(0, 3), Err(Code::InvalidPosition));
        assert_eq!(source_range(1, 0), Err(Code::ZeroLength));
        assert_eq!(source_range(u32::MAX, u32::MAX).is_err(), usize::BITS == 32);
    }
    #[test]
    fn construction_invariant_failures_are_typed_without_panics() {
        // Deliberately bypass preflight inside the private construction boundary.
        let mut raw: RawFlowSchema = serde_json::from_str(include_str!(
            "../../docs/schema-authoring/examples/schemas/local-flow.json"
        ))
        .unwrap();
        let record = &mut raw.traces[0];
        record.fields.truncate(1);
        record.record_key.fields = vec![record.fields[0].id.clone()];
        record.documented_non_executable_rules.clear();
        record.rules.clear();
        record.record_length = 1;
        let (code, message) = compile_record(
            record,
            &RegexPlans::new(),
            &[],
            RecordLowering {
                trace_index: 0,
                joins: &[],
                rules: vec![],
                derived: vec![],
                additional_fields: vec![],
            },
        )
        .unwrap_err();
        assert_eq!(code, Code::InternalCompilerInvariant);
        assert!(message.contains("fuori dal record"));
    }
}

#[path = "rules.rs"]
mod rules;

#[cfg(test)]
#[path = "inactivity_tests.rs"]
mod inactivity_tests;
