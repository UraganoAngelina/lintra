//! Read-only, schema-scoped historical comparison. Publication, clinical state
//! transitions and normative cross-run errors are deliberately outside this API.
use crate::schema::compiled::{IntegerLiteral, ParameterDefinition};
use crate::{
    CancellationToken, CompiledPersistenceProfile, HistoricalChange, HistoricalDiff,
    HistoricalSnapshot, IdentityProtector, NamespaceValue, PersistenceError, PersistenceNamespace,
    PersistenceSchemaScope, PersistenceTypeError, PersistentContextRepository, ProtectionError,
    ReportError, SchemaKey, Sha256Digest, SnapshotRevision, SourceSubmission, StoredIdentity,
    TraceId, VersionCompatibility,
};
use serde::Serialize;
use std::{cmp::Ordering, collections::BTreeMap, error::Error, fmt};

/// Technical failures, never a clinical rejection or an inferred SIOC rule.
/// Display omits caller identifiers, protected tokens and record contents.
#[derive(Debug)]
#[non_exhaustive]
pub enum HistoricalAuditError {
    AuditNotDeclared,
    InvalidBinding,
    IncompatibleSchema,
    IncompatibleProjection,
    InconsistentHistory,
    NoComparableBaseline,
    Cancelled,
    CountOverflow,
    Persistence(PersistenceError),
    Protection(ProtectionError),
    Diff(PersistenceTypeError),
    Report(ReportError),
}
impl fmt::Display for HistoricalAuditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::AuditNotDeclared => "lo schema non prevede il confronto fra invii",
            Self::InvalidBinding => "organizzazione, tracciato o identità non validi per la verifica storica",
            Self::IncompatibleSchema => "la versione o l’hash dello schema storico non è ammessa dallo schema in uso",
            Self::IncompatibleProjection => "le impronte storiche usano definizioni o protezioni non compatibili",
            Self::InconsistentHistory => "provenienza, metadati o contenuto dell’archivio storico non coincidono",
            Self::NoComparableBaseline => "l’identità è presente nello storico, ma manca un file precedente con cui confrontarla",
            Self::Cancelled => "verifica storica annullata",
            Self::CountOverflow => "i conteggi della verifica storica superano il limite",
            Self::Persistence(_) => "lettura dell’archivio per la verifica storica non riuscita",
            Self::Protection(_) => "controllo delle identità o della protezione dello storico non riuscito",
            Self::Diff(_) => "le differenze rilevate dalla verifica storica non sono coerenti",
            Self::Report(_) => "scrittura della verifica storica non riuscita; manca un confronto completo",
        })
    }
}
impl Error for HistoricalAuditError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Persistence(e) => Some(e),
            Self::Protection(e) => Some(e),
            Self::Diff(e) => Some(e),
            Self::Report(e) => Some(e),
            _ => None,
        }
    }
}
impl From<PersistenceError> for HistoricalAuditError {
    fn from(e: PersistenceError) -> Self {
        Self::Persistence(e)
    }
}
impl From<ProtectionError> for HistoricalAuditError {
    fn from(e: ProtectionError) -> Self {
        Self::Protection(e)
    }
}

/// These observations concern only the explicitly supplied local repository.
/// An empty local history is never proof of absence across an organization.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoricalAuditCoverage {
    LocalRepositoryOnly,
}

#[derive(Debug, Clone, Serialize)]
pub struct TraceAuditBaseline {
    pub trace_id: TraceId,
    pub candidate_presence: crate::TracePresence,
    /// Latest PRESENT submission for this trace. Absent files do not replace it.
    pub revision: Option<SnapshotRevision>,
    pub source: Option<SourceSubmission>,
}
/// Version1 is an audit report contract, independent of database/schema versions.
/// Sources retain their hashes, reference versions and session provenance; no raw
/// identity or clinical projection is added to these metadata.
#[derive(Debug, Clone, Serialize)]
pub struct HistoricalAuditMetadata {
    pub format_version: u32,
    pub coverage: HistoricalAuditCoverage,
    pub namespace_generation: Option<SnapshotRevision>,
    pub schema_key: SchemaKey,
    pub schema_hash: Sha256Digest,
    pub schema_scope: PersistenceSchemaScope,
    pub candidate: SourceSubmission,
    pub traces: Vec<TraceAuditBaseline>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct HistoricalAuditCounts {
    pub inserted: u64,
    pub updated: u64,
    pub disappeared: u64,
    pub reactivated: u64,
    pub unchanged: u64,
}
impl HistoricalAuditCounts {
    fn add(&mut self, change: HistoricalChange) -> Result<(), HistoricalAuditError> {
        let count = match change {
            HistoricalChange::Inserted => &mut self.inserted,
            HistoricalChange::Updated => &mut self.updated,
            HistoricalChange::Removed => &mut self.disappeared,
            HistoricalChange::Reactivated => &mut self.reactivated,
            HistoricalChange::Unchanged => &mut self.unchanged,
        };
        *count = count
            .checked_add(1)
            .ok_or(HistoricalAuditError::CountOverflow)?;
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct HistoricalAuditSummary {
    pub metadata: HistoricalAuditMetadata,
    pub counts: HistoricalAuditCounts,
}

/// Explicit application dependencies; the validation engine never queries SQL.
pub struct HistoricalAuditService<'a> {
    profile: &'a CompiledPersistenceProfile,
    protector: &'a IdentityProtector,
    repository: &'a dyn PersistentContextRepository,
    key_kind: &'static str,
}
impl<'a> HistoricalAuditService<'a> {
    pub fn new(
        profile: &'a CompiledPersistenceProfile,
        protector: &'a IdentityProtector,
        repository: &'a dyn PersistentContextRepository,
    ) -> Self {
        Self {
            profile,
            protector,
            repository,
            key_kind: "record_key",
        }
    }

    /// Explicitly compare the progressive identities declared by invariants.
    /// This does not reinterpret cross_run_audit's record_key declarations.
    /// The returned diff identities name their progressive key kind, while
    /// ordinary `new` continues comparing complete normative record keys.
    pub fn for_identity_invariants(
        profile: &'a CompiledPersistenceProfile,
        protector: &'a IdentityProtector,
        repository: &'a dyn PersistentContextRepository,
    ) -> Self {
        Self {
            profile,
            protector,
            repository,
            key_kind: super::historical_identity::PROGRESSIVE_RECORD,
        }
    }

    /// The comparison a snapshot run of `profile` performs: progressive
    /// identities when the profile declares no `cross_run_audit` (CAD), the
    /// normative record keys otherwise. Shared by the run and by a read of a
    /// committed revision, so the two can never compare differently.
    pub fn for_profile(
        profile: &'a CompiledPersistenceProfile,
        protector: &'a IdentityProtector,
        repository: &'a dyn PersistentContextRepository,
    ) -> Self {
        if profile
            .policy()
            .is_some_and(|p| p.cross_run_audit.is_empty())
        {
            Self::for_identity_invariants(profile, protector, repository)
        } else {
            Self::new(profile, protector, repository)
        }
    }

    /// Resolve bounded metadata pages first, then materialize only snapshots
    /// supplying a selected PRESENT baseline. Never load all historical keys.
    /// The owned load_snapshot port still has cost proportional to each selected
    /// snapshot; an eventual cursor port is needed to eliminate that cost.
    pub fn prepare<'b>(
        &'b self,
        candidate: &'b HistoricalSnapshot,
        cancellation: &CancellationToken,
    ) -> Result<PreparedHistoricalAudit<'b>, HistoricalAuditError> {
        self.prepare_at(candidate, None, cancellation)
    }

    /// The audit of an already committed revision against the history before
    /// it (U-CAD-07): baselines are the latest PRESENT revisions lower than
    /// `committed.revision()`, as they were when that revision was approved
    /// (CAS published it exactly on the revision before). The committed
    /// source must be the one the archive holds at that revision; every
    /// identity is verified as for a candidate. The generation guard still
    /// covers the whole read, so a concurrent commit is a conflict.
    pub fn prepare_committed<'b>(
        &'b self,
        committed: &'b HistoricalSnapshot,
        cancellation: &CancellationToken,
    ) -> Result<PreparedHistoricalAudit<'b>, HistoricalAuditError> {
        self.prepare_at(committed, Some(committed.revision()), cancellation)
    }

    fn prepare_at<'b>(
        &'b self,
        candidate: &'b HistoricalSnapshot,
        committed: Option<SnapshotRevision>,
        cancellation: &CancellationToken,
    ) -> Result<PreparedHistoricalAudit<'b>, HistoricalAuditError> {
        checkpoint(cancellation)?;
        let policy = self
            .profile
            .policy()
            .filter(|p| {
                if self.key_kind == "record_key" {
                    !p.cross_run_audit.is_empty()
                } else {
                    !p.history_identity_invariants.is_empty()
                }
            })
            .ok_or(HistoricalAuditError::AuditNotDeclared)?;
        check_namespace(self.profile, candidate.namespace())?;
        if candidate.source().schema_key() != self.profile.schema_key()
            || candidate.source().schema_hash() != self.profile.schema_hash()
        {
            return Err(HistoricalAuditError::IncompatibleSchema);
        }
        let mut traces = Vec::new();
        let selected: Vec<_> = if self.key_kind == "record_key" {
            policy
                .cross_run_audit
                .iter()
                .map(|key| key.trace_index)
                .collect()
        } else {
            policy
                .history_identity_invariants
                .iter()
                .map(|plan| plan.trace_index)
                .collect()
        };
        for index in selected {
            let trace = self
                .profile
                .trace_ids()
                .get(index)
                .ok_or(HistoricalAuditError::InvalidBinding)?;
            let presence = candidate
                .source()
                .traces()
                .iter()
                .find(|t| &t.trace_id == trace)
                .ok_or(HistoricalAuditError::InvalidBinding)?
                .presence;
            traces.push(TraceAuditBaseline {
                trace_id: trace.clone(),
                candidate_presence: presence,
                revision: None,
                source: None,
            });
        }
        traces.sort_by(|a, b| a.trace_id.0.cmp(&b.trace_id.0));
        let scope = match &policy.version_compatibility {
            VersionCompatibility::SameSchemaVersion => PersistenceSchemaScope::SchemaVersion {
                version: self.profile.schema_key().version.clone(),
            },
            VersionCompatibility::DeclaredGroup { id, .. } => {
                PersistenceSchemaScope::CompatibilityGroup { id: id.to_string() }
            }
        };
        let generation = self.repository.current_generation(candidate.namespace())?;
        let mut result = PreparedHistoricalAudit {
            profile: self.profile,
            protector: self.protector,
            repository: self.repository,
            key_kind: self.key_kind,
            candidate,
            committed,
            baselines: BTreeMap::new(),
            metadata: HistoricalAuditMetadata {
                format_version: 1,
                coverage: HistoricalAuditCoverage::LocalRepositoryOnly,
                namespace_generation: generation,
                schema_key: self.profile.schema_key().clone(),
                schema_hash: self.profile.schema_hash().clone(),
                schema_scope: scope,
                candidate: candidate.source().clone(),
                traces,
            },
        };
        result.check_snapshot(candidate, cancellation)?;
        // Each cursor page is bounded by the port. Revision continuity and a
        // generation guard prevent an incomplete metadata view looking empty.
        let mut after: Option<SnapshotRevision> = None;
        let mut found = false;
        loop {
            checkpoint(cancellation)?;
            result.check_generation()?;
            let page = result
                .repository
                .load_submission_page(candidate.namespace(), after)?;
            if page.len() > 128 {
                return Err(HistoricalAuditError::InconsistentHistory);
            }
            if page.is_empty() {
                break;
            }
            for (revision, source) in page {
                checkpoint(cancellation)?;
                let expected = after
                    .map(|r| r.next())
                    .transpose()
                    .map_err(HistoricalAuditError::Diff)?
                    .unwrap_or(SnapshotRevision::new(1));
                if revision != expected
                    || Some(revision) > generation
                    || source.namespace() != candidate.namespace()
                {
                    result.check_generation()?;
                    return Err(HistoricalAuditError::InconsistentHistory);
                }
                result.protector.verify_submission(&source)?;
                if Some(revision) == committed {
                    if source != *candidate.source() {
                        return Err(HistoricalAuditError::InconsistentHistory);
                    }
                    found = true;
                }
                // A committed revision is compared only with what preceded it.
                let earlier = committed.is_none_or(|committed| revision < committed);
                if earlier && source.schema_key().flow_id == self.profile.schema_key().flow_id {
                    for trace in &mut result.metadata.traces {
                        if source.traces().iter().any(|t| {
                            t.trace_id == trace.trace_id
                                && matches!(t.presence, crate::TracePresence::Present { .. })
                        }) {
                            trace.revision = Some(revision);
                            trace.source = Some(source.clone());
                        }
                    }
                }
                after = Some(revision);
            }
        }
        result.check_generation()?;
        if after != generation || (committed.is_some() && !found) {
            return Err(HistoricalAuditError::InconsistentHistory);
        }
        if let Some(revision) = committed {
            // An authentic source says nothing of the rows supplied with it.
            let archived = result
                .repository
                .load_snapshot(candidate.namespace(), revision)?
                .ok_or(HistoricalAuditError::InconsistentHistory)?;
            let rows: std::collections::HashMap<_, _> = archived
                .identities()
                .iter()
                .map(|row| (row.identity(), row))
                .collect();
            if archived.revision() != revision
                || archived.source() != candidate.source()
                || rows.len() != candidate.identities().len()
                || candidate
                    .identities()
                    .iter()
                    .any(|row| rows.get(row.identity()) != Some(&row))
            {
                return Err(HistoricalAuditError::InconsistentHistory);
            }
        }
        for trace in &result.metadata.traces {
            // Missing current files are explicitly not compared. Their old
            // identities are not reported as disappeared or overwritten.
            if matches!(trace.candidate_presence, crate::TracePresence::Absent) {
                continue;
            }
            if let (Some(revision), Some(source)) = (trace.revision, trace.source.as_ref()) {
                result.check_source(source)?;
                if let std::collections::btree_map::Entry::Vacant(entry) =
                    result.baselines.entry(revision.value())
                {
                    let snapshot = result
                        .repository
                        .load_snapshot(candidate.namespace(), revision)?
                        .ok_or(HistoricalAuditError::InconsistentHistory)?;
                    if snapshot.revision() != revision || snapshot.source() != source {
                        return Err(HistoricalAuditError::InconsistentHistory);
                    }
                    entry.insert(snapshot);
                }
            }
        }
        for snapshot in result.baselines.values() {
            result.check_snapshot(snapshot, cancellation)?;
        }
        result.check_generation()?;
        Ok(result)
    }
}

/// Private immutable comparison state. Only selected baselines are owned; diff
/// items are emitted individually and never accumulated in a global vector.
pub struct PreparedHistoricalAudit<'a> {
    profile: &'a CompiledPersistenceProfile,
    protector: &'a IdentityProtector,
    repository: &'a dyn PersistentContextRepository,
    key_kind: &'static str,
    candidate: &'a HistoricalSnapshot,
    /// Set for a committed revision: earlier occurrences are those below it.
    committed: Option<SnapshotRevision>,
    metadata: HistoricalAuditMetadata,
    baselines: BTreeMap<u64, HistoricalSnapshot>,
}
impl PreparedHistoricalAudit<'_> {
    pub fn metadata(&self) -> &HistoricalAuditMetadata {
        &self.metadata
    }
    pub(super) fn check_generation(&self) -> Result<(), HistoricalAuditError> {
        let actual = self
            .repository
            .current_generation(self.candidate.namespace())?;
        if actual != self.metadata.namespace_generation {
            return Err(PersistenceError::GenerationConflict {
                expected: self.metadata.namespace_generation,
                actual,
            }
            .into());
        }
        Ok(())
    }
    fn check_source(&self, source: &SourceSubmission) -> Result<(), HistoricalAuditError> {
        self.protector.verify_submission(source)?;
        if source.namespace() != self.candidate.namespace() {
            return Err(HistoricalAuditError::InvalidBinding);
        }
        if source.schema_key().flow_id != self.profile.schema_key().flow_id
            || !self
                .profile
                .compatible_schemas()
                .iter()
                .any(|(version, hash)| {
                    version == &source.schema_key().version && hash == source.schema_hash()
                })
        {
            return Err(HistoricalAuditError::IncompatibleSchema);
        }
        Ok(())
    }
    fn check_snapshot(
        &self,
        snapshot: &HistoricalSnapshot,
        cancellation: &CancellationToken,
    ) -> Result<(), HistoricalAuditError> {
        self.check_source(snapshot.source())?;
        let has_invariants = self
            .profile
            .policy()
            .is_some_and(|policy| !policy.history_identity_invariants.is_empty());
        let mut roles = vec![
            [0u64; 3];
            if has_invariants {
                self.profile.trace_ids().len()
            } else {
                0
            }
        ];
        let definition = format!(
            "lintra.hmac-sha256.record.v1:{}",
            self.profile.schema_hash()
        );
        for row in snapshot.identities() {
            checkpoint(cancellation)?;
            self.protector.verify_stored_identity(row)?;
            let id = row.identity();
            let selected = self
                .metadata
                .traces
                .iter()
                .any(|t| &t.trace_id == id.trace_id());
            let invariant_trace = if has_invariants {
                self.profile
                    .trace_ids()
                    .iter()
                    .position(|trace| trace == id.trace_id())
                    .filter(|index| {
                        self.profile
                            .identity_projections()
                            .get(index)
                            .is_some_and(|plan| plan.invariant.is_some())
                    })
            } else {
                None
            };
            let secondary = invariant_trace.is_some()
                && matches!(
                    id.key_kind(),
                    super::historical_identity::PROGRESSIVE_RECORD
                        | super::historical_identity::EVENT_BINDING
                );
            if id.namespace() != self.candidate.namespace()
                || id.flow_id() != &self.profile.schema_key().flow_id
                || id.schema_scope() != &self.metadata.schema_scope
                || !snapshot
                    .source()
                    .traces()
                    .iter()
                    .any(|t| &t.trace_id == id.trace_id())
                || (selected && id.key_kind() != "record_key" && !secondary)
            {
                return Err(HistoricalAuditError::InvalidBinding);
            }
            if secondary && row.record_fingerprint().protection_scheme() != definition {
                return Err(HistoricalAuditError::IncompatibleProjection);
            }
            if let Some(index) = invariant_trace {
                let role = match id.key_kind() {
                    "record_key" => Some(0),
                    super::historical_identity::PROGRESSIVE_RECORD => Some(1),
                    super::historical_identity::EVENT_BINDING => Some(2),
                    _ => None,
                };
                if let Some(role) = role {
                    roles[index][role] = roles[index][role]
                        .checked_add(1)
                        .ok_or(HistoricalAuditError::CountOverflow)?;
                }
            }
        }
        // Physical input counts remain independent of the number of protected
        // index entries. A retained absent trace has no new input count, but
        // its three kinds must still be complete and balanced.
        for (index, counts) in roles.iter().enumerate() {
            if !self
                .profile
                .identity_projections()
                .get(&index)
                .is_some_and(|plan| plan.invariant.is_some())
            {
                continue;
            }
            let trace = snapshot
                .source()
                .traces()
                .iter()
                .find(|trace| trace.trace_id == self.profile.trace_ids()[index])
                .ok_or(HistoricalAuditError::InvalidBinding)?;
            if counts[0] != counts[1]
                || counts[0] != counts[2]
                || matches!(trace.presence, crate::TracePresence::Present { record_count } if record_count != counts[0])
            {
                return Err(HistoricalAuditError::InconsistentHistory);
            }
        }
        Ok(())
    }

    /// Order is trace ID then protected-key bytes. Working memory consists of
    /// references to two selected trace slices, not diff rows or all history.
    /// A sink may have partial output on Err; only Ok returns a complete summary.
    /// The caller owns atomic publication/cleanup of any resulting report.
    pub fn write_diffs(
        &self,
        cancellation: &CancellationToken,
        mut emit: impl FnMut(&HistoricalDiff) -> Result<(), ReportError>,
    ) -> Result<HistoricalAuditSummary, HistoricalAuditError> {
        checkpoint(cancellation)?;
        self.check_generation()?;
        let mut counts = HistoricalAuditCounts::default();
        for trace in &self.metadata.traces {
            if matches!(trace.candidate_presence, crate::TracePresence::Absent) {
                continue;
            }
            let mut current: Vec<_> = self
                .candidate
                .identities()
                .iter()
                .filter(|r| {
                    r.identity().trace_id() == &trace.trace_id
                        && r.identity().key_kind() == self.key_kind
                })
                .collect();
            let mut previous: Vec<_> = trace
                .revision
                .and_then(|r| self.baselines.get(&r.value()))
                .into_iter()
                .flat_map(|s| s.identities())
                .filter(|r| {
                    r.identity().trace_id() == &trace.trace_id
                        && r.identity().key_kind() == self.key_kind
                })
                .collect();
            current.sort_unstable_by(|a, b| compare_identity(a, b));
            previous.sort_unstable_by(|a, b| compare_identity(a, b));
            let (mut i, mut j) = (0, 0);
            while i < previous.len() || j < current.len() {
                checkpoint(cancellation)?;
                self.check_generation()?;
                let ordering = match (previous.get(i), current.get(j)) {
                    (Some(a), Some(b)) => compare_identity(a, b),
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => break,
                };
                let (identity, change, old, new) = match ordering {
                    Ordering::Less => {
                        let row = previous[i];
                        i += 1;
                        (
                            row.identity().clone(),
                            HistoricalChange::Removed,
                            Some(row.record_fingerprint().clone()),
                            None,
                        )
                    }
                    Ordering::Equal => {
                        let old = previous[i];
                        let new = current[j];
                        i += 1;
                        j += 1;
                        comparable(old, new)?;
                        let change = if old.record_fingerprint() == new.record_fingerprint() {
                            HistoricalChange::Unchanged
                        } else {
                            HistoricalChange::Updated
                        };
                        (
                            new.identity().clone(),
                            change,
                            Some(old.record_fingerprint().clone()),
                            Some(new.record_fingerprint().clone()),
                        )
                    }
                    Ordering::Greater => {
                        let row = current[j];
                        j += 1;
                        // A committed revision sees the history as at its
                        // approval: its own and later occurrences do not count.
                        let occurrence = match self.committed {
                            None => self.repository.lookup_identity_occurrence(
                                self.candidate.namespace(),
                                row.identity(),
                            )?,
                            Some(before) => self.repository.lookup_identity_occurrence_before(
                                self.candidate.namespace(),
                                row.identity(),
                                before,
                            )?,
                        };
                        self.check_generation()?;
                        if let Some(occurrence) = occurrence {
                            self.check_source(occurrence.source())?;
                            self.protector.verify_stored_identity(occurrence.record())?;
                            let source_presence = occurrence
                                .source()
                                .traces()
                                .iter()
                                .find(|t| t.trace_id == trace.trace_id)
                                .ok_or(HistoricalAuditError::InconsistentHistory)?
                                .presence;
                            if occurrence.record().identity() != row.identity()
                                || Some(occurrence.revision()) > self.metadata.namespace_generation
                            {
                                return Err(HistoricalAuditError::InconsistentHistory);
                            }
                            let Some(base) = trace.revision else {
                                // Known retained history is not a fresh insert.
                                // Without a present baseline, reactivation is
                                // unavailable rather than inferred from a gap.
                                return Err(
                                    if matches!(source_presence, crate::TracePresence::Absent) {
                                        HistoricalAuditError::NoComparableBaseline
                                    } else {
                                        HistoricalAuditError::InconsistentHistory
                                    },
                                );
                            };
                            if occurrence.revision() == base
                                || (occurrence.revision() > base
                                    && matches!(
                                        source_presence,
                                        crate::TracePresence::Present { .. }
                                    ))
                            {
                                return Err(HistoricalAuditError::InconsistentHistory);
                            }
                            // A later absent-file snapshot may carry a protected
                            // key; it does not replace the present-file baseline
                            // and membership alone declares no clinical state.
                            comparable(occurrence.record(), row)?;
                            (
                                row.identity().clone(),
                                HistoricalChange::Reactivated,
                                Some(occurrence.record().record_fingerprint().clone()),
                                Some(row.record_fingerprint().clone()),
                            )
                        } else {
                            (
                                row.identity().clone(),
                                HistoricalChange::Inserted,
                                None,
                                Some(row.record_fingerprint().clone()),
                            )
                        }
                    }
                };
                let diff = HistoricalDiff::new(identity, trace.revision, change, old, new)
                    .map_err(HistoricalAuditError::Diff)?;
                emit(&diff).map_err(HistoricalAuditError::Report)?;
                counts.add(change)?;
            }
        }
        checkpoint(cancellation)?;
        self.check_generation()?;
        let mut metadata = self.metadata.clone();
        if let Some(committed) = self.committed {
            // The base it was approved on; the whole read was guarded against
            // the current generation above.
            metadata.namespace_generation = committed
                .value()
                .checked_sub(1)
                .filter(|base| *base > 0)
                .map(SnapshotRevision::new);
        }
        Ok(HistoricalAuditSummary { metadata, counts })
    }
}
fn checkpoint(token: &CancellationToken) -> Result<(), HistoricalAuditError> {
    if token.is_cancelled() {
        Err(HistoricalAuditError::Cancelled)
    } else {
        Ok(())
    }
}
fn comparable(a: &StoredIdentity, b: &StoredIdentity) -> Result<(), HistoricalAuditError> {
    if a.record_fingerprint()
        .same_protection_context(b.record_fingerprint())
    {
        Ok(())
    } else {
        Err(HistoricalAuditError::IncompatibleProjection)
    }
}
fn compare_identity(a: &StoredIdentity, b: &StoredIdentity) -> Ordering {
    let a = a.identity().key_fingerprint();
    let b = b.identity().key_fingerprint();
    (a.protection_scheme(), a.key_id(), a.as_bytes()).cmp(&(
        b.protection_scheme(),
        b.key_id(),
        b.as_bytes(),
    ))
}
fn check_namespace(
    profile: &CompiledPersistenceProfile,
    namespace: &PersistenceNamespace,
) -> Result<(), HistoricalAuditError> {
    let policy = profile
        .policy()
        .ok_or(HistoricalAuditError::AuditNotDeclared)?;
    if namespace.parameters().len() != policy.namespace_parameters.len() {
        return Err(HistoricalAuditError::InvalidBinding);
    }
    for (id, value) in namespace.parameters() {
        let valid = policy.namespace_parameters.iter().any(|&index| {
            match (profile.parameters().get(index), value) {
                (
                    Some(ParameterDefinition::String {
                        id: declared,
                        allowed_values,
                    }),
                    NamespaceValue::String(v),
                ) => declared.as_ref() == id && allowed_values.iter().any(|a| a.as_ref() == v),
                (
                    Some(ParameterDefinition::Integer {
                        id: declared,
                        min,
                        max,
                    }),
                    NamespaceValue::Integer(v),
                ) => {
                    declared.as_ref() == id
                        && v.to_string()
                            .parse::<IntegerLiteral>()
                            .ok()
                            .is_some_and(|v| min <= &v && &v <= max)
                }
                _ => false,
            }
        });
        if !valid {
            return Err(HistoricalAuditError::InvalidBinding);
        }
    }
    Ok(())
}
