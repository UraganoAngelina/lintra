//! Checked persistence declarations, separate from an executable flow schema.
//! No repository, historical query, mutation or new runtime capability is enabled.
use super::{SchemaCompilationError, SchemaCompiler, joins};
use crate::schema::{
    compiled::{
        AlignmentRule, HistoricalIdentityInvariant, MissingValuePolicy, ParameterDefinition,
        PersistencePolicy, PolicyKey, SnapshotPlan, VersionCompatibility,
    },
    linter::{SchemaIssue, SchemaIssueCode as Code, SchemaIssueSeverity, lint_raw_schema},
    raw::*,
};
use crate::{
    ByteRange, FieldId, FlowId, SchemaKey, SchemaVersion, Sha256Digest, ValidationCode,
    schema_fingerprint,
};
use std::collections::{BTreeMap, HashSet};

/// Compiler-owned profile bindings. This artifact contains no executable flow
/// and cannot be passed to ValidationService as proof of historical validation.
/// All namespace indexes denote mandatory parameters; values are bound by the
/// future persistence preflight, never defaulted by this declaration compiler.
/// A profile cannot be deserialized from untrusted data as a compiled proof.
/// ```compile_fail
/// let _: lintra::CompiledPersistenceProfile = serde_json::from_str("{}").unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct CompiledPersistenceProfile {
    key: SchemaKey,
    schema_hash: Sha256Digest,
    parameters: Vec<ParameterDefinition>,
    policy: Option<PersistencePolicy>,
    record_keys: BTreeMap<usize, Vec<usize>>,
    compatible_schemas: Vec<(SchemaVersion, Sha256Digest)>,
    trace_ids: Vec<crate::TraceId>,
    namespace_bindings: Vec<crate::NamespaceBindingPlan>,
    identity_projections: BTreeMap<usize, IdentityProjection>,
    /// Physical PK extraction of every trace with a declared record key, for
    /// the read-only lookup of a record (U-CAD-07). Unlike the identity
    /// projections it exists for cross-run profiles too (SIOC, U-NORM-04),
    /// and nothing else reads it.
    record_key_plans: BTreeMap<usize, Vec<CanonicalKeyField>>,
    /// Whether a rule reads the facts of approved submissions.
    reads_history: bool,
}

/// Physical key extraction metadata only, never a partially validated field.
/// All offsets, policies and identifiers are bound once by the profile compiler.
#[derive(Debug, Clone)]
pub(crate) struct CanonicalKeyField {
    pub(crate) id: FieldId,
    pub(crate) name: String,
    pub(crate) range: ByteRange,
    pub(crate) alignment: AlignmentRule,
    pub(crate) missing: MissingValuePolicy,
}

impl CanonicalKeyField {
    /// " Campi controllati: 2.36 (Chiave progressivo record)." for the errors
    /// against history, which have the profile and not the compiled schema.
    pub(crate) fn checked<'a>(fields: impl IntoIterator<Item = &'a Self>) -> String {
        let names: Vec<_> = fields
            .into_iter()
            .map(|field| format!("{} ({})", field.id.0, field.name))
            .collect();
        format!(" Campi controllati: {}.", names.join(", "))
    }
}

#[derive(Debug, Clone)]
pub(crate) struct InvariantProjection {
    pub(crate) progressive: Vec<CanonicalKeyField>,
    pub(crate) event: Vec<CanonicalKeyField>,
    pub(crate) on_reassignment_error: ValidationCode,
}

/// PK and secondary projections refer to the same physical record definition.
/// This cannot be deserialized or supplied as proof of clinical validation.
#[derive(Debug, Clone)]
pub(crate) struct IdentityProjection {
    pub(crate) record_length: usize,
    pub(crate) record_key: Vec<CanonicalKeyField>,
    pub(crate) invariant: Option<InvariantProjection>,
}
impl CompiledPersistenceProfile {
    pub fn namespace_bindings(&self) -> &[crate::NamespaceBindingPlan] {
        &self.namespace_bindings
    }
    /// Complete trace inventory, including traces absent from a particular run.
    pub fn trace_ids(&self) -> &[crate::TraceId] {
        &self.trace_ids
    }
    pub fn schema_key(&self) -> &SchemaKey {
        &self.key
    }
    pub fn schema_hash(&self) -> &Sha256Digest {
        &self.schema_hash
    }
    pub fn parameters(&self) -> &[ParameterDefinition] {
        &self.parameters
    }
    pub fn policy(&self) -> Option<&PersistencePolicy> {
        self.policy.as_ref()
    }
    /// Checked current-schema PK field indexes, preserving author declaration order.
    pub fn record_key_fields(&self, trace_index: usize) -> Option<&[usize]> {
        self.record_keys.get(&trace_index).map(Vec::as_slice)
    }
    /// Actual source fingerprints used to establish declared-group compatibility.
    /// Labels alone never certify equivalence between two different PK layouts.
    pub fn compatible_schemas(&self) -> &[(SchemaVersion, Sha256Digest)] {
        &self.compatible_schemas
    }
    pub(crate) fn reads_history(&self) -> bool {
        self.reads_history
    }
    pub(crate) fn identity_projections(&self) -> &BTreeMap<usize, IdentityProjection> {
        &self.identity_projections
    }
    pub(crate) fn record_key_plans(&self) -> &BTreeMap<usize, Vec<CanonicalKeyField>> {
        &self.record_key_plans
    }
}

type Failure = (Code, String);
type CompatibleSources = Vec<(SchemaVersion, Sha256Digest)>;
fn invalid(message: &str) -> Failure {
    (Code::InvalidSchemaValue, message.into())
}
fn issue(raw: &RawFlowSchema, (code, message): Failure) -> SchemaCompilationError {
    SchemaCompilationError {
        issues: vec![SchemaIssue {
            severity: SchemaIssueSeverity::Error,
            code,
            flow_id: Some(FlowId(raw.flow_id.clone())),
            trace_id: None,
            field_id: None,
            message,
            source_note: None,
        }],
    }
}
fn label(value: &str) -> bool {
    !value.is_empty() && value.trim() == value
}
fn lint(raw: &RawFlowSchema) -> Result<(), SchemaCompilationError> {
    let issues = lint_raw_schema(raw);
    if issues
        .iter()
        .any(|i| i.severity == SchemaIssueSeverity::Error)
    {
        return Err(SchemaCompilationError { issues });
    }
    Ok(())
}
fn hash(raw: &RawFlowSchema) -> Result<Sha256Digest, Failure> {
    schema_fingerprint(raw).map_err(|_| {
        (
            Code::InternalCompilerInvariant,
            "impossibile calcolare l’impronta dello schema per l’archivio".into(),
        )
    })
}
fn parameter_id(parameter: &RawParameter) -> &str {
    match parameter {
        RawParameter::String { id, .. } | RawParameter::Integer { id, .. } => id,
    }
}
fn namespace(raw: &RawFlowSchema, ids: &[String]) -> Result<Vec<usize>, Failure> {
    if ids.is_empty() {
        return Err((
            Code::MissingParameterReference,
            "l’organizzazione dell’archivio richiede almeno un parametro dichiarato".into(),
        ));
    }
    let mut seen = HashSet::new();
    ids.iter()
        .map(|id| {
            if !seen.insert(id) {
                return Err(invalid(
                    "i parametri dell’organizzazione dell’archivio devono essere unici",
                ));
            }
            raw.parameters
                .iter()
                .position(|p| parameter_id(p) == id)
                .ok_or((
                    Code::MissingParameterReference,
                    "un parametro dell’organizzazione dell’archivio non è dichiarato".into(),
                ))
        })
        .collect()
}
fn key_fields(trace: &RawRecordSchema) -> Result<Vec<usize>, Failure> {
    if trace.record_key.fields.is_empty() {
        return Err((
            Code::InvalidRecordKey,
            "la chiave dell’archivio richiede almeno un campo".into(),
        ));
    }
    trace
        .record_key
        .error_code
        .parse::<ValidationCode>()
        .map_err(|_| {
            (
                Code::InvalidDiagnosticCode,
                "codice di errore della chiave del record non valido".into(),
            )
        })?;
    let mut seen = HashSet::new();
    trace
        .record_key
        .fields
        .iter()
        .map(|id| {
            if !seen.insert(id) {
                return Err((
                    Code::InvalidRecordKey,
                    "campo duplicato nella chiave dell’archivio".into(),
                ));
            }
            trace.fields.iter().position(|f| &f.id == id).ok_or((
                Code::MissingFieldReference,
                "la chiave dell’archivio cita un campo non dichiarato".into(),
            ))
        })
        .collect()
}
fn keys(
    raw: &RawFlowSchema,
    entries: &[RawPolicyKey],
    bindings: &mut BTreeMap<usize, Vec<usize>>,
) -> Result<Vec<PolicyKey>, Failure> {
    let mut seen = HashSet::new();
    entries
        .iter()
        .map(|entry| {
            if !seen.insert(&entry.trace) {
                return Err(invalid("la regola di archiviazione ripete un tracciato"));
            }
            let index = raw.traces.iter().position(|t| t.id == entry.trace).ok_or((
                Code::MissingTraceReference,
                "la regola di archiviazione cita un tracciato non dichiarato".into(),
            ))?;
            bindings.insert(index, key_fields(&raw.traces[index])?);
            Ok(PolicyKey { trace_index: index })
        })
        .collect()
}

/// An invariant selects two nonempty exact tuples, independently of the PK.
/// The first implementation supports the approved immutable binding contract:
/// one invariant per trace, same-version scope, same-event reactivation allowed.
/// Other declarations fail before input instead of gaining invented semantics.
fn invariants(
    raw: &RawFlowSchema,
    policy: &RawPersistence,
    record_keys: &mut BTreeMap<usize, Vec<usize>>,
) -> Result<Vec<HistoricalIdentityInvariant>, Failure> {
    if policy.history_identity_invariants.is_empty() {
        return Ok(vec![]);
    }
    if !matches!(
        policy.version_compatibility,
        RawPersistenceVersionCompatibility::SameSchemaVersion {}
    ) {
        return Err((
            Code::UnsupportedConstruct,
            "i controlli sull’identità storica richiedono same_schema_version".into(),
        ));
    }
    let mut traces = HashSet::new();
    policy
        .history_identity_invariants
        .iter()
        .map(|entry| {
            if !entry.reactivate_same_event {
                return Err((
                    Code::UnsupportedConstruct,
                    "il controllo sull’identità richiede la riattivazione esplicita dello stesso evento"
                        .into(),
                ));
            }
            let trace_index = raw
                .traces
                .iter()
                .position(|trace| trace.id == entry.trace)
                .ok_or((
                    Code::MissingTraceReference,
                    "il controllo sull’identità cita un tracciato non dichiarato".into(),
                ))?;
            if !traces.insert(trace_index) {
                return Err((
                    Code::UnsupportedConstruct,
                    "è ammesso un solo controllo sull’identità per tracciato".into(),
                ));
            }
            let trace = &raw.traces[trace_index];
            let resolve = |ids: &[String]| -> Result<Vec<usize>, Failure> {
                if ids.is_empty() {
                    return Err(invalid("i campi del controllo sull’identità non possono mancare"));
                }
                let mut seen = HashSet::new();
                ids.iter()
                    .map(|id| {
                        if !label(id) || !seen.insert(id) {
                            return Err(invalid(
                                "i campi del controllo sull’identità devono essere unici e senza spazi ai bordi",
                            ));
                        }
                        trace
                            .fields
                            .iter()
                            .position(|field| &field.id == id)
                            .ok_or((
                                Code::MissingFieldReference,
                                "il controllo sull’identità cita un campo non dichiarato".into(),
                            ))
                    })
                    .collect()
            };
            let progressive_fields = resolve(&entry.progressive_fields)?;
            let event_fields = resolve(&entry.event_fields)?;
            let on_reassignment_error = entry
                .on_reassignment_error
                .parse::<ValidationCode>()
                .map_err(|_| {
                    (
                        Code::InvalidDiagnosticCode,
                        "il controllo sull’identità richiede un codice di errore valido".into(),
                    )
                })?;
            record_keys.insert(trace_index, key_fields(trace)?);
            Ok(HistoricalIdentityInvariant {
                trace_index,
                progressive_fields,
                event_fields,
                on_reassignment_error,
                reactivate_same_event: true,
            })
        })
        .collect()
}

fn canonical_fields(
    trace: &RawRecordSchema,
    indexes: &[usize],
) -> Result<Vec<CanonicalKeyField>, Failure> {
    indexes
        .iter()
        .map(|&index| {
            let field = trace.fields.get(index).ok_or((
                Code::InternalCompilerInvariant,
                "campo dell’identità non coerente".into(),
            ))?;
            let (start, length, alignment) = match &field.physical {
                RawPhysical::Numeric {
                    start,
                    length,
                    alignment,
                    ..
                }
                | RawPhysical::Alphanumeric {
                    start,
                    length,
                    alignment,
                    ..
                } => (*start, *length, super::alignment(alignment)),
                RawPhysical::Date { start, length, .. }
                | RawPhysical::Decimal { start, length, .. } => {
                    (*start, *length, AlignmentRule::Exact)
                }
            };
            let missing = match &field.missing_value {
                RawMissing::Spaces {} => MissingValuePolicy::Spaces,
                RawMissing::NeverMissing {} => MissingValuePolicy::NeverMissing,
                RawMissing::Exact { raw } => MissingValuePolicy::Exact(raw.as_bytes().to_vec()),
                RawMissing::AnyOf { raw_values } => MissingValuePolicy::AnyOf(
                    raw_values
                        .iter()
                        .map(|value| value.as_bytes().to_vec())
                        .collect(),
                ),
            };
            Ok(CanonicalKeyField {
                name: field.name.clone(),
                id: FieldId(field.id.clone()),
                range: super::source_range(start, length)
                    .map_err(|code| (code, "posizione dell’identità non valida".into()))?,
                alignment,
                missing,
            })
        })
        .collect()
}

fn identity_projections(
    raw: &RawFlowSchema,
    keys: &BTreeMap<usize, Vec<usize>>,
    invariants: &[HistoricalIdentityInvariant],
) -> Result<BTreeMap<usize, IdentityProjection>, Failure> {
    if invariants.is_empty()
        && raw
            .persistence_policy
            .as_ref()
            .is_none_or(|policy| policy.snapshot.is_none())
    {
        return Ok(BTreeMap::new());
    }
    keys.iter()
        .map(|(&index, fields)| {
            let trace = &raw.traces[index];
            let invariant = invariants
                .iter()
                .find(|plan| plan.trace_index == index)
                .map(|plan| {
                    Ok::<_, Failure>(InvariantProjection {
                        progressive: canonical_fields(trace, &plan.progressive_fields)?,
                        event: canonical_fields(trace, &plan.event_fields)?,
                        on_reassignment_error: plan.on_reassignment_error.clone(),
                    })
                })
                .transpose()?;
            Ok((
                index,
                IdentityProjection {
                    record_length: usize::try_from(trace.record_length).map_err(|_| {
                        (
                            Code::RangeOverflow,
                            "lunghezza del record troppo grande per l’identità".into(),
                        )
                    })?,
                    record_key: canonical_fields(trace, fields)?,
                    invariant,
                },
            ))
        })
        .collect()
}

/// Key extraction semantics, excluding byte offset: a field can move between
/// versions while its declared ID, order, width, type, missing and logical-value
/// policies remain the same. No rename, width change or implicit conversion is
/// used to manufacture cross-version equivalence.
fn signature(trace: &RawRecordSchema) -> Result<Vec<(String, RawPhysical, RawMissing)>, Failure> {
    key_fields(trace)?
        .into_iter()
        .map(|index| {
            let field = &trace.fields[index];
            let mut physical = field.physical.clone();
            match &mut physical {
                RawPhysical::Numeric { start, .. }
                | RawPhysical::Alphanumeric { start, .. }
                | RawPhysical::Date { start, .. }
                | RawPhysical::Decimal { start, .. } => *start = 1,
            }
            Ok((field.id.clone(), physical, field.missing_value.clone()))
        })
        .collect()
}

fn profile_bindings(raw: &RawFlowSchema) -> Result<Vec<crate::NamespaceBindingPlan>, Failure> {
    crate::schema::namespace_binding::compile(raw)
}
fn binding_value_signature(field: &RawFieldSpec) -> (RawPhysical, RawMissing) {
    let mut physical = field.physical.clone();
    match &mut physical {
        RawPhysical::Numeric { start, .. }
        | RawPhysical::Alphanumeric { start, .. }
        | RawPhysical::Date { start, .. }
        | RawPhysical::Decimal { start, .. } => *start = 1,
    }
    (physical, field.missing_value.clone())
}

/// What a compatibility group must be by itself, before any of its members is
/// read: an ID and distinct versions, the current one included.
pub(crate) fn declared_group(raw: &RawFlowSchema) -> Result<HashSet<&str>, Failure> {
    let Some(RawPersistenceVersionCompatibility::DeclaredGroup {
        id,
        schema_versions,
    }) = (raw.persistence_policy.as_ref()).map(|policy| &policy.version_compatibility)
    else {
        return Ok(HashSet::new());
    };
    let mut versions = HashSet::new();
    if !label(id)
        || schema_versions
            .iter()
            .any(|v| !label(v) || !versions.insert(v.as_str()))
        || !versions.contains(raw.schema_version.as_str())
    {
        return Err(invalid(
            "il gruppo di compatibilità richiede un ID e versioni uniche, compresa quella corrente",
        ));
    }
    Ok(versions)
}

fn compatibility(
    raw: &RawFlowSchema,
    policy: &RawPersistence,
    other_versions: &[RawFlowSchema],
    selected_keys: &BTreeMap<usize, Vec<usize>>,
) -> Result<(VersionCompatibility, CompatibleSources), Failure> {
    let mut fingerprints = vec![(SchemaVersion(raw.schema_version.clone()), hash(raw)?)];
    match &policy.version_compatibility {
        RawPersistenceVersionCompatibility::SameSchemaVersion {} => {
            if !other_versions.is_empty() {
                return Err(invalid("l’archivio accetta una sola versione dello schema"));
            }
            Ok((VersionCompatibility::SameSchemaVersion, fingerprints))
        }
        RawPersistenceVersionCompatibility::DeclaredGroup {
            id,
            schema_versions,
        } => {
            let versions = declared_group(raw)?;
            let mut members = BTreeMap::new();
            for member in other_versions {
                if member.flow_id != raw.flow_id
                    || member.schema_version == raw.schema_version
                    || !versions.contains(member.schema_version.as_str())
                    || members
                        .insert(member.schema_version.as_str(), member)
                        .is_some()
                {
                    return Err(invalid(
                        "il gruppo di compatibilità ammette solo versioni distinte dello stesso flusso",
                    ));
                }
            }
            for version in schema_versions {
                if version == &raw.schema_version {
                    continue;
                }
                let member = members.get(version.as_str()).ok_or(invalid(
                    "ogni versione compatibile richiede il proprio schema",
                ))?;
                let member_policy = member.persistence_policy.as_ref().ok_or(invalid(
                    "una versione compatibile non dichiara l’organizzazione dell’archivio",
                ))?;
                if member_policy.namespace_bindings != policy.namespace_bindings
                    || member_policy.namespace_parameters != policy.namespace_parameters
                {
                    return Err(invalid(
                        "una versione compatibile cambia l’organizzazione dell’archivio",
                    ));
                }
                let foreign_namespace = namespace(member, &policy.namespace_parameters)?;
                for (current, foreign) in namespace(raw, &policy.namespace_parameters)?
                    .into_iter()
                    .zip(foreign_namespace)
                {
                    if std::mem::discriminant(&raw.parameters[current])
                        != std::mem::discriminant(&member.parameters[foreign])
                    {
                        return Err(invalid(
                            "una versione compatibile cambia il tipo di un parametro dell’organizzazione",
                        ));
                    }
                }
                // Binding compatibility includes the exact logical extraction
                // semantics even if the bound field is not a selected PK.
                for binding in &profile_bindings(raw)? {
                    let current = &raw.traces[binding.trace_index];
                    let foreign =
                        member
                            .traces
                            .iter()
                            .find(|t| t.id == current.id)
                            .ok_or(invalid(
                                "a una versione compatibile manca un tracciato dell’organizzazione",
                            ))?;
                    let field = &current.fields[binding.field_index];
                    let other = foreign
                        .fields
                        .iter()
                        .find(|f| f.id == field.id)
                        .ok_or(invalid(
                            "a una versione compatibile manca un campo dell’organizzazione",
                        ))?;
                    if binding_value_signature(field) != binding_value_signature(other) {
                        return Err(invalid(
                            "una versione compatibile cambia il significato del campo dell’organizzazione",
                        ));
                    }
                }
                for &index in selected_keys.keys() {
                    let current = &raw.traces[index];
                    let foreign = member.traces.iter().find(|t| t.id == current.id).ok_or((
                        Code::MissingTraceReference,
                        "a una versione compatibile manca un tracciato".into(),
                    ))?;
                    if signature(current)? != signature(foreign)? {
                        return Err(invalid(
                            "una versione compatibile cambia la chiave di un record",
                        ));
                    }
                }
                fingerprints.push((SchemaVersion(version.clone()), hash(member)?));
            }
            Ok((
                VersionCompatibility::DeclaredGroup {
                    id: id.as_str().into(),
                    schema_versions: schema_versions.iter().cloned().map(SchemaVersion).collect(),
                },
                fingerprints,
            ))
        }
    }
}

fn reads_history(raw: &RawFlowSchema) -> bool {
    raw.traces
        .iter()
        .flat_map(|trace| &trace.joins)
        .any(|join| !matches!(join.scope, RawJoinSpecScope::CurrentSubmission))
}

/// The history reader takes an approved source for its own only when the scope
/// of the approval is the namespace of the source. A profile that reads history
/// must hold to that in every version whose sources it can read back.
fn check_history_scope(
    raw: &RawFlowSchema,
    other_versions: &[RawFlowSchema],
) -> Result<(), Failure> {
    if !reads_history(raw) {
        return Ok(());
    }
    for policy in std::iter::once(raw)
        .chain(other_versions)
        .filter_map(|schema| schema.persistence_policy.as_ref())
    {
        if let Some(snapshot) = &policy.snapshot
            && snapshot.scope_parameters.iter().collect::<HashSet<_>>()
                != policy.namespace_parameters.iter().collect::<HashSet<_>>()
        {
            return Err(invalid(
                "uno snapshot letto come storico richiede gli stessi parametri per ambito e organizzazione",
            ));
        }
    }
    Ok(())
}

/// Lower only the already specified immutable/explicit/atomic contract. Bool
/// flags are checked even for callers constructing RawSnapshot directly.
fn compile_snapshot(
    raw: &RawFlowSchema,
    policy: &RawPersistence,
) -> Result<Option<SnapshotPlan>, Failure> {
    let Some(snapshot) = &policy.snapshot else {
        return Ok(None);
    };
    if !snapshot.approved_immutable
        || !snapshot.require_explicit_approval
        || !snapshot.missing_trace_policy.present_trace_is_complete
    {
        return Err(invalid(
            "le revisioni richiedono un’approvazione esplicita e tracciati completi",
        ));
    }
    if !raw
        .required_capabilities
        .contains(&RawFlowSchemaRequiredCapabilitiesItem::PersistenceSnapshotV1)
    {
        return Err((
            Code::MissingCapability,
            "le revisioni richiedono persistence.snapshot.v1".into(),
        ));
    }
    let scope_parameters = namespace(raw, &snapshot.scope_parameters)?;
    let find_integer = |id: &str| -> Result<usize, Failure> {
        raw.parameters
            .iter()
            .position(|p| parameter_id(p) == id && matches!(p, RawParameter::Integer { .. }))
            .ok_or((
                Code::MissingParameterReference,
                "il periodo della revisione richiede parametri interi dichiarati".into(),
            ))
    };
    let year_parameter = find_integer(&snapshot.period.year_parameter)?;
    let quarter_parameter = find_integer(&snapshot.period.quarter_parameter)?;
    if year_parameter == quarter_parameter
        || scope_parameters.contains(&year_parameter)
        || scope_parameters.contains(&quarter_parameter)
    {
        return Err(invalid(
            "i parametri di ambito e periodo della revisione devono essere distinti",
        ));
    }
    let warning = &snapshot.missing_trace_policy.warning_code;
    if !warning.starts_with("W_")
        || !warning
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
        || warning.len() <= 2
    {
        return Err((
            Code::InvalidDiagnosticCode,
            "codice di avviso della revisione non valido".into(),
        ));
    }
    Ok(Some(SnapshotPlan {
        scope_parameters,
        year_parameter,
        quarter_parameter,
        missing_trace_warning_code: warning.as_str().into(),
    }))
}

impl SchemaCompiler {
    /// Compile namespace, intra-run key and cross-run audit declarations using
    /// actual PKs and explicit sources for other group versions. The existing
    /// runtime `compile` gate continues to reject active persistence until its
    /// execution/storage prerequisites are implemented. No profile is runnable.
    /// Snapshot and identity declarations support the approval coordinator.
    /// Temporal metadata may include the snapshot period needed by inactivity.
    /// Executable public entry points independently reject combined historical
    /// obligations until their producer is integrated; this profile is no proof
    /// of a completed validation or an approved snapshot.
    pub fn compile_persistence_profile(
        &self,
        raw: &RawFlowSchema,
        other_versions: &[RawFlowSchema],
    ) -> Result<CompiledPersistenceProfile, SchemaCompilationError> {
        lint(raw)?;
        for member in other_versions {
            lint(member)?;
        }
        let lowered = || -> Result<CompiledPersistenceProfile, Failure> {
            let namespace_bindings = crate::schema::namespace_binding::compile(raw)?;
            let parameters = joins::compile_parameters(&raw.parameters)?;
            for member in other_versions {
                joins::compile_parameters(&member.parameters)?;
            }
            let mut profile = CompiledPersistenceProfile {
                key: SchemaKey {
                    flow_id: FlowId(raw.flow_id.clone()),
                    version: SchemaVersion(raw.schema_version.clone()),
                },
                schema_hash: hash(raw)?,
                parameters,
                policy: None,
                namespace_bindings,
                record_keys: BTreeMap::new(),
                identity_projections: BTreeMap::new(),
                record_key_plans: BTreeMap::new(),
                reads_history: reads_history(raw),
                compatible_schemas: vec![],
                trace_ids: raw
                    .traces
                    .iter()
                    .map(|t| crate::TraceId(t.id.clone()))
                    .collect(),
            };
            let Some(policy) = &raw.persistence_policy else {
                if raw
                    .required_capabilities
                    .contains(&RawFlowSchemaRequiredCapabilitiesItem::PersistenceCrossRunV1)
                {
                    return Err(invalid(
                        "il confronto fra invii richiede una regola esplicita",
                    ));
                }
                if !other_versions.is_empty() {
                    return Err(invalid(
                        "senza archivio non esiste un gruppo di compatibilità",
                    ));
                }
                return Ok(profile);
            };
            // This entry point returns metadata, never an executable flow or an
            // approval. Inactivity needs the existing snapshot.period binding.
            // Ordinary/historical-audit executable entry points retain their
            // independent fail-closed checks on unintegrated obligations.
            let temporal_rules = super::temporal::compile(raw)?;
            if (!policy.cross_run_audit.is_empty()
                || !policy.history_identity_invariants.is_empty())
                && !raw
                    .required_capabilities
                    .contains(&RawFlowSchemaRequiredCapabilitiesItem::PersistenceAuditV1)
            {
                return Err((
                    Code::MissingCapability,
                    "il confronto con lo storico richiede persistence.audit.v1".into(),
                ));
            }
            let namespace_parameters = namespace(raw, &policy.namespace_parameters)?;
            check_history_scope(raw, other_versions)?;
            let run_uniqueness = keys(raw, &policy.run_uniqueness, &mut profile.record_keys)?;
            let cross_run_audit = keys(raw, &policy.cross_run_audit, &mut profile.record_keys)?;
            let history_identity_invariants = invariants(raw, policy, &mut profile.record_keys)?;
            profile.identity_projections =
                identity_projections(raw, &profile.record_keys, &history_identity_invariants)?;
            profile.record_key_plans = profile
                .record_keys
                .iter()
                .map(|(&index, fields)| Ok((index, canonical_fields(&raw.traces[index], fields)?)))
                .collect::<Result<_, Failure>>()?;
            let (version_compatibility, fingerprints) =
                compatibility(raw, policy, other_versions, &profile.record_keys)?;
            profile.compatible_schemas = fingerprints;
            profile.policy = Some(PersistencePolicy {
                cross_run_validation: crate::schema::cross_run::compile(
                    raw,
                    &profile.parameters,
                    &cross_run_audit,
                )?,
                namespace_parameters,
                version_compatibility,
                run_uniqueness,
                cross_run_audit,
                history_identity_invariants,
                snapshot: compile_snapshot(raw, policy)?,
                temporal_rules,
            });
            Ok(profile)
        };
        lowered().map_err(|error| issue(raw, error))
    }
}
