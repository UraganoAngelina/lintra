//! Streaming producer and pinned, namespace-scoped lifecycle evidence. SQL and
//! cryptography remain application dependencies, never engine responsibilities.
use crate::engine::{
    flow_execution::FlowRecordObserver,
    projected_context::{HistoricalAnswer, HistoricalSetContext},
    record_validator::OperandValidity,
};
use crate::persistence::history::*;
use crate::*;
use chrono::Datelike;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    error::Error,
    fmt,
};
type Technical = Box<dyn Error + Send + Sync>;

/// Caller supplies a concrete origin claim and the document it actually read.
/// This public input is not a verified fact or an approval capability.
pub struct HistoricalOriginClaim {
    pub join_id: JoinId,
    pub correlation: Vec<Vec<u8>>,
    pub year: u16,
    pub quarter: u8,
    pub reference: String,
    pub responsible: String,
    pub recorded_at: String,
}
#[derive(Clone)]
pub struct HistoricalOriginAttestation {
    claim: OriginClaim,
    digest: Sha256Digest,
    /// Protected entity of the run that listed it, when the claim comes from a
    /// [`MissingHistoricalOrigin`]: it binds namespace, schema and plan.
    entity: Option<Fingerprint>,
}
#[derive(Clone)]
struct OriginClaim {
    join_id: JoinId,
    correlation: JoinKey,
    correlation_arity: usize,
    period: HistoryPeriod,
    reference: String,
    responsible: String,
    recorded_at: String,
}
impl fmt::Debug for HistoricalOriginAttestation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HistoricalOriginAttestation { .. }")
    }
}
impl HistoricalOriginAttestation {
    /// Explicit C1 claim; verifies document identity, not external clinical
    /// truth. The resulting origin is visible only after snapshot approval.
    pub fn from_document(
        claim: HistoricalOriginClaim,
        document: &[u8],
        expected: Sha256Digest,
    ) -> Result<Self, PersistenceError> {
        let period = HistoryPeriod {
            year: claim.year,
            quarter: claim.quarter,
        };
        period.validate()?;
        let arity = claim.correlation.len();
        let correlation = crate::context::join_key::build_join_key_from_components(
            claim.correlation.iter().map(|v| Ok(v.as_slice())),
        )
        .map_err(|_| PersistenceError::CorruptStorage)?;
        if Sha256Digest(Sha256::digest(document).into()) != expected
            || document.is_empty()
            || claim.reference.trim().is_empty()
            || claim.responsible.trim().is_empty()
            || claim.reference.chars().any(char::is_control)
            || claim.responsible.chars().any(char::is_control)
            || chrono::DateTime::parse_from_rfc3339(&claim.recorded_at).is_err()
        {
            return Err(PersistenceError::CorruptStorage);
        }
        Ok(Self {
            digest: expected,
            entity: None,
            claim: OriginClaim {
                join_id: claim.join_id,
                correlation,
                correlation_arity: arity,
                period,
                reference: claim.reference,
                responsible: claim.responsible,
                recorded_at: claim.recorded_at,
            },
        })
    }
}

/// An entity that source records of one snapshot run correlate with, whose
/// historical existence stayed Unknown for lack of any C1 origin: no live
/// initial in the qualified inventory, no origin in the archive, none
/// attested with the run (U-CAD-04). Listing it changes no outcome.
///
/// The correlation values stay here. A caller cites the entity by join,
/// source trace and source lines; [`Self::correlation_display`] exists only
/// for a native confirmation outside any webview, and [`Self::attest`] builds
/// the claim from the record's own values, so an attestation can never name
/// another entity than the one listed.
#[derive(Clone)]
pub struct MissingHistoricalOrigin {
    join_id: JoinId,
    trace_id: TraceId,
    lines: Vec<u64>,
    fields: Vec<FieldId>,
    correlation: JoinKey,
    entity: Fingerprint,
    encoding: EncodingSpec,
}
impl fmt::Debug for MissingHistoricalOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MissingHistoricalOrigin")
            .field("join_id", &self.join_id)
            .field("trace_id", &self.trace_id)
            .field("lines", &self.lines)
            .finish_non_exhaustive()
    }
}
impl MissingHistoricalOrigin {
    pub fn join_id(&self) -> &JoinId {
        &self.join_id
    }
    /// Trace of the source records that cite the entity.
    pub fn trace_id(&self) -> &TraceId {
        &self.trace_id
    }
    /// Input lines of those records, in input order, at least one.
    pub fn lines(&self) -> &[u64] {
        &self.lines
    }
    fn components(&self) -> Vec<&[u8]> {
        // The v1 frames this key was built with: 8-byte big-endian length,
        // then the bytes; build_join_key_from_components guarantees them.
        let mut rest = self.correlation.as_bytes();
        let mut components = Vec::with_capacity(self.fields.len());
        while let Some((length, tail)) = rest.split_first_chunk::<8>() {
            let length = usize::try_from(u64::from_be_bytes(*length)).unwrap_or(usize::MAX);
            let Some((value, tail)) = tail.split_at_checked(length) else {
                break;
            };
            components.push(value);
            rest = tail;
        }
        components
    }
    /// Field IDs and logical values of the correlation, for the operator's
    /// native confirmation only; never for logs, reports or IPC. Rendered as
    /// diagnostics render values in the schema encoding: controls (NUL
    /// included) and backslashes escaped, exact hex when the text was escaped
    /// or lossy, so a native text API never truncates or hides part of it
    /// (Codex U-CAD-04 R1-01). The attestation still uses the raw bytes.
    pub fn correlation_display(&self) -> Vec<(FieldId, DiagnosticValue)> {
        self.fields
            .iter()
            .cloned()
            .zip(
                self.components()
                    .into_iter()
                    .map(|v| render_diagnostic_value(v, &self.encoding)),
            )
            .collect()
    }
    /// C1 attestation of exactly this entity, with the same checks as
    /// [`HistoricalOriginAttestation::from_document`]; the run still checks
    /// the origin period against its own, and refuses the attestation outside
    /// the namespace, schema and plan that listed the entity. `recorded_at` is
    /// the caller's clock, kept as RFC 3339 UTC to the second.
    #[allow(clippy::too_many_arguments)]
    pub fn attest(
        &self,
        year: u16,
        quarter: u8,
        reference: String,
        responsible: String,
        recorded_at: std::time::SystemTime,
        document: &[u8],
        expected: Sha256Digest,
    ) -> Result<HistoricalOriginAttestation, PersistenceError> {
        // As any other unusable time: an error, where `DateTime::from` panics.
        let recorded_at = super::historical_validation::source_time(recorded_at)
            .filter(|time| (0..=9999).contains(&time.year()))
            .ok_or(PersistenceError::CorruptStorage)?
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let mut attestation = HistoricalOriginAttestation::from_document(
            HistoricalOriginClaim {
                join_id: self.join_id.clone(),
                correlation: self.components().into_iter().map(<[u8]>::to_vec).collect(),
                year,
                quarter,
                reference,
                responsible,
                recorded_at,
            },
            document,
            expected,
        )?;
        attestation.entity = Some(self.entity.clone());
        Ok(attestation)
    }
}

#[derive(Default)]
struct Lifecycle {
    live: HashMap<Fingerprint, bool>,
    origins: HashMap<Fingerprint, HistoryOrigin>,
    complete: BTreeSet<u32>,
    gaps: HashMap<Fingerprint, BTreeSet<u32>>,
    global_gaps: BTreeSet<u32>,
    unperioded_gap: bool,
}
impl Lifecycle {
    fn apply(
        &mut self,
        period: HistoryPeriod,
        present: bool,
        complete: bool,
        rows: &[HistoryFactRow],
        origins: &[HistoryOrigin],
    ) -> Result<(), PersistenceError> {
        if present {
            self.live.clear();
            for row in rows {
                if let Some(entity) = &row.entity {
                    let positive = self.live.entry(entity.clone()).or_default();
                    *positive |= row.assessment == HistoryAssessment::Positive;
                }
            }
        }
        let n = period.ordinal();
        if complete {
            self.complete.insert(n);
        } else {
            self.global_gaps.insert(n);
        }
        for row in rows {
            if matches!(row.assessment, HistoryAssessment::Indeterminate { .. }) {
                if let Some(entity) = &row.entity {
                    self.gaps.entry(entity.clone()).or_default().insert(n);
                } else {
                    self.global_gaps.insert(n);
                }
            }
        }
        for origin in origins {
            if let Some(previous) = self.origins.get(&origin.entity) {
                if previous != origin {
                    return Err(PersistenceError::CorruptStorage);
                }
            } else {
                self.origins.insert(origin.entity.clone(), origin.clone());
            }
        }
        Ok(())
    }
    fn exists(&self, entity: &Fingerprint, period: HistoryPeriod) -> TruthValue {
        // L1: only this qualified live inventory contributes. A superseded or
        // omitted initial never reappears from an immutable audit snapshot.
        if self.live.get(entity).copied().unwrap_or(false) {
            return TruthValue::True;
        }
        let unknown = TruthValue::Unknown(UnknownReason::IncompleteRelatedContext);
        let Some(origin) = self.origins.get(entity) else {
            return unknown;
        };
        if self.unperioded_gap || origin.from.ordinal() > period.ordinal() {
            return unknown;
        }
        for n in origin.from.ordinal()..=period.ordinal() {
            if !self.complete.contains(&n)
                || self.global_gaps.contains(&n)
                || self.gaps.get(entity).is_some_and(|gaps| gaps.contains(&n))
            {
                return unknown;
            }
        }
        TruthValue::False
    }
}

/// All retained clinical-row material is reduced to protected tokens and minimal
/// assessments. Source coordinates are ephemeral, for the current engine only.
pub(crate) struct HistoryCollector<'a> {
    schema: &'a CompiledFlowSchema,
    profile: &'a CompiledPersistenceProfile,
    namespace: PersistenceNamespace,
    period: HistoryPeriod,
    repository: &'a dyn PersistentContextRepository,
    protector: &'a IdentityProtector,
    cancellation: &'a CancellationToken,
    generation: Option<SnapshotRevision>,
    views: Vec<Lifecycle>,
    current: Vec<Vec<HistoryFactRow>>,
    sources: Vec<(usize, TraceId, u64, Option<Fingerprint>)>,
    /// First correlation key seen per (predicate, source entity): only what
    /// `missing_origins` needs to attest that exact entity.
    keys: HashMap<(usize, Fingerprint), JoinKey>,
    source_validity: HashMap<(TraceId, u64), Box<[OperandValidity]>>,
    results: HashMap<(usize, TraceId, u64), HistoricalAnswer>,
    pub(crate) projections: Vec<ProjectedHistoricalRecord>,
    token_count: u64,
    /// Ordinal of the first token of the record last observed.
    record_ordinal: u64,
    finished: bool,
}
pub(crate) struct HistoryCollectorSetup<'a> {
    pub(crate) schema: &'a CompiledFlowSchema,
    pub(crate) profile: &'a CompiledPersistenceProfile,
    pub(crate) namespace: PersistenceNamespace,
    pub(crate) period: HistoryPeriod,
    pub(crate) repository: &'a dyn PersistentContextRepository,
    pub(crate) protector: &'a IdentityProtector,
    pub(crate) cancellation: &'a CancellationToken,
}
impl<'a> HistoryCollector<'a> {
    pub(crate) fn new(
        setup: HistoryCollectorSetup<'a>,
        origins: Vec<HistoricalOriginAttestation>,
        replay_submission: &str,
    ) -> Result<Self, HistoricalValidationError> {
        let HistoryCollectorSetup {
            schema,
            profile,
            namespace,
            period,
            repository,
            protector,
            cancellation,
        } = setup;
        protector
            .verify_audit(&repository.load_protection_audit()?)
            .map_err(HistoricalValidationError::Protection)?;
        let generation = repository.current_generation(&namespace)?;
        let mut result = Self {
            schema,
            profile,
            namespace,
            period,
            repository,
            protector,
            cancellation,
            generation,
            views: (0..schema.history_existence().len())
                .map(|_| Lifecycle::default())
                .collect(),
            current: vec![Vec::new(); schema.history_existence().len()],
            sources: Vec::new(),
            keys: HashMap::new(),
            source_validity: HashMap::new(),
            results: HashMap::new(),
            projections: Vec::new(),
            token_count: 0,
            record_ordinal: 0,
            finished: false,
        };
        result.load_history(replay_submission)?;
        for attestation in origins {
            let index = schema
                .history_existence()
                .iter()
                .position(|p| {
                    p.joins().any(|join| {
                        schema.cross_record_plan().joins[join].id == attestation.claim.join_id
                    })
                })
                .ok_or(HistoricalValidationError::InvalidRequest)?;
            if attestation.claim.correlation_arity
                != schema.cross_record_plan().joins[schema.history_existence()[index].join_index()]
                    .source_fields
                    .len()
            {
                return Err(HistoricalValidationError::InvalidRequest);
            }
            if attestation.claim.period.ordinal() > period.ordinal() {
                return Err(HistoricalValidationError::InvalidRequest);
            }
            let entity = result.entity(index, &attestation.claim.correlation)?;
            if attestation.entity.is_some_and(|listed| listed != entity) {
                return Err(HistoricalValidationError::InvalidRequest);
            }
            let origin = HistoryOrigin {
                entity,
                from: attestation.claim.period,
                evidence_sha256: attestation.digest,
                evidence_reference: attestation.claim.reference,
                responsible: attestation.claim.responsible,
                recorded_at: attestation.claim.recorded_at,
            };
            if let Some(previous) = result.views[index]
                .origins
                .insert(origin.entity.clone(), origin.clone())
                && previous != origin
            {
                return Err(HistoricalValidationError::InvalidRequest);
            }
        }
        Ok(result)
    }
    fn checkpoint(&self) -> Result<(), PersistenceError> {
        let actual = self.repository.current_generation(&self.namespace)?;
        if actual != self.generation {
            return Err(PersistenceError::GenerationConflict {
                expected: self.generation,
                actual,
            });
        }
        Ok(())
    }
    fn entity(
        &self,
        index: usize,
        key: &JoinKey,
    ) -> Result<Fingerprint, HistoricalValidationError> {
        let plan = &self.schema.history_existence()[index];
        let join = &self.schema.cross_record_plan().joins[plan.join_index()];
        let scope = IdentityProtectionScope::new(
            self.namespace.clone(),
            self.profile.schema_key().flow_id.clone(),
            PersistenceSchemaScope::SchemaVersion {
                version: self.profile.schema_key().version.clone(),
            },
            self.schema.traces()[join.target_trace].id().clone(),
            format!("history.entity.v1:{}", plan.definition_hash()),
        )
        .map_err(HistoricalValidationError::Protection)?;
        Ok(self
            .protector
            .protect_key(&scope, key)
            .map_err(HistoricalValidationError::Protection)?
            .key_fingerprint()
            .clone())
    }
    fn load_history(&mut self, replay_submission: &str) -> Result<(), HistoricalValidationError> {
        let mut after = None;
        // Reconstruct a replay from the same predecessor inventory as its
        // original execution. Later approved origins/facts must not silently
        // enter that immutable candidate. Still verify every later inventory
        // and the pinned generation: replay never bypasses integrity or CAS.
        let mut replay_boundary = false;
        let mut later_period = false;
        loop {
            if self.cancellation.is_cancelled() {
                return Err(HistoricalValidationError::Cancelled);
            }
            self.checkpoint()?;
            let page = self
                .repository
                .load_submission_page(&self.namespace, after)?;
            if page.len() > 128 {
                return Err(PersistenceError::CorruptStorage.into());
            }
            if page.is_empty() {
                break;
            }
            for (revision, source) in page {
                self.checkpoint()?;
                let expected = after
                    .map(|r: SnapshotRevision| r.next())
                    .transpose()
                    .map_err(|_| PersistenceError::RevisionOverflow)?
                    .unwrap_or(SnapshotRevision::new(1));
                if revision != expected
                    || Some(revision) > self.generation
                    || source.namespace() != &self.namespace
                {
                    return Err(PersistenceError::CorruptStorage.into());
                }
                self.protector
                    .verify_submission(&source)
                    .map_err(HistoricalValidationError::Protection)?;
                after = Some(revision);
                if source.state() != SessionState::ApprovedImmutable
                    || source.schema_key().flow_id != self.profile.schema_key().flow_id
                {
                    continue;
                }
                let period = super::session::historical_period(&source)?;
                later_period |= period.is_some_and(|p| p.ordinal() > self.period.ordinal());
                let inventory = self
                    .repository
                    .load_history_facts(&self.namespace, revision)?
                    .ok_or(PersistenceError::CorruptStorage)?;
                if inventory.source() != &source || inventory.revision() != revision {
                    return Err(PersistenceError::CorruptStorage.into());
                }
                if source.submission_id() == replay_submission {
                    // Only the same session replays its original boundary. The ID
                    // of another period or definition is refused before any input.
                    if period != Some(self.period)
                        || source.schema_key() != self.profile.schema_key()
                        || source.schema_hash() != self.profile.schema_hash()
                    {
                        return Err(HistoricalValidationError::Approval(
                            SessionApprovalError::Rejected(
                                SessionRejection::ApprovedSessionImmutable,
                            ),
                        ));
                    }
                    replay_boundary = true;
                }
                if replay_boundary {
                    continue;
                }
                for (index, plan) in self.schema.history_existence().iter().enumerate() {
                    let target = self.schema.traces()
                        [self.schema.cross_record_plan().joins[plan.join_index()].target_trace]
                        .id();
                    let present = source
                        .traces()
                        .iter()
                        .find(|t| &t.trace_id == target)
                        .is_some_and(|t| matches!(t.presence, TracePresence::Present { .. }));
                    let batch = inventory
                        .batches()
                        .iter()
                        .find(|b| b.plan_digest() == plan.definition_hash());
                    let compatible = source.schema_key() == self.profile.schema_key()
                        && source.schema_hash() == self.profile.schema_hash();
                    if let Some(period) = period {
                        let qualified =
                            batch.filter(|_| compatible && inventory.inventory_supported());
                        if let Some(batch) = qualified
                            && (batch.payload.period != period
                                || &batch.payload.target_trace != target)
                        {
                            return Err(PersistenceError::CorruptStorage.into());
                        }
                        self.views[index].apply(
                            period,
                            present,
                            present && qualified.is_some(),
                            qualified.map(|b| b.payload.facts.as_slice()).unwrap_or(&[]),
                            qualified
                                .map(|b| b.payload.origins.as_slice())
                                .unwrap_or(&[]),
                        )?;
                    } else {
                        self.views[index].unperioded_gap = true;
                        if present {
                            self.views[index].live.clear();
                        }
                    }
                }
            }
        }
        self.checkpoint()?;
        if after != self.generation {
            return Err(PersistenceError::CorruptStorage.into());
        }
        // Quarterly snapshot contracts require chronological new approvals.
        // Refuse a new backdated run before input evaluation, rather than use
        // future facts or replace the active inventory with an earlier period.
        // An exact immutable replay instead reconstructs its original boundary.
        if later_period && !replay_boundary {
            return Err(HistoricalValidationError::InvalidRequest);
        }
        Ok(())
    }
    pub(crate) fn attach(
        &self,
        snapshot: &HistoricalSnapshot,
    ) -> Result<HistoricalSnapshot, SessionApprovalError> {
        self.checkpoint()?;
        if !self.finished || snapshot.namespace() != &self.namespace {
            return Err(SessionApprovalError::InvalidValidationEvidence);
        }
        let mut batches = Vec::new();
        for (index, plan) in self.schema.history_existence().iter().enumerate() {
            let source = snapshot.source();
            let mut origins = self.views[index]
                .origins
                .values()
                .cloned()
                .collect::<Vec<_>>();
            origins.sort_by(|a, b| a.entity.as_bytes().cmp(b.entity.as_bytes()));
            batches.push(HistoryFactBatch::create(
                HistoryBatchPayload {
                    format: HISTORY_FACT_FORMAT,
                    schema_key: self.profile.schema_key().clone(),
                    schema_hash: self.profile.schema_hash().clone(),
                    namespace: self.namespace.clone(),
                    target_trace: self.schema.traces()
                        [self.schema.cross_record_plan().joins[plan.join_index()].target_trace]
                        .id()
                        .clone(),
                    plan_digest: plan.definition_hash().clone(),
                    source_fingerprint: source.fingerprint().clone(),
                    revision: snapshot.revision(),
                    base_generation: snapshot
                        .revision()
                        .value()
                        .checked_sub(1)
                        .filter(|v| *v != 0)
                        .map(SnapshotRevision::new),
                    period: self.period,
                    source_period: source
                        .period()
                        .ok_or(SessionApprovalError::InvalidBinding)?
                        .into(),
                    facts: self.current[index].clone(),
                    origins,
                },
                source,
                self.protector,
            )?);
        }
        snapshot
            .clone()
            .with_history_facts(batches, self.protector)
            .map_err(Into::into)
    }
}
impl HistoricalSetContext for HistoryCollector<'_> {
    fn operand(&self, source: &TraceId, line: u64, field: usize) -> Option<OperandValidity> {
        self.schema.trace(source)?.fields().get(field)?;
        Some(
            self.source_validity
                .get(&(source.clone(), line))
                .and_then(|states| states.get(field))
                .copied()
                .unwrap_or(OperandValidity::Unavailable),
        )
    }
    fn exists(&self, join: usize, trace: &TraceId, line: u64) -> Option<HistoricalAnswer> {
        self.results
            .get(&(join, trace.clone(), line))
            .copied()
            .or_else(|| {
                self.schema
                    .history_existence()
                    .iter()
                    .find(|p| p.joins().any(|index| index == join))
                    .filter(|_| {
                        self.schema.traces()
                            [self.schema.cross_record_plan().joins[join].source_trace]
                            .id()
                            == trace
                    })
                    .map(|_| {
                        HistoricalAnswer::Decided(TruthValue::Unknown(
                            UnknownReason::InvalidFieldValue,
                        ))
                    })
            })
    }
}
fn correlation(
    trace: &CompiledRecordSchema,
    record: &RawRecord<'_>,
    fields: &[usize],
    validity: &[OperandValidity],
) -> Result<Option<JoinKey>, Technical> {
    if !fields
        .iter()
        .all(|i| validity.get(*i) == Some(&OperandValidity::Valid))
    {
        return Ok(None);
    }
    Ok(Some(crate::build_join_key(
        &crate::RecordView::new(record.bytes),
        fields,
        trace,
    )?))
}
impl FlowRecordObserver for HistoryCollector<'_> {
    fn historical_context(&self) -> Option<&dyn HistoricalSetContext> {
        Some(self)
    }
    fn on_record(
        &mut self,
        trace: &CompiledRecordSchema,
        record: &RawRecord<'_>,
        _key: &JoinKey,
        operands: &[OperandValidity],
    ) -> Result<(), Technical> {
        // The view is immutable during PASS1. Pin/check around preparation and
        // completion, then CAS at approval; no repository query per input row.
        self.source_validity
            .insert((trace.id().clone(), record.line_number), operands.into());
        let projection = ProjectedHistoricalRecord::project_available(
            self.profile,
            &self.namespace,
            trace.id(),
            *record,
            self.protector,
        )?;
        let physical = &projection.tokens[0];
        self.record_ordinal = self.token_count;
        for (index, plan) in self.schema.history_existence().iter().enumerate() {
            for join_index in plan.joins() {
                let join = &self.schema.cross_record_plan().joins[join_index];
                if self.schema.traces()[join.source_trace].id() != trace.id() {
                    continue;
                }
                let key = correlation(trace, record, &join.source_fields, operands)?;
                let entity = key
                    .as_ref()
                    .map(|key| self.entity(index, key))
                    .transpose()?;
                if let (Some(key), Some(entity)) = (key, &entity) {
                    self.keys.entry((index, entity.clone())).or_insert(key);
                }
                self.sources
                    .push((join_index, trace.id().clone(), record.line_number, entity));
            }
            let join = &self.schema.cross_record_plan().joins[plan.join_index()];
            if self.schema.traces()[join.target_trace].id() == trace.id() {
                let key = correlation(trace, record, &join.target_fields, operands)?;
                let entity = key
                    .as_ref()
                    .map(|key| self.entity(index, key))
                    .transpose()?;
                let pk_valid = trace
                    .record_key()
                    .field_indexes
                    .iter()
                    .all(|i| operands.get(*i) == Some(&OperandValidity::Valid));
                let assessment = if entity.is_none() || !pk_valid {
                    HistoryAssessment::Indeterminate {
                        reason: HistoryIndeterminate::UnqualifiedCorrelation,
                    }
                } else {
                    match operands.get(plan.operand_index()) {
                        Some(OperandValidity::Valid) => {
                            let field = &trace.fields()[plan.operand_index()];
                            let raw = field
                                .range()
                                .slice(record.bytes)
                                .ok_or(PersistenceError::CorruptStorage)?;
                            let logical =
                                crate::logical_value(&field.alignment(), FieldSlice { raw })?;
                            if logical.as_bytes() == plan.equality_bytes() {
                                HistoryAssessment::Positive
                            } else {
                                HistoryAssessment::NonWitness
                            }
                        }
                        Some(OperandValidity::Missing) => HistoryAssessment::Indeterminate {
                            reason: HistoryIndeterminate::MissingOperand,
                        },
                        Some(OperandValidity::Invalid) => HistoryAssessment::Indeterminate {
                            reason: HistoryIndeterminate::InvalidOperand,
                        },
                        _ => HistoryAssessment::Indeterminate {
                            reason: HistoryIndeterminate::UnavailableOperand,
                        },
                    }
                };
                self.current[index].push(HistoryFactRow {
                    entity,
                    witness_ordinal: self.record_ordinal,
                    witness_key: physical.identity().key_fingerprint().clone(),
                    witness_record: physical.record_fingerprint().clone(),
                    assessment,
                });
            }
        }
        self.token_count = self
            .token_count
            .checked_add(u64::try_from(projection.tokens.len())?)
            .ok_or(PersistenceError::RevisionOverflow)?;
        self.projections.push(projection);
        Ok(())
    }
    /// A row refused for its duplicated key qualifies no fact, whatever its
    /// fields say.
    fn duplicate_record(&mut self) {
        for facts in &mut self.current {
            if let Some(row) = facts
                .last_mut()
                .filter(|row| row.witness_ordinal == self.record_ordinal)
            {
                row.assessment = HistoryAssessment::Indeterminate {
                    reason: HistoryIndeterminate::UnqualifiedCorrelation,
                };
            }
        }
    }
    fn finish_pass_one(&mut self, coverage: &[TraceCoverageEvidence]) -> Result<(), Technical> {
        self.checkpoint()?;
        for (index, plan) in self.schema.history_existence().iter().enumerate() {
            let target = self.schema.traces()
                [self.schema.cross_record_plan().joins[plan.join_index()].target_trace]
                .id();
            let status = coverage
                .iter()
                .find(|c| &c.trace_id == target)
                .ok_or(PersistenceError::CorruptStorage)?;
            let present = status.coverage != TraceContextCoverage::Unavailable;
            self.views[index].apply(
                self.period,
                present,
                status.coverage == TraceContextCoverage::Complete
                    && u64::try_from(self.current[index].len()).ok()
                        == Some(status.records_processed),
                &self.current[index],
                &[],
            )?;
        }
        let recorded: Vec<HashSet<_>> = self
            .current
            .iter()
            .map(|facts| facts.iter().filter_map(|row| row.entity.as_ref()).collect())
            .collect();
        for (join, trace, line, entity) in &self.sources {
            let index = self
                .schema
                .history_existence()
                .iter()
                .position(|p| p.joins().any(|index| index == *join))
                .ok_or(PersistenceError::CorruptStorage)?;
            let answer = match entity {
                None => {
                    HistoricalAnswer::Decided(TruthValue::Unknown(UnknownReason::InvalidFieldValue))
                }
                Some(entity) => {
                    let elsewhere = self.schema.cross_record_plan().joins[*join].scope
                        == crate::JoinScope::HistoryUnlessCurrent
                        && recorded[index].contains(entity);
                    if elsewhere {
                        HistoricalAnswer::AskedOnTarget
                    } else {
                        HistoricalAnswer::Decided(self.views[index].exists(entity, self.period))
                    }
                }
            };
            self.results.insert((*join, trace.clone(), *line), answer);
        }
        self.checkpoint()?;
        self.finished = true;
        Ok(())
    }
}
impl HistoryCollector<'_> {
    /// Source entities asked about with neither a live initial nor any origin, archived
    /// or attested with this run, in order of their first source record;
    /// empty before PASS1 completes. Exactly the entities `exists` answers
    /// Unknown for without looking at periods: an origin alone may change it.
    pub(crate) fn missing_origins(&self) -> Result<Vec<MissingHistoricalOrigin>, PersistenceError> {
        let mut missing: Vec<MissingHistoricalOrigin> = Vec::new();
        let mut seen: HashMap<(usize, &Fingerprint), usize> = HashMap::new();
        if !self.finished {
            return Ok(missing);
        }
        for (join, trace, line, entity) in &self.sources {
            let Some(entity) = entity else { continue };
            let index = self
                .schema
                .history_existence()
                .iter()
                .position(|p| p.joins().any(|index| index == *join))
                .ok_or(PersistenceError::CorruptStorage)?;
            let view = &self.views[index];
            if view.origins.contains_key(entity)
                || matches!(
                    self.results.get(&(*join, trace.clone(), *line)),
                    Some(
                        HistoricalAnswer::Decided(TruthValue::True)
                            | HistoricalAnswer::AskedOnTarget
                    )
                )
            {
                continue;
            }
            if let Some(&position) = seen.get(&(index, entity)) {
                // The lines are those of the trace the entity was first met in.
                if &missing[position].trace_id == trace {
                    missing[position].lines.push(*line);
                }
                continue;
            }
            let plan = &self.schema.cross_record_plan().joins[*join];
            let source = &self.schema.traces()[plan.source_trace];
            seen.insert((index, entity), missing.len());
            missing.push(MissingHistoricalOrigin {
                join_id: plan.id.clone(),
                trace_id: trace.clone(),
                lines: vec![*line],
                fields: plan
                    .source_fields
                    .iter()
                    .map(|&i| source.fields().get(i).map(|f| f.id().clone()))
                    .collect::<Option<_>>()
                    .ok_or(PersistenceError::CorruptStorage)?,
                correlation: self
                    .keys
                    .get(&(index, entity.clone()))
                    .cloned()
                    .ok_or(PersistenceError::CorruptStorage)?,
                entity: entity.clone(),
                encoding: self.schema.encoding().clone(),
            });
        }
        Ok(missing)
    }
}
