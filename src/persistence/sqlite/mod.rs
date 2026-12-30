//! Real local repository. SQL exists only in this adapter; no regulatory rules,
//! approval transitions, raw clinical fields or implicit storage discovery.
use super::*;
use crate::ProtectionError;
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use std::{
    fs::File,
    path::Path,
    sync::{Mutex, MutexGuard},
};
mod codec;
use super::file_security as security;
// Format3 adds sealed history batches. Legacy1/2 are read without migration.
const FORMAT: i64 = 3;
const APPLICATION: i64 = 0x4c4e5452;
const SCHEMA: &str = r#"
CREATE TABLE storage_meta(singleton INTEGER PRIMARY KEY CHECK(singleton=1),audit BLOB NOT NULL);
CREATE TABLE namespaces(ns BLOB PRIMARY KEY,generation INTEGER NOT NULL CHECK(generation>0)) WITHOUT ROWID;
CREATE TABLE snapshots(ns BLOB NOT NULL,revision INTEGER NOT NULL CHECK(revision>0),submission TEXT NOT NULL,source BLOB NOT NULL,proof BLOB NOT NULL CHECK(length(proof)=32),record_count INTEGER NOT NULL CHECK(record_count>=0),PRIMARY KEY(ns,revision),UNIQUE(ns,submission),FOREIGN KEY(ns) REFERENCES namespaces(ns)) WITHOUT ROWID;
CREATE TABLE records(ns BLOB NOT NULL,revision INTEGER NOT NULL,ordinal INTEGER NOT NULL,identity BLOB NOT NULL,payload BLOB NOT NULL,key_proof BLOB NOT NULL CHECK(length(key_proof)=32),record_proof BLOB NOT NULL CHECK(length(record_proof)=32),PRIMARY KEY(ns,revision,ordinal),UNIQUE(ns,revision,identity),FOREIGN KEY(ns,revision) REFERENCES snapshots(ns,revision)) WITHOUT ROWID;
CREATE TABLE latest(ns BLOB NOT NULL,identity BLOB NOT NULL,revision INTEGER NOT NULL,ordinal INTEGER NOT NULL,PRIMARY KEY(ns,identity),FOREIGN KEY(ns,revision,ordinal) REFERENCES records(ns,revision,ordinal)) WITHOUT ROWID;
CREATE TABLE history_batches(ns BLOB NOT NULL,revision INTEGER NOT NULL,definition BLOB NOT NULL CHECK(length(definition)=32),payload BLOB NOT NULL,seal BLOB NOT NULL,key_proof BLOB NOT NULL CHECK(length(key_proof)=32),record_proof BLOB NOT NULL CHECK(length(record_proof)=32),PRIMARY KEY(ns,revision,definition),FOREIGN KEY(ns,revision) REFERENCES snapshots(ns,revision)) WITHOUT ROWID;
CREATE TABLE snapshot_manifests(ns BLOB NOT NULL,revision INTEGER NOT NULL,payload BLOB NOT NULL,seal BLOB NOT NULL,key_proof BLOB NOT NULL CHECK(length(key_proof)=32),record_proof BLOB NOT NULL CHECK(length(record_proof)=32),PRIMARY KEY(ns,revision),FOREIGN KEY(ns,revision) REFERENCES snapshots(ns,revision)) WITHOUT ROWID;
"#;
// T-UR-052: `records` says which occurrence is the newest (same walk as below)
// and `latest` must point at that very row. When its entry is missing or stale
// the LEFT join yields a NULL revision, so decoding fails instead of reporting
// a known identity as absent or as it was. Existing keys serve every seek.
// In a file of its own: benches/persistence.rs explains this very statement.
const OCCURRENCE_SQL: &str = include_str!("occurrence.sql");
// An identity no record holds must have no `latest` entry either.
const DANGLING_SQL: &str = "SELECT 1 FROM latest l WHERE l.ns=?1 AND l.identity=?2 AND NOT EXISTS \
    (SELECT 1 FROM records r WHERE r.ns=l.ns AND r.revision=l.revision AND r.ordinal=l.ordinal AND r.identity=l.identity)";
// U-CAD-07: walk the namespace's snapshots below a revision, newest first, and
// seek the identity in each through UNIQUE(ns,revision,identity); the first
// hit ends the walk. No records table scan, no materialized snapshot.
const OCCURRENCE_BEFORE_SQL: &str = "SELECT s.revision,r.payload,r.key_proof,r.record_proof,s.source,s.proof \
    FROM snapshots s JOIN records r ON r.ns=s.ns AND r.revision=s.revision AND r.identity=?2 \
    WHERE s.ns=?1 AND s.revision<?3 ORDER BY s.revision DESC LIMIT 1";
// A record of revision ?2 that `latest` does not reach.
const BEHIND_SQL: &str = "SELECT 1 FROM records r WHERE r.ns=?1 AND r.revision=?2 AND NOT EXISTS \
    (SELECT 1 FROM latest l WHERE l.ns=r.ns AND l.identity=r.identity AND l.revision>=r.revision)";
// Below revision ?2, a record lost or stored under an identity other than its
// own: the payload opens with `{"identity":` and the identity as encoded.
const MISINDEXED_SQL: &str = "SELECT 1 FROM snapshots s WHERE s.ns=?1 AND s.revision<?2 AND s.record_count<>\
    (SELECT COUNT(*) FROM records r WHERE r.ns=s.ns AND r.revision=s.revision AND instr(r.payload,r.identity)=13)";
// U-OPS-08: true when `latest` differs from each identity's newest occurrence
// in `records`; UNIQUE(ns,revision,identity) leaves no tie.
const LATEST_MISMATCH_SQL: &str = "WITH expected AS (SELECT ns,identity,revision,ordinal FROM \
    (SELECT ns,identity,revision,ordinal,ROW_NUMBER() OVER (PARTITION BY ns,identity ORDER BY revision DESC) AS n FROM records) WHERE n=1) \
    SELECT EXISTS(SELECT ns,identity,revision,ordinal FROM expected EXCEPT SELECT ns,identity,revision,ordinal FROM latest) \
    OR EXISTS(SELECT ns,identity,revision,ordinal FROM latest EXCEPT SELECT ns,identity,revision,ordinal FROM expected)";
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SQLiteStorageSettings {
    pub format_version: u32,
    pub sqlite_version: String,
    pub journal_mode: String,
    pub synchronous: i64,
    pub cache_kib: i64,
    pub mmap_bytes: i64,
}
struct Inner {
    connection: Mutex<Connection>,
    protector: IdentityProtector,
    _database: Option<File>,
    root: security::RootGuard,
    /// Namespace, revision and database state `check_earlier_identities` passed.
    checked_identities: Mutex<Option<CheckedView>>,
    #[cfg(test)]
    fault: Mutex<Option<TestFault>>,
}
/// Namespace, revision, data version and own changes of one reading.
type CheckedView = (Vec<u8>, i64, i64, u64);
#[derive(Clone)]
pub struct SQLitePersistenceAdapter {
    inner: Arc<Inner>,
}
impl fmt::Debug for SQLitePersistenceAdapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SQLitePersistenceAdapter { .. }")
    }
}
fn sql(error: rusqlite::Error) -> PersistenceError {
    match error.sqlite_error_code() {
        Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked) => {
            PersistenceError::StorageBusy
        }
        Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase) => {
            PersistenceError::CorruptStorage
        }
        _ => PersistenceError::StorageUnavailable,
    }
}
/// The error of a query whose answer a sound archive always has. A missing
/// table or row, or a value of another type, is corruption; contention and an
/// outage keep their own class (T-UR-070).
fn owed(error: rusqlite::Error) -> PersistenceError {
    match error.sqlite_error_code() {
        None | Some(rusqlite::ErrorCode::Unknown) => PersistenceError::CorruptStorage,
        _ => sql(error),
    }
}
fn number(value: u64) -> Result<i64, PersistenceError> {
    i64::try_from(value).map_err(|_| PersistenceError::RevisionOverflow)
}
/// The file header, read through SQLite's own handle and before the first query,
/// which could run recovery on a file that is not ours. A second descriptor
/// would release SQLite's locks when closed (T-UR-065).
fn header(c: &Connection) -> Result<(), PersistenceError> {
    use rusqlite::ffi;
    let mut bytes = [0u8; 100];
    // SAFETY: the handle is open for as long as `c` is borrowed. For the main
    // database SQLite returns its open `sqlite3_file`, checked for null here,
    // and `xRead` writes at most the given length into `bytes`.
    let code = unsafe {
        let mut file: *mut ffi::sqlite3_file = std::ptr::null_mut();
        let found = ffi::sqlite3_file_control(
            c.handle(),
            c"main".as_ptr(),
            ffi::SQLITE_FCNTL_FILE_POINTER,
            (&raw mut file).cast(),
        );
        let read = file
            .as_ref()
            .and_then(|file| file.pMethods.as_ref())
            .and_then(|methods| methods.xRead);
        match read {
            Some(read) if found == ffi::SQLITE_OK => {
                read(file, bytes.as_mut_ptr().cast(), bytes.len() as _, 0)
            }
            _ => ffi::SQLITE_ERROR,
        }
    };
    match code {
        ffi::SQLITE_OK => {}
        ffi::SQLITE_IOERR_SHORT_READ => return Err(PersistenceError::CorruptStorage),
        _ => return Err(PersistenceError::StorageUnavailable),
    }
    if &bytes[..16] != b"SQLite format 3\0" {
        return Err(PersistenceError::CorruptStorage);
    }
    let word = |start: usize| {
        u32::from_be_bytes([
            bytes[start],
            bytes[start + 1],
            bytes[start + 2],
            bytes[start + 3],
        ]) as i64
    };
    if word(68) != APPLICATION {
        return Err(PersistenceError::UnrecognizedStorage);
    }
    if !matches!(word(60), 1 | 2 | FORMAT) {
        return Err(PersistenceError::UnsupportedStorageVersion { found: word(60) });
    }
    if bytes[18] != 1 || bytes[19] != 1 {
        return Err(PersistenceError::UnsupportedStorageConfiguration);
    }
    Ok(())
}
fn configure(c: &Connection, new: bool) -> Result<(), PersistenceError> {
    c.busy_timeout(std::time::Duration::ZERO).map_err(sql)?;
    if !new {
        let mode: String = c
            .pragma_query_value(None, "journal_mode", |r| r.get(0))
            .map_err(sql)?;
        if mode != "delete" {
            return Err(PersistenceError::UnsupportedStorageConfiguration);
        }
    }
    let mode: String = c
        .query_row("PRAGMA journal_mode=DELETE", [], |r| r.get(0))
        .map_err(sql)?;
    c.execute_batch("PRAGMA synchronous=EXTRA; PRAGMA foreign_keys=ON; PRAGMA trusted_schema=OFF; PRAGMA cache_size=-2048; PRAGMA mmap_size=0; PRAGMA temp_store=FILE;").map_err(sql)?;
    c.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)
        .map_err(sql)?;
    let read = |name: &str| {
        c.pragma_query_value(None, name, |r| r.get::<_, i64>(0))
            .map_err(sql)
    };
    if mode != "delete"
        || read("synchronous")? != 3
        || read("foreign_keys")? != 1
        || read("trusted_schema")? != 0
        || read("cache_size")? != -2048
        || read("mmap_size")? != 0
    {
        return Err(PersistenceError::UnsupportedStorageConfiguration);
    }
    Ok(())
}
impl SQLitePersistenceAdapter {
    /// One occurrence row of `sql` (`OCCURRENCE_SQL` or, with `before`,
    /// `OCCURRENCE_BEFORE_SQL`), decoded and verified with the archive key.
    fn occurrence(
        &self,
        ns: &PersistenceNamespace,
        id: &PersistentRecordIdentity,
        query: &str,
        before: Option<i64>,
    ) -> Result<Option<HistoricalIdentityOccurrence>, PersistenceError> {
        let encoded_ns = codec::encode(ns)?;
        let encoded_id = codec::encode(id)?;
        let c = self.lock()?;
        let mut statement = c.prepare_cached(query).map_err(sql)?;
        let mut rows = match before {
            None => statement.query(params![encoded_ns, encoded_id]),
            Some(before) => statement.query(params![encoded_ns, encoded_id, before]),
        }
        .map_err(sql)?;
        let Some(row) = rows.next().map_err(sql)? else {
            let dangling = match before {
                None => c
                    .prepare_cached(DANGLING_SQL)
                    .map_err(sql)?
                    .exists(params![encoded_ns, encoded_id])
                    .map_err(sql)?,
                Some(before) => {
                    self.check_earlier_identities(&c, &encoded_ns, before)?;
                    false
                }
            };
            return if dangling {
                Err(PersistenceError::CorruptStorage)
            } else {
                Ok(None)
            };
        };
        let revision: i64 = row.get(0).map_err(|_| PersistenceError::CorruptStorage)?;
        if revision <= 0 {
            return Err(PersistenceError::CorruptStorage);
        }
        // These columns must be non-null BLOBs in a coherent archive. A failed
        // decode includes dangling joins, not an ordinary "not found" result.
        let blob = |index| {
            row.get::<_, Vec<u8>>(index)
                .map_err(|_| PersistenceError::CorruptStorage)
        };
        let record = codec::read_record(&blob(1)?, &blob(2)?, &blob(3)?, &self.inner.protector)?;
        let source = codec::read_source(&blob(4)?, &blob(5)?, &self.inner.protector)?;
        if record.identity() != id {
            return Err(PersistenceError::CorruptStorage);
        }
        HistoricalIdentityOccurrence::new(SnapshotRevision::new(revision as u64), source, record)
            .map(Some)
    }
    /// An absence below a revision is only as good as the identity column the
    /// walk seeks. The column is compared with the stored records once for as
    /// long as the database does not change, not at every absent identity.
    fn check_earlier_identities(
        &self,
        c: &Connection,
        ns: &[u8],
        before: i64,
    ) -> Result<(), PersistenceError> {
        let version = data_version(c)?;
        let view = (ns.to_vec(), before, version, c.total_changes());
        let mut checked = self
            .inner
            .checked_identities
            .lock()
            .map_err(|_| PersistenceError::StorageUnavailable)?;
        if checked.as_ref() == Some(&view) {
            return Ok(());
        }
        if c.prepare_cached(MISINDEXED_SQL)
            .map_err(sql)?
            .exists(params![ns, before])
            .map_err(sql)?
        {
            return Err(PersistenceError::CorruptStorage);
        }
        *checked = Some(view);
        Ok(())
    }
    /// Explicit NEW local archive; never used as a fallback from open failure.
    pub fn create(
        root: &Path,
        key_id: Option<&str>,
        provider: &dyn PersistenceKeyProvider,
    ) -> Result<Self, PersistenceError> {
        let protector = IdentityProtector::preflight(key_id, provider, None)
            .map_err(PersistenceError::Protection)?;
        let root = security::root(root, true)?;
        security::check_files(&root.path, true)?;
        // Closed before SQLite opens the file, except on Windows, where the
        // handle protects it (`security::database`).
        let file = cfg!(windows).then_some(security::new_database(&root.path)?);
        let mut connection = Connection::open_with_flags(
            root.path.join("lintra.db"),
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX
                | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(sql)?;
        configure(&connection, true)?;
        {
            let tx = connection
                .transaction_with_behavior(TransactionBehavior::Exclusive)
                .map_err(sql)?;
            tx.execute_batch(SCHEMA).map_err(sql)?;
            tx.pragma_update(None, "application_id", APPLICATION)
                .map_err(sql)?;
            tx.pragma_update(None, "user_version", FORMAT)
                .map_err(sql)?;
            tx.execute(
                "INSERT INTO storage_meta VALUES(1,?1)",
                [codec::encode(
                    &protector.audit().map_err(PersistenceError::Protection)?,
                )?],
            )
            .map_err(sql)?;
            tx.commit().map_err(sql)?;
        }
        connection.set_prepared_statement_cache_capacity(8);
        Ok(Self {
            inner: Arc::new(Inner {
                connection: Mutex::new(connection),
                protector,
                _database: file,
                root,
                checked_identities: Mutex::new(None),
                #[cfg(test)]
                fault: Mutex::new(None),
            }),
        })
    }
    /// Existing archive only. Header/version and filesystem are checked before
    /// SQLite can run recovery or mutate a foreign/unrecognized database.
    pub fn open(
        root: &Path,
        key_id: Option<&str>,
        provider: &dyn PersistenceKeyProvider,
    ) -> Result<Self, PersistenceError> {
        Self::open_as(root, key_id, provider, false)
    }
    /// The archive as it is, for a run that never commits: its files are not
    /// written. An interrupted write still to recover is `BackupUnverified`,
    /// and only an ordinary `open` recovers it.
    pub fn open_read_only(
        root: &Path,
        key_id: Option<&str>,
        provider: &dyn PersistenceKeyProvider,
    ) -> Result<Self, PersistenceError> {
        Self::open_as(root, key_id, provider, true)
    }
    /// `open`, or with `read_only` an open SQLite itself cannot write through:
    /// no journal recovery, no pragma that persists. A hot journal, which only
    /// a writer could roll back, is then `BackupUnverified` and both files stay
    /// as they are (U-OPS-08 R1-03).
    fn open_as(
        root: &Path,
        key_id: Option<&str>,
        provider: &dyn PersistenceKeyProvider,
        read_only: bool,
    ) -> Result<Self, PersistenceError> {
        let root = security::root(root, false)?;
        security::check_files(&root.path, false)?;
        let file = security::database(&root.path)?;
        let mode = if read_only {
            OpenFlags::SQLITE_OPEN_READ_ONLY
        } else {
            OpenFlags::SQLITE_OPEN_READ_WRITE
        };
        let connection = Connection::open_with_flags(
            root.path.join("lintra.db"),
            mode | OpenFlags::SQLITE_OPEN_NO_MUTEX | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(sql)?;
        header(&connection)?;
        // SQLite falls back to read-only by itself on a file it cannot write.
        if !read_only && connection.is_readonly("main").map_err(sql)? {
            return Err(PersistenceError::StorageUnavailable);
        }
        // The first read takes the shared lock, where SQLite finds a hot journal.
        let version: i64 = connection
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .map_err(|error| match error.sqlite_error_code() {
                Some(rusqlite::ErrorCode::ReadOnly) if read_only => {
                    PersistenceError::BackupUnverified
                }
                _ => sql(error),
            })?;
        if !matches!(version, 1 | 2 | FORMAT) {
            return Err(PersistenceError::UnsupportedStorageVersion { found: version });
        }
        let integrity: String = connection
            .query_row("PRAGMA quick_check", [], |r| r.get(0))
            .map_err(sql)?;
        if integrity != "ok" {
            return Err(PersistenceError::CorruptStorage);
        }
        // A structurally valid SQLite file with missing/replaced Lintra tables is
        // corrupt storage, not an empty archive or an infrastructure outage.
        for probe in [
            "SELECT ns,generation FROM namespaces LIMIT 0",
            "SELECT ns,revision,submission,source,proof,record_count FROM snapshots LIMIT 0",
            "SELECT ns,revision,ordinal,identity,payload,key_proof,record_proof FROM records LIMIT 0",
            "SELECT ns,identity,revision,ordinal FROM latest LIMIT 0",
        ] {
            connection.prepare(probe).map_err(owed)?;
        }
        holds_facts(&connection)?;
        let audit: Vec<u8> = connection
            .query_row(
                "SELECT audit FROM storage_meta WHERE singleton=1",
                [],
                |r| r.get(0),
            )
            .map_err(owed)?;
        let audit: ProtectionAudit = codec::decode(&audit)?;
        let protector = IdentityProtector::preflight(key_id, provider, Some(&audit))
            .map_err(PersistenceError::Protection)?;
        configure(&connection, false)?;
        connection.set_prepared_statement_cache_capacity(8);
        let invalid = connection
            .prepare("PRAGMA foreign_key_check")
            .map_err(sql)?
            .exists([])
            .map_err(sql)?;
        if invalid {
            return Err(PersistenceError::CorruptStorage);
        }
        Ok(Self {
            inner: Arc::new(Inner {
                connection: Mutex::new(connection),
                protector,
                _database: file,
                root,
                checked_identities: Mutex::new(None),
                #[cfg(test)]
                fault: Mutex::new(None),
            }),
        })
    }
    fn lock(&self) -> Result<MutexGuard<'_, Connection>, PersistenceError> {
        let connection = self
            .inner
            .connection
            .lock()
            .map_err(|_| PersistenceError::StorageUnavailable)?;
        // A failed rollback may leave a private transaction active after an I/O
        // fault. Never expose that connection's uncommitted view as published.
        // Reopening the archive performs SQLite recovery before probing again.
        if !connection.is_autocommit() {
            return Err(PersistenceError::StorageUnavailable);
        }
        storage_version(&connection)?;
        Ok(connection)
    }
    pub fn settings(&self) -> Result<SQLiteStorageSettings, PersistenceError> {
        let c = self.lock()?;
        Ok(SQLiteStorageSettings {
            format_version: storage_version(&c)? as u32,
            sqlite_version: rusqlite::version().into(),
            journal_mode: c
                .pragma_query_value(None, "journal_mode", |r| r.get(0))
                .map_err(sql)?,
            synchronous: c
                .pragma_query_value(None, "synchronous", |r| r.get(0))
                .map_err(sql)?,
            cache_kib: 2048,
            mmap_bytes: c
                .pragma_query_value(None, "mmap_size", |r| r.get(0))
                .map_err(sql)?,
        })
    }
    /// Explicit, non-destructive capability upgrade. Open never calls this.
    /// Close older application instances before updating this local archive.
    /// No source, signature, snapshot, generation or index is rewritten.
    ///
    /// Irreversible for older application versions, which cannot read v2:
    /// BACKUP-B (U-OPS-06, D07) requires `backup`, a verified backup taken
    /// from this archive's exact current content. Under the exclusive lock,
    /// the content is digested again; any change since the backup (or a
    /// backup of other content) is `BackupRequired` and nothing is written.
    pub fn upgrade_storage_v1_to_v2(
        &self,
        backup: &VerifiedBackup,
    ) -> Result<(), PersistenceError> {
        let mut c = self.lock()?;
        if storage_version(&c)? >= 2 {
            return Ok(());
        }
        #[cfg(test)]
        self.configure_commit_fault(&mut c);
        let tx = c
            .transaction_with_behavior(TransactionBehavior::Exclusive)
            .map_err(sql)?;
        // Another compatible process may have upgraded before this lock.
        if storage_version(&tx)? == 1 {
            if digest(&tx)? != backup.digest {
                return Err(PersistenceError::BackupRequired);
            }
            // This explicit operation remains exactly v1 -> v2. It does not
            // create fact tables, reinterpret history or upgrade to v3.
            tx.pragma_update(None, "user_version", 2).map_err(sql)?;
        }
        #[cfg(test)]
        self.before_commit(&tx)?;
        tx.commit()
            .map_err(|_| PersistenceError::StorageUpgradeOutcomeUnknown)?;
        if !c.is_autocommit() {
            return Err(PersistenceError::StorageUpgradeOutcomeUnknown);
        }
        #[cfg(test)]
        match self.inner.fault.lock().unwrap().take() {
            Some(TestFault::AfterLost) => {
                return Err(PersistenceError::StorageUpgradeOutcomeUnknown);
            }
            Some(TestFault::AfterExit) => std::process::exit(87),
            _ => {}
        }
        Ok(())
    }
    /// BACKUP-B (U-OPS-06, D07): a manual, consistent and verified backup of
    /// this archive into `destination`, a folder that must not exist yet.
    ///
    /// - Consistent: `VACUUM INTO` writes a transactionally consistent
    ///   snapshot read through this connection, never a copy of the open
    ///   database file. It runs under this adapter's lock, so no write of
    ///   this instance interleaves.
    /// - Private: the folder is created as an archive root (0700 or a
    ///   protected DACL) and `lintra.db` as an empty owner-only file before
    ///   SQLite fills it; the file is synced to disk before verification.
    /// - Verified: the copy is reopened with `open` and the given key (header,
    ///   version, integrity, protection audit, foreign keys) and its logical
    ///   content digest must equal this archive's, digested right after the
    ///   copy under the same lock: a write from another process in between
    ///   fails the verification instead of passing unnoticed.
    /// - Owned: the folder is reserved by creating it atomically; one that
    ///   exists, or that another caller creates first, is
    ///   `StorageAlreadyExists` and is left untouched (R1-01).
    /// - Outside the archive: a destination inside this archive's root is
    ///   `UnsafeStorageLocation` before anything is created, since the root
    ///   holds only the database and its journal and would no longer open
    ///   (R1-02).
    /// - On any failure once this call has created the database, the folder and
    ///   its files are removed (`BackupUnverified` for a copy that does not
    ///   verify), so no unverified backup is left looking like a good one;
    ///   `CopyNotRemoved` says when the system did not allow it. An
    ///   archive another caller creates first in the reserved folder is
    ///   theirs: `StorageAlreadyExists`, untouched (T-UR-064). The archive
    ///   itself is only read.
    pub fn backup(
        &self,
        destination: &Path,
        key_id: Option<&str>,
        provider: &dyn PersistenceKeyProvider,
    ) -> Result<VerifiedBackup, PersistenceError> {
        if !destination.is_absolute() {
            return Err(PersistenceError::UnsafeStorageLocation);
        }
        // Canonical paths: one spelling of each existing folder on both OSes.
        let canonical = |path: &Path| {
            std::fs::canonicalize(path).map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => PersistenceError::StorageUninitialized,
                _ => PersistenceError::StorageUnavailable,
            })
        };
        let parent = destination
            .parent()
            .ok_or(PersistenceError::UnsafeStorageLocation)?;
        if canonical(parent)?.starts_with(canonical(&self.inner.root.path)?) {
            return Err(PersistenceError::UnsafeStorageLocation);
        }
        let root = security::new_root(destination)?;
        let file = match security::new_database(&root.path) {
            Ok(file) => file,
            Err(error) => {
                drop(root);
                // Removes the folder only while it is empty.
                let _ = std::fs::remove_dir(destination);
                return Err(error);
            }
        };
        let result = self.backup_into(root, file, key_id, provider);
        result.map_err(|error| discarded(destination, error))
    }
    fn backup_into(
        &self,
        root: security::RootGuard,
        file: File,
        key_id: Option<&str>,
        provider: &dyn PersistenceKeyProvider,
    ) -> Result<VerifiedBackup, PersistenceError> {
        let destination = root.path.clone();
        let destination = destination.as_path();
        let target = root.path.join("lintra.db");
        let target = target
            .to_str()
            .ok_or(PersistenceError::UnsafeStorageLocation)?;
        let source = {
            let c = self.lock()?;
            c.execute("VACUUM INTO ?1", [target]).map_err(sql)?;
            #[cfg(test)]
            self.tamper_backup(target);
            file.sync_all()
                .map_err(|_| PersistenceError::StorageUnavailable)?;
            digest(&c)?
        };
        drop(file);
        drop(root);
        #[cfg(unix)]
        File::open(destination)
            .and_then(|directory| directory.sync_all())
            .map_err(|_| PersistenceError::StorageUnavailable)?;
        let copy = Self::open(destination, key_id, provider)
            .map_err(|_| PersistenceError::BackupUnverified)?;
        // The version is the copy's own: the archive may be upgraded by another
        // process after its digest (T-UR-073).
        let (copied, format_version) = copy
            .lock()
            .and_then(|c| Ok((digest(&c)?, storage_version(&c)? as u32)))
            .map_err(|_| PersistenceError::BackupUnverified)?;
        if copied != source {
            return Err(PersistenceError::BackupUnverified);
        }
        Ok(VerifiedBackup {
            digest: source,
            format_version,
        })
    }
    /// U-OPS-08: read and verify the whole stored history, one revision at a
    /// time: every namespace, every revision from 1 to its generation (a gap
    /// is corruption, never an absence), each with its signed source, records,
    /// manifest and fact batches, as `load_snapshot` verifies them, and the
    /// identity column lookups seek. No snapshot may lie outside a recorded
    /// namespace, and `latest` must index each identity's newest occurrence. Returns the counts an
    /// operator can compare with what they expect; any failure is an error,
    /// never a smaller count.
    pub fn verify_history(&self) -> Result<HistoryInventory, PersistenceError> {
        self.verify_history_lines().map(|(inventory, _)| inventory)
    }
    /// M-FLUSSI-02 (D-10): `verify_history`, plus what each verified line
    /// holds, for the operator to see before an archive is imported: its
    /// namespace (the organization), the verified source of every revision
    /// in order (flow, version, period, date) and its record count. Nothing
    /// is returned unless the whole history verified.
    pub fn verify_history_lines(
        &self,
    ) -> Result<(HistoryInventory, Vec<HistoryLine>), PersistenceError> {
        let c = self.lock()?;
        let before = data_version(&c)?;
        let verified = self.verified_lines(&c);
        // A publication between two of the queries looks like a gap in the
        // history (T-UR-072). A read transaction would fail its commit instead.
        if matches!(verified, Err(PersistenceError::CorruptStorage)) && data_version(&c)? != before
        {
            return Err(PersistenceError::StorageBusy);
        }
        verified
    }
    fn verified_lines(
        &self,
        c: &Connection,
    ) -> Result<(HistoryInventory, Vec<HistoryLine>), PersistenceError> {
        let mut lines = Vec::new();
        let p = &self.inner.protector;
        holds_facts(c)?;
        let orphan = c
            .prepare("SELECT 1 FROM snapshots WHERE ns NOT IN (SELECT ns FROM namespaces)")
            .map_err(sql)?
            .exists([])
            .map_err(sql)?;
        if orphan {
            return Err(PersistenceError::CorruptStorage);
        }
        let heads: Vec<(Vec<u8>, i64)> = c
            .prepare("SELECT ns,generation FROM namespaces ORDER BY ns")
            .map_err(sql)?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(sql)?
            .collect::<Result<_, _>>()
            .map_err(sql)?;
        let mut inventory = HistoryInventory::default();
        for (encoded, generation) in heads {
            let mut line: Option<HistoryLine> = None;
            let revisions: Vec<i64> = c
                .prepare("SELECT revision FROM snapshots WHERE ns=?1 ORDER BY revision")
                .map_err(sql)?
                .query_map([&encoded], |r| r.get(0))
                .map_err(sql)?
                .collect::<Result<_, _>>()
                .map_err(sql)?;
            // Compared with the rows actually read: the stored generation is
            // not trusted to size anything (R1-01).
            let consecutive = revisions
                .iter()
                .enumerate()
                .all(|(index, revision)| *revision == index as i64 + 1);
            if generation < 1 || revisions.len() as i64 != generation || !consecutive {
                return Err(PersistenceError::CorruptStorage);
            }
            for revision in revisions {
                let revision = SnapshotRevision::new(revision as u64);
                let (body, proof): (Vec<u8>, Vec<u8>) = c
                    .query_row(
                        "SELECT source,proof FROM snapshots WHERE ns=?1 AND revision=?2",
                        params![encoded, number(revision.value())?],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .map_err(owed)?;
                // The namespace comes from the signed source and must be the
                // one the row is stored under.
                let source = codec::read_source(&body, &proof, p)?;
                if codec::encode(source.namespace())? != encoded {
                    return Err(PersistenceError::CorruptStorage);
                }
                let snapshot = read_snapshot(c, source.namespace(), &encoded, revision, p)?;
                // Lookups seek the identity column, which the record proofs do
                // not cover: it must be the verified record's identity (R1-02).
                let stored: Vec<Vec<u8>> = c
                    .prepare(
                        "SELECT identity FROM records WHERE ns=?1 AND revision=?2 ORDER BY ordinal",
                    )
                    .map_err(sql)?
                    .query_map(params![encoded, number(revision.value())?], |r| r.get(0))
                    .map_err(sql)?
                    .collect::<Result<_, _>>()
                    .map_err(sql)?;
                let verified = snapshot
                    .identities()
                    .iter()
                    .map(|record| codec::encode(record.identity()))
                    .collect::<Result<Vec<_>, _>>()?;
                if stored != verified {
                    return Err(PersistenceError::CorruptStorage);
                }
                inventory.revisions += 1;
                inventory.records += snapshot.identities().len() as u64;
                let line = line.get_or_insert_with(|| HistoryLine {
                    namespace: source.namespace().clone(),
                    revisions: Vec::new(),
                    records: 0,
                });
                line.records += snapshot.identities().len() as u64;
                line.revisions.push(source);
                inventory.facts += snapshot
                    .history_facts()
                    .iter()
                    .map(|batch| batch.fact_count() as u64)
                    .sum::<u64>();
            }
            inventory.namespaces += 1;
            lines.extend(line);
        }
        // `latest` is only ever upserted on commit: it must hold exactly each
        // identity's newest occurrence, no row missing, stale or extra. Foreign
        // keys only prove that its rows point at some record (R1-02).
        let inconsistent: bool = c
            .query_row(LATEST_MISMATCH_SQL, [], |r| r.get(0))
            .map_err(sql)?;
        if inconsistent {
            return Err(PersistenceError::CorruptStorage);
        }
        Ok((inventory, lines))
    }
    /// U-OPS-08: isolated restore of `backup`, an archive folder (normally one
    /// `backup` wrote), into `destination`, a new folder.
    ///
    /// - The backup is opened read-only with the key (its header, version,
    ///   integrity, protection audit and foreign keys checked): SQLite cannot
    ///   write to it, and a backup with a hot journal is `BackupUnverified`.
    /// - It is copied with `backup`: consistent copy, atomically reserved
    ///   destination never inside the backup, reopened and found identical.
    /// - The copy's whole history is then verified (`verify_history`).
    ///
    /// Nothing is written but the new folder: no existing archive is
    /// overwritten. A copy whose history does not verify is removed, unless
    /// another instance has already changed it (T-UR-064). Returns the restored
    /// archive, open, and its inventory.
    pub fn restore(
        backup: &Path,
        destination: &Path,
        key_id: Option<&str>,
        provider: &dyn PersistenceKeyProvider,
    ) -> Result<(Self, HistoryInventory), PersistenceError> {
        let source = Self::open_as(backup, key_id, provider, true)?;
        let copied = source.backup(destination, key_id, provider)?;
        drop(source);
        let restored = Self::open(destination, key_id, provider).and_then(|restored| {
            let inventory = restored.verify_history()?;
            Ok((restored, inventory))
        });
        restored.map_err(|error| {
            let content =
                Self::open(destination, key_id, provider).and_then(|copy| digest(&*copy.lock()?));
            if content == Ok(copied.digest) {
                discarded(destination, error)
            } else {
                error
            }
        })
    }
    /// Read-only access to the configured producer, already checked against the
    /// archive audit. Services still select fields via compiled profiles.
    pub fn protector(&self) -> &IdentityProtector {
        &self.inner.protector
    }
}
/// One verified history line (`verify_history_lines`): the namespace, the
/// source of each revision in revision order and the records stored over
/// all of them. Sources carry flow, version and period; no record content.
#[derive(Debug, Clone)]
pub struct HistoryLine {
    pub namespace: PersistenceNamespace,
    pub revisions: Vec<SourceSubmission>,
    pub records: u64,
}
/// What `SQLitePersistenceAdapter::verify_history` read and verified: counts
/// only, no content.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HistoryInventory {
    pub namespaces: u64,
    pub revisions: u64,
    /// Stored identities over all revisions.
    pub records: u64,
    /// History facts over all revisions (empty before format 3).
    pub facts: u64,
}
/// Proof returned only by `SQLitePersistenceAdapter::backup`: a backup of
/// this content was written, reopened with the key and found identical. The
/// digest stays private, so the proof cannot be forged or edited; it does
/// not keep the backup on disk (removing it later is the operator's act).
#[derive(Clone, PartialEq, Eq)]
pub struct VerifiedBackup {
    digest: [u8; 32],
    format_version: u32,
}
impl VerifiedBackup {
    /// Storage format of the archive (and of its backup) when it was taken.
    pub fn format_version(&self) -> u32 {
        self.format_version
    }
}
impl fmt::Debug for VerifiedBackup {
    // The digest covers protected content: keep it out of diagnostics.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VerifiedBackup")
            .field("format_version", &self.format_version)
            .finish_non_exhaustive()
    }
}

/// Removes a copy this process created and returns the error of the operation,
/// or says that the copy is still there. The journal goes first: once the
/// database is gone, another caller may create its own in the folder.
fn discarded(folder: &Path, error: PersistenceError) -> PersistenceError {
    let removed = ["lintra.db-journal", "lintra.db"].map(|name| {
        !matches!(std::fs::remove_file(folder.join(name)),
            Err(error) if error.kind() != std::io::ErrorKind::NotFound)
    });
    let _ = std::fs::remove_dir(folder);
    if removed == [true, true] {
        error
    } else {
        PersistenceError::CopyNotRemoved {
            cause: Box::new(error),
        }
    }
}

/// SHA-256 of an archive's logical content: storage version, every schema
/// entry, and every row of every table in primary-key order, each value
/// tagged with its type and length. Two archives with the same digest hold
/// the same data whatever their page layout (`VACUUM INTO` rewrites pages).
fn digest(c: &Connection) -> Result<[u8; 32], PersistenceError> {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    let mut put = |tag: u8, bytes: &[u8]| {
        hash.update([tag]);
        hash.update((bytes.len() as u64).to_be_bytes());
        hash.update(bytes);
    };
    put(0, &storage_version(c)?.to_be_bytes());
    let mut tables = Vec::new();
    {
        let mut schema = c
            .prepare(
                "SELECT type,name,tbl_name,coalesce(sql,'') FROM sqlite_schema \
                 WHERE name NOT LIKE 'sqlite_%' ORDER BY type,name",
            )
            .map_err(sql)?;
        let mut rows = schema.query([]).map_err(sql)?;
        while let Some(row) = rows.next().map_err(sql)? {
            let text = |i| row.get::<_, String>(i).map_err(sql);
            let (kind, name) = (text(0)?, text(1)?);
            for value in [&kind, &name, &text(2)?, &text(3)?] {
                put(1, value.as_bytes());
            }
            if kind == "table" {
                tables.push(name);
            }
        }
    }
    for table in tables {
        let quoted = format!("\"{}\"", table.replace('"', "\"\""));
        let columns = c
            .prepare(&format!("SELECT * FROM {quoted} LIMIT 0"))
            .map_err(sql)?
            .column_count();
        let order = (1..=columns)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let mut statement = c
            .prepare(&format!("SELECT * FROM {quoted} ORDER BY {order}"))
            .map_err(sql)?;
        let mut rows = statement.query([]).map_err(sql)?;
        while let Some(row) = rows.next().map_err(sql)? {
            put(2, &[]);
            for index in 0..columns {
                use rusqlite::types::ValueRef;
                match row.get_ref(index).map_err(sql)? {
                    ValueRef::Null => put(3, &[]),
                    ValueRef::Integer(v) => put(4, &v.to_be_bytes()),
                    ValueRef::Real(v) => put(5, &v.to_bits().to_be_bytes()),
                    ValueRef::Text(v) => put(6, v),
                    ValueRef::Blob(v) => put(7, v),
                }
            }
        }
    }
    Ok(hash.finalize().into())
}
/// Changes when another connection has written to the database.
fn data_version(c: &Connection) -> Result<i64, PersistenceError> {
    c.pragma_query_value(None, "data_version", |r| r.get(0))
        .map_err(sql)
}
fn storage_version(c: &Connection) -> Result<i64, PersistenceError> {
    let version = c
        .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
        .map_err(sql)?;
    if !matches!(version, 1 | 2 | FORMAT) {
        return Err(PersistenceError::UnsupportedStorageVersion { found: version });
    }
    Ok(version)
}
/// Whether the format declared keeps history facts, once the tables agree with
/// it: a current archive without theirs could publish nothing, and an earlier
/// format that has facts would hide them.
fn holds_facts(c: &Connection) -> Result<bool, PersistenceError> {
    if storage_version(c)? == FORMAT {
        for probe in [
            "SELECT ns,revision,definition,payload,seal,key_proof,record_proof FROM history_batches LIMIT 0",
            "SELECT ns,revision,payload,seal,key_proof,record_proof FROM snapshot_manifests LIMIT 0",
        ] {
            c.prepare_cached(probe).map_err(owed)?;
        }
        return Ok(true);
    }
    let table = c
        .prepare_cached("SELECT 1 FROM sqlite_schema WHERE type='table' AND name='history_batches'")
        .map_err(sql)?
        .exists([])
        .map_err(sql)?;
    if table
        && c.prepare_cached("SELECT 1 FROM history_batches")
            .map_err(sql)?
            .exists([])
            .map_err(sql)?
    {
        return Err(PersistenceError::CorruptStorage);
    }
    Ok(false)
}
fn allow_source_version(c: &Connection, source: &SourceSubmission) -> Result<(), PersistenceError> {
    let version = storage_version(c)?;
    if version == 1 && source.missing_trace_consent().is_some() {
        return Err(PersistenceError::StorageUpgradeRequired {
            found: 1,
            required: 2,
        });
    }
    Ok(())
}
fn generation(c: &Connection, ns: &[u8]) -> Result<Option<SnapshotRevision>, PersistenceError> {
    // A missing/stale head cannot make existing history look empty. MAX
    // seeks the same (ns,revision) primary key and does not load records.
    // Both values must belong to ONE SQLite statement/read view: the local
    // mutex cannot prevent another process committing between two SELECTs.
    let (head, latest): (Option<i64>, Option<i64>) = c
        .query_row(
            "SELECT (SELECT generation FROM namespaces WHERE ns=?1), (SELECT MAX(revision) FROM snapshots WHERE ns=?1)",
            [ns],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(sql)?;
    if head != latest || head.is_some_and(|value| value <= 0) {
        return Err(PersistenceError::CorruptStorage);
    }
    Ok(head.map(|value| SnapshotRevision::new(value as u64)))
}
fn check(
    expected: Option<SnapshotRevision>,
    actual: Option<SnapshotRevision>,
) -> Result<(), PersistenceError> {
    if expected != actual {
        Err(PersistenceError::GenerationConflict { expected, actual })
    } else {
        Ok(())
    }
}
impl PersistentContextRepository for SQLitePersistenceAdapter {
    fn load_protection_audit(&self) -> Result<ProtectionAudit, PersistenceError> {
        let c = self.lock()?;
        let bytes: Vec<u8> = c
            .query_row(
                "SELECT audit FROM storage_meta WHERE singleton=1",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(sql)?
            .ok_or(PersistenceError::CorruptStorage)?;
        let audit = codec::decode(&bytes)?;
        self.inner
            .protector
            .verify_audit(&audit)
            .map_err(PersistenceError::Protection)?;
        Ok(audit)
    }
    fn lookup_identity_occurrence(
        &self,
        ns: &PersistenceNamespace,
        id: &PersistentRecordIdentity,
    ) -> Result<Option<HistoricalIdentityOccurrence>, PersistenceError> {
        if id.namespace() != ns {
            return Err(PersistenceError::NamespaceMismatch);
        }
        self.inner
            .protector
            .verify_identity(id)
            .map_err(PersistenceError::Protection)?;
        // Every join seeks an existing key, one per revision of the namespace. A
        // single SQLite statement sees one consistent read view; no storage
        // migration, records scan, or materialized snapshot needed.
        self.occurrence(ns, id, OCCURRENCE_SQL, None)
    }
    fn lookup_identity_occurrence_before(
        &self,
        ns: &PersistenceNamespace,
        id: &PersistentRecordIdentity,
        before: SnapshotRevision,
    ) -> Result<Option<HistoricalIdentityOccurrence>, PersistenceError> {
        if id.namespace() != ns {
            return Err(PersistenceError::NamespaceMismatch);
        }
        self.inner
            .protector
            .verify_identity(id)
            .map_err(PersistenceError::Protection)?;
        let before = number(before.value())?;
        self.occurrence(ns, id, OCCURRENCE_BEFORE_SQL, Some(before))
    }
    fn lookup_identity(
        &self,
        ns: &PersistenceNamespace,
        id: &PersistentRecordIdentity,
    ) -> Result<Option<StoredIdentity>, PersistenceError> {
        Ok(self
            .lookup_identity_occurrence(ns, id)?
            .map(|occurrence| occurrence.record().clone()))
    }
    fn load_history_facts(
        &self,
        ns: &PersistenceNamespace,
        revision: SnapshotRevision,
    ) -> Result<Option<HistoricalFactSnapshot>, PersistenceError> {
        let encoded = codec::encode(ns)?;
        let c = self.lock()?;
        let row: Option<(Vec<u8>, Vec<u8>)> = c
            .prepare_cached("SELECT source,proof FROM snapshots WHERE ns=?1 AND revision=?2")
            .map_err(sql)?
            .query_row(params![encoded, number(revision.value())?], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()
            .map_err(sql)?;
        let Some((body, proof)) = row else {
            return Ok(None);
        };
        let source = codec::read_source(&body, &proof, &self.inner.protector)?;
        if source.namespace() != ns {
            return Err(PersistenceError::CorruptStorage);
        }
        let inventory_supported = holds_facts(&c)?;
        let batches = if inventory_supported {
            read_fact_inventory(&c, &encoded, revision, &source, &self.inner.protector)?.1
        } else {
            Vec::new()
        };
        Ok(Some(HistoricalFactSnapshot {
            revision,
            source,
            batches,
            inventory_supported,
        }))
    }
    fn load_current_snapshot(
        &self,
        ns: &PersistenceNamespace,
    ) -> Result<Option<HistoricalSnapshot>, PersistenceError> {
        let encoded = codec::encode(ns)?;
        let c = self.lock()?;
        match generation(&c, &encoded)? {
            Some(revision) => {
                read_snapshot(&c, ns, &encoded, revision, &self.inner.protector).map(Some)
            }
            None => Ok(None),
        }
    }
    fn load_snapshot(
        &self,
        ns: &PersistenceNamespace,
        revision: SnapshotRevision,
    ) -> Result<Option<HistoricalSnapshot>, PersistenceError> {
        let encoded = codec::encode(ns)?;
        let c = self.lock()?;
        let exists = c
            .prepare_cached("SELECT 1 FROM snapshots WHERE ns=?1 AND revision=?2")
            .map_err(sql)?
            .exists(params![encoded, number(revision.value())?])
            .map_err(sql)?;
        if !exists {
            return Ok(None);
        }
        read_snapshot(&c, ns, &encoded, revision, &self.inner.protector).map(Some)
    }
    fn load_submission(
        &self,
        ns: &PersistenceNamespace,
        id: &str,
    ) -> Result<Option<SourceSubmission>, PersistenceError> {
        let encoded = codec::encode(ns)?;
        let c = self.lock()?;
        let value: Option<(Vec<u8>, Vec<u8>)> = c
            .prepare_cached("SELECT source,proof FROM snapshots WHERE ns=?1 AND submission=?2")
            .map_err(sql)?
            .query_row(params![encoded, id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()
            .map_err(sql)?;
        if value.is_none() {
            // The column answers for the signed sources only while it repeats
            // their IDs: otherwise an absence proves nothing.
            check_submission_ids(&c, &encoded, &self.inner.protector)?;
        }
        value
            .map(|(body, proof)| {
                let source = codec::read_source(&body, &proof, &self.inner.protector)?;
                if source.namespace() != ns || source.submission_id() != id {
                    return Err(PersistenceError::CorruptStorage);
                }
                Ok(source)
            })
            .transpose()
    }
    fn current_generation(
        &self,
        ns: &PersistenceNamespace,
    ) -> Result<Option<SnapshotRevision>, PersistenceError> {
        generation(&*self.lock()?, &codec::encode(ns)?)
    }
    /// The receipt also answers for the lookup index the publication advanced.
    fn resolve_commit(
        &self,
        candidate: &HistoricalSnapshot,
    ) -> Result<CommitResolution, PersistenceError> {
        let resolution = super::resolve_commit(self, candidate)?;
        if matches!(resolution, CommitResolution::Published(_)) {
            let behind = self
                .lock()?
                .prepare_cached(BEHIND_SQL)
                .map_err(sql)?
                .exists(params![
                    codec::encode(candidate.namespace())?,
                    number(candidate.revision().value())?
                ])
                .map_err(sql)?;
            if behind {
                return Err(PersistenceError::CorruptStorage);
            }
        }
        Ok(resolution)
    }
    fn load_submission_page(
        &self,
        ns: &PersistenceNamespace,
        after: Option<SnapshotRevision>,
    ) -> Result<Vec<(SnapshotRevision, SourceSubmission)>, PersistenceError> {
        let encoded = codec::encode(ns)?;
        let c = self.lock()?;
        // The primary key (ns,revision) provides a bounded cursor seek. This
        // query never joins records or materializes any snapshot identities.
        let mut statement = c.prepare_cached("SELECT revision,submission,source,proof FROM snapshots WHERE ns=?1 AND revision>?2 ORDER BY revision LIMIT 128").map_err(sql)?;
        let mut rows = statement
            .query(params![
                encoded,
                after.map(|r| number(r.value())).transpose()?.unwrap_or(0)
            ])
            .map_err(sql)?;
        let mut result = Vec::new();
        while let Some(row) = rows.next().map_err(sql)? {
            let revision: i64 = row.get(0).map_err(sql)?;
            if revision <= 0 {
                return Err(PersistenceError::CorruptStorage);
            }
            let source = codec::read_source(
                &row.get::<_, Vec<u8>>(2).map_err(sql)?,
                &row.get::<_, Vec<u8>>(3).map_err(sql)?,
                &self.inner.protector,
            )?;
            if source.namespace() != ns
                || source.submission_id() != row.get::<_, String>(1).map_err(sql)?
            {
                return Err(PersistenceError::CorruptStorage);
            }
            result.push((SnapshotRevision::new(revision as u64), source));
        }
        Ok(result)
    }
    fn begin_transaction(
        &self,
        ns: &PersistenceNamespace,
        expected: Option<SnapshotRevision>,
    ) -> Result<Box<dyn PersistenceTransaction>, PersistenceError> {
        let encoded = codec::encode(ns)?;
        check(expected, generation(&*self.lock()?, &encoded)?)?;
        Ok(Box::new(SQLiteTransaction {
            adapter: self.clone(),
            namespace: ns.clone(),
            expected,
            staged: None,
        }))
    }
}
/// Every submission ID lookups seek is the one its signed source carries.
fn check_submission_ids(
    c: &Connection,
    encoded: &[u8],
    p: &IdentityProtector,
) -> Result<(), PersistenceError> {
    let mut statement = c
        .prepare_cached("SELECT submission,source,proof FROM snapshots WHERE ns=?1")
        .map_err(sql)?;
    let mut rows = statement.query([encoded]).map_err(sql)?;
    while let Some(row) = rows.next().map_err(sql)? {
        let id: String = row.get(0).map_err(|_| PersistenceError::CorruptStorage)?;
        let source = codec::read_source(
            &row.get::<_, Vec<u8>>(1).map_err(sql)?,
            &row.get::<_, Vec<u8>>(2).map_err(sql)?,
            p,
        )?;
        if source.submission_id() != id {
            return Err(PersistenceError::CorruptStorage);
        }
    }
    Ok(())
}
fn read_snapshot(
    c: &Connection,
    ns: &PersistenceNamespace,
    encoded: &[u8],
    revision: SnapshotRevision,
    p: &IdentityProtector,
) -> Result<HistoricalSnapshot, PersistenceError> {
    let (id, body, proof, count): (String, Vec<u8>, Vec<u8>, i64) = c
        .query_row(
            "SELECT submission,source,proof,record_count FROM snapshots WHERE ns=?1 AND revision=?2",
            params![encoded, number(revision.value())?],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .map_err(owed)?;
    let source = codec::read_source(&body, &proof, p)?;
    if source.namespace() != ns || source.submission_id() != id || count < 0 {
        return Err(PersistenceError::CorruptStorage);
    }
    let mut records = Vec::new();
    let mut query=c.prepare("SELECT ordinal,payload,key_proof,record_proof FROM records WHERE ns=?1 AND revision=?2 ORDER BY ordinal").map_err(sql)?;
    let mut rows = query
        .query(params![encoded, number(revision.value())?])
        .map_err(sql)?;
    while let Some(row) = rows.next().map_err(sql)? {
        let ordinal: i64 = row.get(0).map_err(sql)?;
        if ordinal != records.len() as i64 {
            return Err(PersistenceError::CorruptStorage);
        }
        let payload: Vec<u8> = row.get(1).map_err(sql)?;
        let kp: Vec<u8> = row.get(2).map_err(sql)?;
        let rp: Vec<u8> = row.get(3).map_err(sql)?;
        records.push(codec::read_record(&payload, &kp, &rp, p)?);
    }
    if records.len() as i64 != count {
        return Err(PersistenceError::CorruptStorage);
    }
    let (manifest, facts) = if holds_facts(c)? {
        let (manifest, facts) = read_fact_inventory(c, encoded, revision, &source, p)?;
        (Some(manifest), facts)
    } else {
        (None, Vec::new())
    };
    let snapshot = HistoricalSnapshot::new(revision, source, records)
        .and_then(|snapshot| snapshot.with_history_facts(facts, p))
        .map_err(|_| PersistenceError::CorruptStorage)?;
    if let Some(manifest) = manifest
        && manifest != super::history::SnapshotManifest::create(&snapshot)?
    {
        return Err(PersistenceError::CorruptStorage);
    }
    Ok(snapshot)
}
/// Facts-only indexed read. The manifest is mandatory even for zero batches;
/// it detects deletions without loading the snapshot's record identities.
fn read_fact_inventory(
    c: &Connection,
    encoded: &[u8],
    revision: SnapshotRevision,
    source: &SourceSubmission,
    p: &IdentityProtector,
) -> Result<(super::history::SnapshotManifest, Vec<HistoryFactBatch>), PersistenceError> {
    let (payload, seal, kp, rp): (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) = c.query_row(
        "SELECT payload,seal,key_proof,record_proof FROM snapshot_manifests WHERE ns=?1 AND revision=?2",
        params![encoded, number(revision.value())?], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    ).map_err(owed)?;
    let manifest: super::history::SnapshotManifest = codec::decode(&payload)?;
    let stored = codec::read_record(&seal, &kp, &rp, p)?;
    if stored != manifest.seal(source, p)? {
        return Err(PersistenceError::CorruptStorage);
    }
    let mut facts = Vec::new();
    let mut query = c.prepare("SELECT definition,payload,seal,key_proof,record_proof FROM history_batches WHERE ns=?1 AND revision=?2 ORDER BY definition").map_err(sql)?;
    let mut rows = query
        .query(params![encoded, number(revision.value())?])
        .map_err(sql)?;
    while let Some(row) = rows.next().map_err(sql)? {
        let definition: Vec<u8> = row.get(0).map_err(sql)?;
        let payload: Vec<u8> = row.get(1).map_err(sql)?;
        let seal: Vec<u8> = row.get(2).map_err(sql)?;
        let kp: Vec<u8> = row.get(3).map_err(sql)?;
        let rp: Vec<u8> = row.get(4).map_err(sql)?;
        let batch = codec::read_history(&payload, &seal, &kp, &rp, source, p)?;
        if definition.as_slice() != batch.plan_digest().0 || batch.payload.revision != revision {
            return Err(PersistenceError::CorruptStorage);
        }
        facts.push(batch);
    }
    manifest.verify_batches(revision, &facts)?;
    Ok((manifest, facts))
}
struct SQLiteTransaction {
    adapter: SQLitePersistenceAdapter,
    namespace: PersistenceNamespace,
    expected: Option<SnapshotRevision>,
    staged: Option<HistoricalSnapshot>,
}
impl PersistenceTransaction for SQLiteTransaction {
    fn stage_snapshot(&mut self, snapshot: &HistoricalSnapshot) -> Result<(), PersistenceError> {
        self.staged = None;
        if snapshot.namespace() != &self.namespace {
            return Err(PersistenceError::NamespaceMismatch);
        }
        let next = self
            .expected
            .map(|r| r.next())
            .transpose()
            .map_err(|_| PersistenceError::RevisionOverflow)?
            .unwrap_or(SnapshotRevision::new(1));
        if snapshot.revision() != next {
            return Err(PersistenceError::InvalidRevision);
        }
        snapshot.check_provenance()?;
        self.adapter
            .inner
            .protector
            .verify_submission(snapshot.source())
            .map_err(PersistenceError::Protection)?;
        for record in snapshot.identities() {
            self.adapter
                .inner
                .protector
                .verify_stored_identity(record)
                .map_err(PersistenceError::Protection)?;
        }
        {
            let connection = self.adapter.lock()?;
            allow_source_version(&connection, snapshot.source())?;
            if !snapshot.history_facts().is_empty() && storage_version(&connection)? != FORMAT {
                return Err(PersistenceError::StorageUpgradeRequired {
                    found: storage_version(&connection)?,
                    required: FORMAT,
                });
            }
            for batch in snapshot.history_facts() {
                batch.verify(snapshot.source(), &self.adapter.inner.protector)?;
                if batch.payload.revision != snapshot.revision() {
                    return Err(PersistenceError::CorruptStorage);
                }
            }
        }
        self.staged = Some(snapshot.clone());
        Ok(())
    }
    fn commit(self: Box<Self>) -> Result<CommitReceipt, PersistenceError> {
        let snapshot = self.staged.ok_or(PersistenceError::NothingStaged)?;
        let encoded = codec::encode(&self.namespace)?;
        let mut c = self.adapter.lock()?;
        #[cfg(test)]
        self.adapter.configure_commit_fault(&mut c);
        let tx = c
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        check(self.expected, generation(&tx, &encoded)?)?;
        allow_source_version(&tx, snapshot.source())?;
        if !snapshot.history_facts().is_empty() && storage_version(&tx)? != FORMAT {
            return Err(PersistenceError::StorageUpgradeRequired {
                found: storage_version(&tx)?,
                required: FORMAT,
            });
        }
        check_submission_ids(&tx, &encoded, &self.adapter.inner.protector)?;
        if tx
            .prepare("SELECT 1 FROM snapshots WHERE ns=?1 AND submission=?2")
            .map_err(sql)?
            .exists(params![encoded, snapshot.source().submission_id()])
            .map_err(sql)?
        {
            return Err(PersistenceError::DuplicateSubmission);
        }
        let revision = number(snapshot.revision().value())?;
        tx.execute("INSERT INTO namespaces(ns,generation) VALUES(?1,?2) ON CONFLICT(ns) DO UPDATE SET generation=excluded.generation",params![encoded,revision]).map_err(sql)?;
        let proof = snapshot
            .source()
            .protection_evidence
            .0
            .as_ref()
            .ok_or(PersistenceError::Protection(ProtectionError::Unattested))?;
        tx.execute(
            "INSERT INTO snapshots VALUES(?1,?2,?3,?4,?5,?6)",
            params![
                encoded,
                revision,
                snapshot.source().submission_id(),
                codec::encode(snapshot.source())?,
                proof.as_slice(),
                number(snapshot.identities().len() as u64)?
            ],
        )
        .map_err(sql)?;
        {
            let mut insert = tx
                .prepare_cached("INSERT INTO records VALUES(?1,?2,?3,?4,?5,?6,?7)")
                .map_err(sql)?;
            let mut latest=tx.prepare_cached("INSERT INTO latest VALUES(?1,?2,?3,?4) ON CONFLICT(ns,identity) DO UPDATE SET revision=excluded.revision,ordinal=excluded.ordinal").map_err(sql)?;
            for (index, record) in snapshot.identities().iter().enumerate() {
                let id = codec::encode(record.identity())?;
                let kp = record
                    .identity()
                    .protection_evidence
                    .0
                    .as_ref()
                    .ok_or(PersistenceError::Protection(ProtectionError::Unattested))?;
                let rp = record
                    .protection_evidence
                    .0
                    .as_ref()
                    .ok_or(PersistenceError::Protection(ProtectionError::Unattested))?;
                insert
                    .execute(params![
                        encoded,
                        revision,
                        index as i64,
                        id,
                        codec::record(record)?,
                        kp.as_slice(),
                        rp.as_slice()
                    ])
                    .map_err(sql)?;
                latest
                    .execute(params![encoded, id, revision, index as i64])
                    .map_err(sql)?;
            }
        }
        if !snapshot.history_facts().is_empty() {
            let mut insert = tx
                .prepare_cached("INSERT INTO history_batches VALUES(?1,?2,?3,?4,?5,?6,?7)")
                .map_err(sql)?;
            for batch in snapshot.history_facts() {
                batch.verify(snapshot.source(), &self.adapter.inner.protector)?;
                let kp = batch
                    .seal
                    .identity()
                    .protection_evidence
                    .0
                    .as_ref()
                    .ok_or(PersistenceError::Protection(ProtectionError::Unattested))?;
                let rp = batch
                    .seal
                    .protection_evidence
                    .0
                    .as_ref()
                    .ok_or(PersistenceError::Protection(ProtectionError::Unattested))?;
                insert
                    .execute(params![
                        encoded,
                        revision,
                        batch.plan_digest().0.as_slice(),
                        codec::encode(&batch.payload)?,
                        codec::record(&batch.seal)?,
                        kp.as_slice(),
                        rp.as_slice()
                    ])
                    .map_err(sql)?;
            }
        }
        if storage_version(&tx)? == FORMAT {
            let manifest = super::history::SnapshotManifest::create(&snapshot)?;
            let seal = manifest.seal(snapshot.source(), &self.adapter.inner.protector)?;
            let kp = seal
                .identity()
                .protection_evidence
                .0
                .as_ref()
                .ok_or(PersistenceError::Protection(ProtectionError::Unattested))?;
            let rp = seal
                .protection_evidence
                .0
                .as_ref()
                .ok_or(PersistenceError::Protection(ProtectionError::Unattested))?;
            tx.execute(
                "INSERT INTO snapshot_manifests VALUES(?1,?2,?3,?4,?5,?6)",
                params![
                    encoded,
                    revision,
                    codec::encode(&manifest)?,
                    codec::record(&seal)?,
                    kp.as_slice(),
                    rp.as_slice()
                ],
            )
            .map_err(sql)?;
        }
        #[cfg(test)]
        {
            self.adapter.before_commit(&tx)?;
        }
        // Once COMMIT has been invoked, an error is not automatically a rollback.
        // Consumers resolve the immutable submission/revision through the port.
        tx.commit()
            .map_err(|_| PersistenceError::CommitOutcomeUnknown {
                revision: snapshot.revision(),
            })?;
        if !c.is_autocommit() {
            return Err(PersistenceError::CommitOutcomeUnknown {
                revision: snapshot.revision(),
            });
        }
        #[cfg(test)]
        {
            self.adapter.after_commit(snapshot.revision())?;
        }
        Ok(CommitReceipt {
            revision: snapshot.revision(),
        })
    }
    fn abort(self: Box<Self>) -> Result<(), PersistenceError> {
        Ok(())
    }
}
#[cfg(test)]
mod tests;
#[cfg(test)]
use tests::TestFault;
