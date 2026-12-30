//! Historical repository ports, separate from the ephemeral two-pass ContextStore.
//!
//! These contracts store protected identities and audit facts, not original
//! records. They do not approve a submission or apply a clinical history policy.
pub(crate) mod history;
pub use history::HistoryFactBatch;

/// Authenticated fact inventory of one persisted source. Legacy archives report
/// an unsupported inventory explicitly, never a proved empty historical set.
/// Construction stays inside repository adapters; this is not a validity verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalFactSnapshot {
    pub(crate) revision: SnapshotRevision,
    pub(crate) source: SourceSubmission,
    pub(crate) batches: Vec<HistoryFactBatch>,
    pub(crate) inventory_supported: bool,
}
impl HistoricalFactSnapshot {
    pub fn revision(&self) -> SnapshotRevision {
        self.revision
    }
    pub fn source(&self) -> &SourceSubmission {
        &self.source
    }
    pub fn batches(&self) -> &[HistoryFactBatch] {
        &self.batches
    }
    pub fn inventory_supported(&self) -> bool {
        self.inventory_supported
    }
}

use crate::{
    Fingerprint, PersistenceNamespace, PersistentRecordIdentity, SnapshotRevision, SourceSubmission,
};
use std::{collections::HashSet, error::Error, fmt, sync::Arc};

mod file_security;
mod key_file;
mod memory;
mod protection;
pub use key_file::{FileKeyError, FilePersistenceKeyProvider, portable_persistence_key_path};
pub use memory::{InMemoryPersistenceImage, InMemoryPersistenceRepository};
pub use protection::{
    IdentityProtectionScope, IdentityProtector, PersistenceKey, PersistenceKeyProvider,
    ProtectionAudit, ProtectionError,
};

/// A private directory of the current OS account (U-OPS-03, D03), verified
/// when provisioned.
///
/// `provision` applies exactly the archive root boundary of
/// `SQLitePersistenceAdapter::create`: an absolute path without `.`/`..`,
/// no link or reparse point on the way, ancestors that other users cannot
/// rename into (Unix), a qualified local filesystem. A missing last component
/// is created owner-only (0700, or a protected DACL for this user and
/// LocalSystem on Windows); an existing one must already be private and owned
/// by this user, and is refused, never repaired. Its contents are not
/// inspected: callers own what they put inside. The verification holds at
/// provisioning; the open handle (attributes only) does not stop this same
/// account from renaming or removing the directory later, on either OS.
pub struct PrivateDirectory(file_security::RootGuard);
impl PrivateDirectory {
    pub fn provision(path: &std::path::Path) -> Result<Self, PersistenceError> {
        file_security::root(path, true).map(Self)
    }
    pub fn path(&self) -> &std::path::Path {
        &self.0.path
    }
    /// Checks the existing directory meant to hold private directories
    /// (U-OPS-03 R1-01): no link or reparse point; owned by this user or the
    /// OS; no other account may modify it (Unix: not group/other writable;
    /// Windows: owner this user, LocalSystem or Administrators, other allow
    /// entries read/list/traverse only). Whoever may modify the container
    /// could rename or replace a private child. Refused, never repaired.
    pub fn verify_container(path: &std::path::Path) -> Result<(), PersistenceError> {
        file_security::container(path)
    }
}
impl fmt::Debug for PrivateDirectory {
    // The path may name the account: keep it out of diagnostics.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PrivateDirectory")
    }
}

/// Technical storage/structural failures. Messages deliberately omit tenant,
/// submission identifiers, fingerprints and record contents.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PersistenceError {
    NamespaceMismatch,
    ProvenanceMismatch,
    DuplicateIdentity,
    DuplicateSubmission,
    InvalidRevision,
    RevisionOverflow,
    GenerationConflict {
        expected: Option<SnapshotRevision>,
        actual: Option<SnapshotRevision>,
    },
    NothingStaged,
    StorageUnavailable,
    StorageUninitialized,
    StorageAlreadyExists,
    UnsupportedStorageVersion {
        found: i64,
    },
    StorageUpgradeRequired {
        found: i64,
        required: i64,
    },
    StorageUpgradeOutcomeUnknown,
    /// BACKUP-B (U-OPS-06): an irreversible upgrade without a verified backup
    /// of the archive's exact current content.
    BackupRequired,
    /// BACKUP-B: the copy did not reopen with the key or does not hold the
    /// archive's content; it was removed and nothing else changed.
    BackupUnverified,
    /// The backup or restore failed for `cause` and its unverified copy could
    /// not be removed: it is still in the destination folder.
    CopyNotRemoved {
        cause: Box<PersistenceError>,
    },
    UnrecognizedStorage,
    CorruptStorage,
    UnsafeStorageLocation,
    UnsupportedStorageFilesystem,
    UnsupportedStorageConfiguration,
    StorageBusy,
    Protection(ProtectionError),
    CommitOutcomeUnknown {
        revision: SnapshotRevision,
    },
}
impl fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NamespaceMismatch => "l’organizzazione non corrisponde a quella dell’archivio",
            Self::ProvenanceMismatch => {
                "un record dello snapshot non appartiene al flusso, alla versione o ai tracciati dell’invio"
            }
            Self::DuplicateIdentity => "identità duplicata nella revisione in preparazione",
            Self::DuplicateSubmission => "identificativo di invio già registrato",
            Self::InvalidRevision => "la revisione deve seguire l’ultima approvata",
            Self::RevisionOverflow => "numeri di revisione esauriti",
            Self::GenerationConflict { .. } => {
                "l’archivio è stato aggiornato da un’altra operazione"
            }
            Self::NothingStaged => "nessuna revisione in preparazione",
            Self::StorageUnavailable => "archivio non disponibile",
            Self::StorageUninitialized => "l’archivio locale non è stato creato",
            Self::StorageAlreadyExists => "l’archivio locale esiste già",
            Self::UnsupportedStorageVersion { .. } => "versione dell’archivio non supportata",
            Self::StorageUpgradeRequired { .. } => {
                "questi dati richiedono l’aggiornamento esplicito dell’archivio"
            }
            Self::StorageUpgradeOutcomeUnknown => {
                "l’esito dell’aggiornamento va verificato riaprendo l’archivio"
            }
            Self::BackupRequired => "serve prima una copia di sicurezza verificata dell’archivio",
            Self::BackupUnverified => {
                "la copia di sicurezza dell’archivio non è verificabile ed è stata eliminata"
            }
            Self::CopyNotRemoved { .. } => {
                "la copia dell’archivio non è verificata e non si è potuta rimuovere"
            }
            Self::UnrecognizedStorage => "archivio locale non riconosciuto",
            Self::CorruptStorage => "l’archivio locale è danneggiato o non coerente",
            Self::UnsafeStorageLocation => {
                "cartella, permessi o posizione dell’archivio non sicuri"
            }
            Self::UnsupportedStorageFilesystem => {
                "il disco scelto non è supportato per l’archivio locale"
            }
            Self::UnsupportedStorageConfiguration => {
                "il sistema non garantisce la scrittura sicura dell’archivio"
            }
            Self::StorageBusy => "l’archivio locale è in uso",
            Self::Protection(_) => "controllo della protezione dell’archivio non riuscito",
            Self::CommitOutcomeUnknown { .. } => {
                "l’esito della registrazione va verificato: l’annullamento non è confermato"
            }
        })
    }
}
impl Error for PersistenceError {}

/// A protected key and its protected record fingerprint. No raw/projection
/// payload is accepted by this minimal port; protection is qualified by PERSIST-04.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredIdentity {
    identity: PersistentRecordIdentity,
    record_fingerprint: Fingerprint,
    pub(crate) protection_evidence: crate::domain::ProtectionEvidence,
}
impl StoredIdentity {
    pub fn new(identity: PersistentRecordIdentity, record_fingerprint: Fingerprint) -> Self {
        Self {
            identity,
            record_fingerprint,
            protection_evidence: crate::domain::ProtectionEvidence::default(),
        }
    }
    pub fn identity(&self) -> &PersistentRecordIdentity {
        &self.identity
    }
    pub fn record_fingerprint(&self) -> &Fingerprint {
        &self.record_fingerprint
    }
}

/// A single committed occurrence with its exact publication provenance. This
/// carries no raw record and does not declare an identity active or revoked.
/// Authentication remains the adapter/protector's responsibility; construction
/// checks only the generic relationship between identity and submission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalIdentityOccurrence {
    revision: SnapshotRevision,
    source: SourceSubmission,
    record: StoredIdentity,
}
/// Whether `source` can be the submission `identity` was published by.
fn belongs(identity: &PersistentRecordIdentity, source: &SourceSubmission) -> bool {
    let version_matches = match identity.schema_scope() {
        crate::PersistenceSchemaScope::SchemaVersion { version } => {
            version == &source.schema_key().version
        }
        // The compiled profile, not storage, qualifies a declared group.
        crate::PersistenceSchemaScope::CompatibilityGroup { .. } => true,
    };
    identity.namespace() == source.namespace()
        && identity.flow_id() == &source.schema_key().flow_id
        && version_matches
        // A cumulative snapshot may retain rows for an absent input trace.
        && source
            .traces()
            .iter()
            .any(|trace| &trace.trace_id == identity.trace_id())
}
impl HistoricalIdentityOccurrence {
    pub fn new(
        revision: SnapshotRevision,
        source: SourceSubmission,
        record: StoredIdentity,
    ) -> Result<Self, PersistenceError> {
        if revision.value() == 0 || !belongs(record.identity(), &source) {
            return Err(PersistenceError::CorruptStorage);
        }
        Ok(Self {
            revision,
            source,
            record,
        })
    }
    pub fn revision(&self) -> SnapshotRevision {
        self.revision
    }
    pub fn source(&self) -> &SourceSubmission {
        &self.source
    }
    pub fn record(&self) -> &StoredIdentity {
        &self.record
    }
}

/// An immutable supplied snapshot, not an algorithm that computes a cumulative
/// state. The future history service owns reconciliation and approval policy.
/// Record order is retained; index iteration never determines report ordering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalSnapshot {
    revision: SnapshotRevision,
    source: SourceSubmission,
    identities: Arc<[StoredIdentity]>,
    history_facts: Arc<[HistoryFactBatch]>,
}
impl HistoricalSnapshot {
    pub fn new(
        revision: SnapshotRevision,
        source: SourceSubmission,
        identities: Vec<StoredIdentity>,
    ) -> Result<Self, PersistenceError> {
        let mut keys = HashSet::with_capacity(identities.len());
        for record in &identities {
            if record.identity().namespace() != source.namespace() {
                return Err(PersistenceError::NamespaceMismatch);
            }
            if !keys.insert(record.identity()) {
                return Err(PersistenceError::DuplicateIdentity);
            }
        }
        Ok(Self {
            revision,
            source,
            identities: identities.into(),
            history_facts: Arc::from([]),
        })
    }
    /// For the adapters, before anything is published: the lookup of an
    /// occurrence could never return a record its source does not cover.
    fn check_provenance(&self) -> Result<(), PersistenceError> {
        if self
            .identities
            .iter()
            .all(|record| belongs(record.identity(), &self.source))
        {
            Ok(())
        } else {
            Err(PersistenceError::ProvenanceMismatch)
        }
    }
    pub fn revision(&self) -> SnapshotRevision {
        self.revision
    }
    pub fn namespace(&self) -> &PersistenceNamespace {
        self.source.namespace()
    }
    pub fn source(&self) -> &SourceSubmission {
        &self.source
    }
    /// Application-only rebinding of the publication metadata/revision. The
    /// immutable protected identities remain shared; no O(n) record copy.
    pub(crate) fn with_source(
        &self,
        revision: SnapshotRevision,
        source: SourceSubmission,
    ) -> Result<Self, PersistenceError> {
        if !self.history_facts.is_empty() && (revision != self.revision || source != self.source) {
            return Err(PersistenceError::CorruptStorage);
        }
        if source.namespace() != self.namespace() {
            return Err(PersistenceError::NamespaceMismatch);
        }
        Ok(Self {
            revision,
            source,
            identities: self.identities.clone(),
            history_facts: self.history_facts.clone(),
        })
    }
    pub fn history_facts(&self) -> &[HistoryFactBatch] {
        &self.history_facts
    }
    /// Application-only attachment to the exact publication snapshot. No
    /// public constructor/deserializer can attach an unverified fact payload.
    pub(crate) fn with_history_facts(
        mut self,
        mut facts: Vec<HistoryFactBatch>,
        protector: &IdentityProtector,
    ) -> Result<Self, PersistenceError> {
        let mut definitions = HashSet::new();
        // Adapter order is lexical by definition; normalize at attachment so
        // snapshot equality and its manifest do not depend on producer order.
        facts.sort_by_key(|fact| fact.plan_digest().0);
        for fact in &facts {
            fact.verify(&self.source, protector)?;
            if fact.payload.revision != self.revision || !definitions.insert(fact.plan_digest().0) {
                return Err(PersistenceError::CorruptStorage);
            }
            fact.verify_records(&self.identities)?;
        }
        self.history_facts = facts.into();
        Ok(self)
    }
    pub fn identities(&self) -> &[StoredIdentity] {
        &self.identities
    }
}

/// Successful atomic publication identifies the exact new generation. A receipt
/// says storage committed; it is not proof of regulatory validity or consent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReceipt {
    revision: SnapshotRevision,
}
impl CommitReceipt {
    pub fn revision(&self) -> SnapshotRevision {
        self.revision
    }
}

fn resolve_commit<R: PersistentContextRepository + ?Sized>(
    repository: &R,
    candidate: &HistoricalSnapshot,
) -> Result<CommitResolution, PersistenceError> {
    // The head moves in the transaction that publishes: a receipt cannot
    // coexist with a head behind its revision.
    let head = repository.current_generation(candidate.namespace())?;
    let Some(source) =
        repository.load_submission(candidate.namespace(), candidate.source().submission_id())?
    else {
        return Ok(CommitResolution::NotPublished);
    };
    if source != *candidate.source() {
        return Ok(CommitResolution::ConflictingSubmission);
    }
    match repository.load_snapshot(candidate.namespace(), candidate.revision())? {
        Some(_) if head < Some(candidate.revision()) => Err(PersistenceError::CorruptStorage),
        Some(snapshot) if snapshot == *candidate => {
            Ok(CommitResolution::Published(CommitReceipt {
                revision: candidate.revision(),
            }))
        }
        _ => Ok(CommitResolution::ConflictingSubmission),
    }
}

/// Generic application port. No engine ContextStore dependency and no filesystem
/// discovery. All lookups are exact, namespace-scoped and read only.
pub trait PersistentContextRepository: Send + Sync {
    /// Read one source's authenticated fact inventory without materializing its
    /// stored record identities. Pin/check the namespace generation across reads.
    /// Unsupported implementations fail technically instead of inventing absence.
    fn load_history_facts(
        &self,
        _namespace: &PersistenceNamespace,
        _revision: SnapshotRevision,
    ) -> Result<Option<HistoricalFactSnapshot>, PersistenceError> {
        Err(PersistenceError::StorageUnavailable)
    }
    /// Public key-confirmation metadata from the initialized repository, never
    /// secret material. A historical producer verifies this before reading data,
    /// including when its selected namespace has no snapshots yet.
    fn load_protection_audit(&self) -> Result<ProtectionAudit, PersistenceError> {
        Err(PersistenceError::StorageUnavailable)
    }
    /// Latest exact occurrence and its source, including omitted identities.
    /// A default fails closed: unsupported provenance is never an empty history.
    /// The caller pins/checks generation when combining several historical reads.
    fn lookup_identity_occurrence(
        &self,
        _namespace: &PersistenceNamespace,
        _identity: &PersistentRecordIdentity,
    ) -> Result<Option<HistoricalIdentityOccurrence>, PersistenceError> {
        Err(PersistenceError::StorageUnavailable)
    }
    /// The latest committed occurrence in a revision lower than `before`: what
    /// `lookup_identity_occurrence` answered when `before` was the next
    /// revision. It lets a committed revision be audited again exactly as at
    /// its approval (U-CAD-07). A default fails closed, as above.
    fn lookup_identity_occurrence_before(
        &self,
        _namespace: &PersistenceNamespace,
        _identity: &PersistentRecordIdentity,
        _before: SnapshotRevision,
    ) -> Result<Option<HistoricalIdentityOccurrence>, PersistenceError> {
        Err(PersistenceError::StorageUnavailable)
    }
    /// Latest committed occurrence, including identities no longer present in
    /// the current snapshot. Omission does not erase history or imply revocation.
    fn lookup_identity(
        &self,
        namespace: &PersistenceNamespace,
        identity: &PersistentRecordIdentity,
    ) -> Result<Option<StoredIdentity>, PersistenceError>;
    fn load_current_snapshot(
        &self,
        namespace: &PersistenceNamespace,
    ) -> Result<Option<HistoricalSnapshot>, PersistenceError>;
    fn load_snapshot(
        &self,
        namespace: &PersistenceNamespace,
        revision: SnapshotRevision,
    ) -> Result<Option<HistoricalSnapshot>, PersistenceError>;
    fn load_submission(
        &self,
        namespace: &PersistenceNamespace,
        submission_id: &str,
    ) -> Result<Option<SourceSubmission>, PersistenceError>;
    /// A lost commit response is not evidence of rollback. Resolve by immutable
    /// submission identity and exact snapshot value; never retry as a new run.
    /// The rare successful recovery may materialize one snapshot, not history.
    fn resolve_commit(
        &self,
        candidate: &HistoricalSnapshot,
    ) -> Result<CommitResolution, PersistenceError> {
        resolve_commit(self, candidate)
    }
    /// Exact committed generation without materializing records. Implementations
    /// may override this compatibility default with a metadata-only query.
    fn current_generation(
        &self,
        namespace: &PersistenceNamespace,
    ) -> Result<Option<SnapshotRevision>, PersistenceError> {
        Ok(self.load_current_snapshot(namespace)?.map(|s| s.revision()))
    }
    /// At most 128 source metadata entries after an exclusive revision cursor,
    /// in ascending revision order. No identity payloads are loaded. A default
    /// fails closed so existing third-party ports never invent an empty history.
    fn load_submission_page(
        &self,
        _namespace: &PersistenceNamespace,
        _after: Option<SnapshotRevision>,
    ) -> Result<Vec<(SnapshotRevision, SourceSubmission)>, PersistenceError> {
        Err(PersistenceError::StorageUnavailable)
    }
    /// None is an empty namespace; no sentinel snapshot/revision is fabricated.
    /// expected_generation=None means exactly no previously committed snapshot.
    fn begin_transaction(
        &self,
        namespace: &PersistenceNamespace,
        expected_generation: Option<SnapshotRevision>,
    ) -> Result<Box<dyn PersistenceTransaction>, PersistenceError>;
}

/// Staged data remains invisible until consuming commit. Consuming abort or
/// dropping a transaction discards it; no partially staged state is published.
pub trait PersistenceTransaction: Send {
    /// Replaces staging; failure clears any previous candidate. It never changes
    /// committed storage, and a later successful explicit stage may retry.
    fn stage_snapshot(&mut self, snapshot: &HistoricalSnapshot) -> Result<(), PersistenceError>;
    fn commit(self: Box<Self>) -> Result<CommitReceipt, PersistenceError>;
    fn abort(self: Box<Self>) -> Result<(), PersistenceError>;
}

/// Read-only resolution of an attempt with a known immutable submission and
/// candidate revision. It never reapplies staging or interprets CAD approval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitResolution {
    Published(CommitReceipt),
    NotPublished,
    ConflictingSubmission,
}

mod sqlite;
pub use sqlite::{
    HistoryInventory, HistoryLine, SQLitePersistenceAdapter, SQLiteStorageSettings, VerifiedBackup,
};
