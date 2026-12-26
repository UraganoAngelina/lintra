//! Only synthetic records and public, fixed test key material. Subprocesses run
//! this test executable, so crash/restart exercises the real SQLite adapter.
use super::*;
use crate::*;
use chrono::{TimeZone, Utc};
use std::{
    fs,
    path::PathBuf,
    process::{Child, Command},
    time::{Duration, Instant},
};

pub(super) enum TestFault {
    Before,
    RejectCommit,
    DuringExit,
    AfterLost,
    AfterExit,
    PauseBeforeCommit,
    /// BACKUP-B: alter the copy after `VACUUM INTO`, before verification.
    TamperBackup,
}
impl SQLitePersistenceAdapter {
    /// A change `open` accepts (structure, audit and keys intact) but the
    /// content digest does not.
    pub(super) fn tamper_backup(&self, copy: &str) {
        if matches!(
            self.inner.fault.lock().unwrap().take(),
            Some(TestFault::TamperBackup)
        ) {
            Connection::open(copy)
                .unwrap()
                .execute("INSERT INTO namespaces VALUES(x'00',1)", [])
                .unwrap();
        }
    }
    pub(super) fn configure_commit_fault(&self, c: &mut Connection) {
        let mut fault = self.inner.fault.lock().unwrap();
        match fault.as_ref() {
            Some(TestFault::RejectCommit) => {
                c.commit_hook(Some(|| true)).unwrap();
                fault.take();
            }
            // Exit in SQLite's hook without running Rust destructors.
            Some(TestFault::DuringExit) => {
                c.commit_hook(Some(|| std::process::exit(86))).unwrap();
            }
            _ => {}
        }
    }
    pub(super) fn before_commit(
        &self,
        tx: &rusqlite::Transaction<'_>,
    ) -> Result<(), PersistenceError> {
        let mut fault = self.inner.fault.lock().unwrap();
        if matches!(*fault, Some(TestFault::Before)) {
            fault.take();
            return Err(PersistenceError::StorageUnavailable);
        }
        if matches!(*fault, Some(TestFault::DuringExit)) {
            // Spill real uncommitted pages under the rollback journal before
            // entering COMMIT. Recovery must repair disk, not just clear RAM.
            tx.cache_flush().map_err(sql)?;
        }
        if matches!(*fault, Some(TestFault::PauseBeforeCommit)) {
            // The INSERTs exist only inside this writer transaction. A separate
            // process/connection must never observe them as committed history.
            // Flush dirty pages as well: abrupt termination must exercise the
            // rollback journal on disk, not merely discard an in-memory cache.
            tx.cache_flush().map_err(sql)?;
            wait_at_barrier("write-pause");
        }
        Ok(())
    }
    pub(super) fn after_commit(&self, revision: SnapshotRevision) -> Result<(), PersistenceError> {
        match self.inner.fault.lock().unwrap().take() {
            Some(TestFault::AfterLost) => Err(PersistenceError::CommitOutcomeUnknown { revision }),
            Some(TestFault::AfterExit) => std::process::exit(87),
            _ => Ok(()),
        }
    }
}
struct Provider(u8);
impl PersistenceKeyProvider for Provider {
    fn resolve(&self, id: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
        if id != "synthetic-key" {
            return Err(ProtectionError::KeyUnavailable);
        }
        Ok(Arc::new(PersistenceKey::new(vec![self.0; 64])?))
    }
}
fn namespace(unit: &str) -> PersistenceNamespace {
    PersistenceNamespace::new(vec![("unit".into(), NamespaceValue::String(unit.into()))]).unwrap()
}
fn schema() -> CompiledFlowSchema {
    // Extend only the synthetic fixture's key width; never a CAD/SIOC schema.
    let mut raw: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../bundles/synthetic/schemas/SYNTHETIC/v1/flow.json"
    ))
    .unwrap();

    raw["traces"][0]["record_length"] = serde_json::json!(11);
    raw["traces"][0]["fields"][0]["physical"]["length"] = serde_json::json!(8);
    raw["traces"][0]["fields"][1]["physical"]["start"] = serde_json::json!(9);
    SchemaCompiler
        .compile({
            let mut raw: RawFlowSchema = serde_json::from_value(raw).unwrap();
            raw.encoding.resolved = Some(RawResolvedEncoding::Utf8);
            raw
        })
        .unwrap()
}
fn row(p: &IdentityProtector, unit: &str, key: usize, body: &str) -> StoredIdentity {
    make_row(p, &schema(), unit, key, body)
}
fn make_row(
    p: &IdentityProtector,
    schema: &CompiledFlowSchema,
    unit: &str,
    key: usize,
    body: &str,
) -> StoredIdentity {
    let bytes = format!("{key:08}{body:3}").into_bytes();
    let view = RecordView::new(&bytes);
    let trace = &schema.traces()[0];
    let pk = build_join_key(&view, &trace.record_key().field_indexes, trace).unwrap();
    let projection = build_join_key(&view, &[1], trace).unwrap();
    let scope = IdentityProtectionScope::new(
        namespace(unit),
        FlowId("SYNTHETIC".into()),
        PersistenceSchemaScope::SchemaVersion {
            version: SchemaVersion("v1".into()),
        },
        TraceId("T1".into()),
        "record_key".into(),
    )
    .unwrap();
    p.protect_projection(&scope, &pk, &Sha256Digest([17; 32]), &projection)
        .unwrap()
}
fn source(unit: &str, id: &str) -> SourceSubmission {
    SourceSubmission::new(SourceSubmissionParts {
        namespace: namespace(unit),
        submission_id: id.into(),
        schema_key: SchemaKey {
            flow_id: FlowId("SYNTHETIC".into()),
            version: SchemaVersion("v1".into()),
        },
        schema_hash: Sha256Digest([0; 32]),
        period: None,
        created_at: Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap(),
        validator_version: "synthetic-test".into(),
        validation_mode: ValidationMode::LocalOnly,
        validation_status: RunStatus::CompletedValid,
        reference_data_versions: vec![],
        traces: vec![SubmissionTrace {
            trace_id: TraceId("T1".into()),
            presence: TracePresence::Absent,
            input_sha256: None,
        }],
        fingerprint: Fingerprint::new(
            "synthetic-unprotected".into(),
            "fixture".into(),
            b"SYNTHETIC-RAW-SUBMISSION-MARKER".to_vec(),
        )
        .unwrap(),
        state: SessionState::Validated,
    })
    .unwrap()
}
fn snapshot(
    repo: &SQLitePersistenceAdapter,
    unit: &str,
    rev: u64,
    id: &str,
    rows: Vec<StoredIdentity>,
) -> HistoricalSnapshot {
    HistoricalSnapshot::new(
        SnapshotRevision::new(rev),
        repo.protector()
            .protect_submission(&source(unit, id))
            .unwrap(),
        rows,
    )
    .unwrap()
}
fn publish(
    repo: &SQLitePersistenceAdapter,
    snapshot: &HistoricalSnapshot,
) -> Result<CommitReceipt, PersistenceError> {
    let expected = if snapshot.revision().value() == 1 {
        None
    } else {
        Some(SnapshotRevision::new(snapshot.revision().value() - 1))
    };
    let mut tx = repo.begin_transaction(snapshot.namespace(), expected)?;
    tx.stage_snapshot(snapshot)?;
    tx.commit()
}
fn parent() -> tempfile::TempDir {
    // Use the workspace filesystem, not an ephemeral tmpfs which the durable
    // backend intentionally refuses. CI uses ext4 (Linux) or local NTFS (MSVC).
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/sqlite-tests");
    fs::create_dir_all(&base).unwrap();
    tempfile::tempdir_in(base).unwrap()
}
/// BACKUP-B: a verified backup of `repo` at `path`, with the synthetic key.
fn backup(repo: &SQLitePersistenceAdapter, path: &Path) -> VerifiedBackup {
    repo.backup(path, Some("synthetic-key"), &Provider(0xaa))
        .unwrap()
}
fn create(path: &Path) -> SQLitePersistenceAdapter {
    SQLitePersistenceAdapter::create(path, Some("synthetic-key"), &Provider(0xaa)).unwrap()
}
fn open(path: &Path) -> SQLitePersistenceAdapter {
    SQLitePersistenceAdapter::open(path, Some("synthetic-key"), &Provider(0xaa)).unwrap()
}
#[test]
fn roundtrip_restart_immutable_snapshots_omission_namespace_and_settings() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    let p = repo.protector();
    let a = row(p, "A", 1, "A");
    let b = row(p, "A", 2, "B");
    let first = snapshot(&repo, "A", 1, "one", vec![a.clone(), b.clone()]);
    let settings = repo.settings().unwrap();
    assert_eq!(settings.sqlite_version, "3.54.1");
    assert_eq!(settings.journal_mode, "delete");
    assert_eq!(settings.synchronous, 3);
    assert_eq!(settings.cache_kib, 2048);
    assert_eq!(settings.mmap_bytes, 0);
    let mut tx = repo.begin_transaction(&namespace("A"), None).unwrap();
    tx.stage_snapshot(&first).unwrap();
    assert!(
        repo.load_current_snapshot(&namespace("A"))
            .unwrap()
            .is_none()
    );
    tx.commit().unwrap();
    let changed = row(repo.protector(), "A", 1, "C");
    let second = snapshot(&repo, "A", 2, "two", vec![changed.clone()]);
    publish(&repo, &second).unwrap();
    let other = snapshot(
        &repo,
        "B",
        1,
        "one",
        vec![row(repo.protector(), "B", 1, "A")],
    );
    publish(&repo, &other).unwrap();
    assert_ne!(
        first.identities()[0].identity().key_fingerprint(),
        other.identities()[0].identity().key_fingerprint()
    );
    drop(repo);
    let repo = open(&root);
    assert_eq!(
        repo.load_snapshot(&namespace("A"), SnapshotRevision::new(1))
            .unwrap(),
        Some(first)
    );
    assert_eq!(
        repo.load_current_snapshot(&namespace("A")).unwrap(),
        Some(second.clone())
    );
    assert_eq!(
        repo.lookup_identity(&namespace("A"), a.identity()).unwrap(),
        Some(changed)
    );
    assert_eq!(
        repo.lookup_identity(&namespace("A"), b.identity()).unwrap(),
        Some(b)
    );
    assert_eq!(
        repo.resolve_commit(&second).unwrap(),
        CommitResolution::Published(CommitReceipt {
            revision: SnapshotRevision::new(2)
        })
    );
    assert_eq!(
        repo.lookup_identity(&namespace("B"), a.identity())
            .unwrap_err(),
        PersistenceError::NamespaceMismatch
    );
    let duplicate = snapshot(&repo, "A", 3, "two", vec![]);
    assert_eq!(
        publish(&repo, &duplicate).unwrap_err(),
        PersistenceError::DuplicateSubmission
    );
}
#[test]
fn abort_drop_stale_generation_and_failure_before_commit_do_not_publish() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let ns = namespace("A");
    let candidate = snapshot(
        &repo,
        "A",
        1,
        "candidate",
        vec![row(repo.protector(), "A", 7, "A")],
    );
    for abort in [true, false] {
        let mut tx = repo.begin_transaction(&ns, None).unwrap();
        tx.stage_snapshot(&candidate).unwrap();
        if abort {
            tx.abort().unwrap();
        } else {
            drop(tx);
        }
        assert!(repo.load_current_snapshot(&ns).unwrap().is_none());
    }
    *repo.inner.fault.lock().unwrap() = Some(TestFault::Before);
    assert_eq!(
        publish(&repo, &candidate).unwrap_err(),
        PersistenceError::StorageUnavailable
    );
    assert_eq!(
        repo.resolve_commit(&candidate).unwrap(),
        CommitResolution::NotPublished
    );
    let mut stale = repo.begin_transaction(&ns, None).unwrap();
    stale.stage_snapshot(&candidate).unwrap();
    publish(&repo, &candidate).unwrap();
    assert!(matches!(
        stale.commit(),
        Err(PersistenceError::GenerationConflict { .. })
    ));
    assert!(matches!(
        repo.begin_transaction(&ns, None),
        Err(PersistenceError::GenerationConflict { .. })
    ));
}
#[test]
fn ambiguous_commit_is_resolved_by_exact_immutable_candidate() {
    for fault in [TestFault::RejectCommit, TestFault::AfterLost] {
        let dir = parent();
        let repo = create(&dir.path().join("archive"));
        let candidate = snapshot(&repo, "A", 1, "candidate", vec![]);
        let rejected = matches!(fault, TestFault::RejectCommit);
        *repo.inner.fault.lock().unwrap() = Some(fault);
        assert!(matches!(
            publish(&repo, &candidate),
            Err(PersistenceError::CommitOutcomeUnknown { .. })
        ));
        // Remove the injected hook before subsequent read/transaction work.
        repo.lock()
            .unwrap()
            .commit_hook(None::<fn() -> bool>)
            .unwrap();
        assert_eq!(
            repo.resolve_commit(&candidate).unwrap(),
            if rejected {
                CommitResolution::NotPublished
            } else {
                CommitResolution::Published(CommitReceipt {
                    revision: SnapshotRevision::new(1),
                })
            }
        );
    }
}
#[test]
fn protection_cannot_be_bypassed_by_public_dto_or_same_label_wrong_key() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    let protected = row(repo.protector(), "A", 1, "A");
    let dto: PersistentRecordIdentity =
        serde_json::from_slice(&codec::encode(protected.identity()).unwrap()).unwrap();
    assert_eq!(&dto, protected.identity());
    assert!(matches!(
        repo.lookup_identity(&namespace("A"), &dto),
        Err(PersistenceError::Protection(ProtectionError::Unattested))
    ));
    let other = IdentityProtector::preflight(Some("synthetic-key"), &Provider(0xbb), None).unwrap();
    let wrong = row(&other, "A", 1, "A");
    assert!(matches!(
        repo.lookup_identity(&namespace("A"), wrong.identity()),
        Err(PersistenceError::Protection(
            ProtectionError::InvalidAttestation
        ))
    ));
    let fake = StoredIdentity::new(
        protected.identity().clone(),
        protected.record_fingerprint().clone(),
    );
    let bad = snapshot(&repo, "A", 1, "bad", vec![fake]);
    assert!(matches!(
        publish(&repo, &bad),
        Err(PersistenceError::Protection(ProtectionError::Unattested))
    ));
    let bad =
        HistoricalSnapshot::new(SnapshotRevision::new(1), source("A", "raw"), vec![]).unwrap();
    assert!(matches!(
        publish(&repo, &bad),
        Err(PersistenceError::Protection(_))
    ));
    let good = snapshot(&repo, "A", 1, "good", vec![protected]);
    publish(&repo, &good).unwrap();
    assert_eq!(
        repo.protector().protect_submission(good.source()).unwrap(),
        *good.source()
    );
    drop(repo);
    assert!(matches!(
        SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xbb)),
        Err(PersistenceError::Protection(ProtectionError::KeyMismatch))
    ));
    assert!(matches!(
        SQLitePersistenceAdapter::open(&root, None, &Provider(0xaa)),
        Err(PersistenceError::Protection(ProtectionError::MissingKey))
    ));
    let bytes = fs::read(root.join("lintra.db")).unwrap();
    for forbidden in [
        b"00000001A  ".as_slice(),
        b"SYNTHETIC-RAW-SUBMISSION-MARKER".as_slice(),
        &[0xaa; 64],
    ] {
        assert!(!bytes.windows(forbidden.len()).any(|v| v == forbidden));
    }
}
#[test]
fn unknown_unsupported_corrupt_and_uninitialized_are_distinct_without_reinitialization() {
    let dir = parent();
    let root = dir.path().join("archive");
    assert!(matches!(
        SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa)),
        Err(PersistenceError::StorageUninitialized)
    ));
    let repo = create(&root);
    drop(repo);
    let file = root.join("lintra.db");
    let original = fs::read(&file).unwrap();
    assert!(matches!(
        SQLitePersistenceAdapter::create(&root, Some("synthetic-key"), &Provider(0xaa)),
        Err(PersistenceError::StorageAlreadyExists)
    ));
    for (offset, value, expected) in [
        (
            60,
            99,
            PersistenceError::UnsupportedStorageVersion { found: 99 },
        ),
        (68, 7, PersistenceError::UnrecognizedStorage),
    ] {
        let mut bytes = original.clone();
        bytes[offset..offset + 4].copy_from_slice(&(value as u32).to_be_bytes());
        fs::write(&file, &bytes).unwrap();
        assert_eq!(
            SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa))
                .unwrap_err(),
            expected
        );
        assert_eq!(fs::read(&file).unwrap(), bytes);
    }
    fs::write(&file, b"damaged archive").unwrap();
    assert_eq!(
        SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa)).unwrap_err(),
        PersistenceError::CorruptStorage
    );
    fs::write(&file, []).unwrap();
    assert_eq!(
        SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa)).unwrap_err(),
        PersistenceError::StorageUninitialized
    );
    fs::write(&file, &original).unwrap();
    let repo = open(&root);
    repo.lock()
        .unwrap()
        .execute("UPDATE storage_meta SET audit=x'00'", [])
        .unwrap();
    drop(repo);
    assert_eq!(
        SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa)).unwrap_err(),
        PersistenceError::CorruptStorage
    );
}
#[test]
fn tampered_record_or_source_is_rejected_instead_of_returning_unverified_domain_values() {
    for table in ["records", "snapshots"] {
        let dir = parent();
        let repo = create(&dir.path().join("archive"));
        let row = row(repo.protector(), "A", 1, "A");
        publish(&repo, &snapshot(&repo, "A", 1, "one", vec![row.clone()])).unwrap();
        if table == "records" {
            repo.lock()
                .unwrap()
                .execute("UPDATE records SET record_proof=zeroblob(32)", [])
                .unwrap();
            assert_eq!(
                repo.lookup_identity(&namespace("A"), row.identity())
                    .unwrap_err(),
                PersistenceError::CorruptStorage
            );
        } else {
            repo.lock()
                .unwrap()
                .execute("UPDATE snapshots SET proof=zeroblob(32)", [])
                .unwrap();
            assert_eq!(
                repo.load_submission(&namespace("A"), "one").unwrap_err(),
                PersistenceError::CorruptStorage
            );
        }
    }
}
#[test]
fn unsafe_paths_permissions_and_foreign_sidecars_fail_closed() {
    let dir = parent();
    assert!(matches!(
        SQLitePersistenceAdapter::create(
            Path::new("relative/archive"),
            Some("synthetic-key"),
            &Provider(0xaa)
        ),
        Err(PersistenceError::UnsafeStorageLocation)
    ));
    let root = dir.path().join("archive");
    let repo = create(&root);
    drop(repo);
    assert!(matches!(
        SQLitePersistenceAdapter::open(
            &root.join("../archive"),
            Some("synthetic-key"),
            &Provider(0xaa)
        ),
        Err(PersistenceError::UnsafeStorageLocation)
    ));
    fs::write(root.join("lintra.db-wal"), b"foreign").unwrap();
    assert!(matches!(
        SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa)),
        Err(PersistenceError::UnsafeStorageLocation)
    ));
    fs::remove_file(root.join("lintra.db-wal")).unwrap();
    #[cfg(windows)]
    {
        // Native MSVC runner already grants symlink creation for the existing
        // reference-filesystem suite; this exercises the SQLite boundary itself.
        let alias = dir.path().join("alias");
        std::os::windows::fs::symlink_dir(&root, &alias).unwrap();
        assert!(matches!(
            SQLitePersistenceAdapter::open(&alias, Some("synthetic-key"), &Provider(0xaa)),
            Err(PersistenceError::UnsafeStorageLocation)
        ));
        let backup = dir.path().join("original-db");
        fs::rename(root.join("lintra.db"), &backup).unwrap();
        std::os::windows::fs::symlink_file(&backup, root.join("lintra.db")).unwrap();
        assert!(matches!(
            SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa)),
            Err(PersistenceError::UnsafeStorageLocation)
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        assert_eq!(
            fs::metadata(&root).unwrap().permissions().mode() & 0o777,
            0o700
        );
        assert_eq!(
            fs::metadata(root.join("lintra.db"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        let link = dir.path().join("alias");
        symlink(&root, &link).unwrap();
        assert!(matches!(
            SQLitePersistenceAdapter::open(&link, Some("synthetic-key"), &Provider(0xaa)),
            Err(PersistenceError::UnsafeStorageLocation)
        ));
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(
            SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa)),
            Err(PersistenceError::UnsafeStorageLocation)
        ));
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        let backup = dir.path().join("original-db");
        fs::rename(root.join("lintra.db"), &backup).unwrap();
        symlink(&backup, root.join("lintra.db")).unwrap();
        assert!(matches!(
            SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa)),
            Err(PersistenceError::UnsafeStorageLocation)
        ));
        fs::remove_file(root.join("lintra.db")).unwrap();
        fs::hard_link(&backup, root.join("lintra.db")).unwrap();
        assert!(matches!(
            SQLitePersistenceAdapter::open(&root, Some("synthetic-key"), &Provider(0xaa)),
            Err(PersistenceError::UnsafeStorageLocation)
        ));
    }
}
/// A failed assertion must not leave a paused child running. Even after an
/// explicit kill/wait, the cached exit status prevents another kill request.
struct OwnedChild(Child);
impl Drop for OwnedChild {
    fn drop(&mut self) {
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}
fn child(root: &Path, mode: &str, barrier: Option<&Path>) -> OwnedChild {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "persistence::sqlite::tests::process_worker",
            "--ignored",
            "--nocapture",
        ])
        .env("LINTRA_SQLITE_TEST_ROOT", root)
        .env("LINTRA_SQLITE_TEST_MODE", mode);
    if let Some(barrier) = barrier {
        command.env("LINTRA_SQLITE_TEST_BARRIER", barrier);
    }
    OwnedChild(command.spawn().unwrap())
}
fn wait_at_barrier(mode: &str) {
    let barrier = PathBuf::from(std::env::var_os("LINTRA_SQLITE_TEST_BARRIER").unwrap());
    fs::write(barrier.join(format!("{mode}.ready")), []).unwrap();
    let start = Instant::now();
    while !barrier.join("go").exists() {
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(10));
    }
}
#[test]
#[ignore = "subprocess helper invoked only with a synthetic archive by parent tests"]
fn process_worker() {
    let root = PathBuf::from(std::env::var_os("LINTRA_SQLITE_TEST_ROOT").unwrap());
    let mode = std::env::var("LINTRA_SQLITE_TEST_MODE").unwrap();
    let repo = open(&root);
    if mode == "restart" {
        let current = repo
            .load_current_snapshot(&namespace("A"))
            .unwrap()
            .unwrap();
        assert_eq!(current.revision(), SnapshotRevision::new(1));
        assert!(
            repo.lookup_identity(
                &namespace("A"),
                row(repo.protector(), "A", 1, "A").identity()
            )
            .unwrap()
            .is_some()
        );
        return;
    }
    let candidate = if mode.starts_with("history-") {
        history::candidate(&repo, 2, &mode)
    } else {
        snapshot(
            &repo,
            "A",
            2,
            &mode,
            vec![row(repo.protector(), "A", 2, "B")],
        )
    };
    let mut tx = repo
        .begin_transaction(&namespace("A"), Some(SnapshotRevision::new(1)))
        .unwrap();
    tx.stage_snapshot(&candidate).unwrap();
    match mode.as_str() {
        "during" | "history-during" => {
            *repo.inner.fault.lock().unwrap() = Some(TestFault::DuringExit)
        }
        "after" | "history-after" => *repo.inner.fault.lock().unwrap() = Some(TestFault::AfterExit),
        "write-pause" | "history-write-pause" => {
            *repo.inner.fault.lock().unwrap() = Some(TestFault::PauseBeforeCommit)
        }
        _ => wait_at_barrier(&mode),
    }
    match tx.commit() {
        Ok(_) => std::process::exit(0),
        Err(PersistenceError::StorageBusy | PersistenceError::GenerationConflict { .. }) => {
            std::process::exit(3)
        }
        Err(PersistenceError::CommitOutcomeUnknown { revision }) => {
            assert_eq!(revision, candidate.revision());
            // COMMIT can meet another process's read lock. The adapter keeps
            // its conservative unknown outcome; never relabel it as rollback.
            // Close the finished attempt and resolve its immutable candidate
            // through a fresh connection, without replaying any write.
            drop(repo);
            std::process::exit(resolve_finished_contender(&root, &candidate));
        }
        Err(e) => panic!("unexpected contender error: {e}"),
    }
}
#[test]
fn process_restart_and_abrupt_exit_inside_or_after_commit_recover_coherently() {
    for mode in ["during", "after"] {
        let dir = parent();
        let root = dir.path().join("archive");
        let repo = create(&root);
        let base = snapshot(
            &repo,
            "A",
            1,
            "one",
            vec![row(repo.protector(), "A", 1, "A")],
        );
        publish(&repo, &base).unwrap();
        drop(repo);
        assert!(child(&root, "restart", None).0.wait().unwrap().success());
        assert_eq!(
            child(&root, mode, None).0.wait().unwrap().code(),
            Some(if mode == "during" { 86 } else { 87 })
        );
        if mode == "during" {
            assert!(fs::metadata(root.join("lintra.db-journal")).unwrap().len() > 0);
        }
        let repo = open(&root);
        let current = repo
            .load_current_snapshot(&namespace("A"))
            .unwrap()
            .unwrap();
        assert_eq!(
            current.revision().value(),
            if mode == "during" { 1 } else { 2 }
        );
        assert_eq!(
            repo.load_snapshot(&namespace("A"), SnapshotRevision::new(1))
                .unwrap(),
            Some(base)
        );
        assert_eq!(
            repo.load_submission(&namespace("A"), mode)
                .unwrap()
                .is_some(),
            mode == "after"
        );
        assert_eq!(
            repo.lookup_identity(
                &namespace("A"),
                row(repo.protector(), "A", 2, "B").identity()
            )
            .unwrap()
            .is_some(),
            mode == "after"
        );
    }
}
#[test]
fn two_process_contenders_preserve_cas_and_resolved_retry_publishes_one_generation() {
    exercise_contenders(false);
    // A real SHARED lock forces both initial publications to fail, exercising
    // the zero-winner branch deterministically rather than relying on timing.
    exercise_contenders(true);
}
/// T-UR-076: whatever fails after the first worker started, a second spawn or
/// a deadline included, no worker outlives the test.
#[cfg(unix)]
#[test]
fn a_failure_after_the_first_contender_leaves_no_worker() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    publish(&repo, &snapshot(&repo, "A", 1, "one", vec![])).unwrap();
    drop(repo);
    let pid = std::cell::Cell::new(0);
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let a = child(&root, "a", Some(dir.path()));
        pid.set(a.0.id() as libc::pid_t);
        // SAFETY: signal 0 only asks whether the process exists.
        assert_eq!(unsafe { libc::kill(pid.get(), 0) }, 0);
        panic!("the second contender could not start");
    }));
    assert!(failed.is_err() && pid.get() > 0);
    // SAFETY: as above; a child still running or not waited for would exist.
    assert_eq!(unsafe { libc::kill(pid.get(), 0) }, -1);
}
fn exercise_contenders(hold_reader: bool) {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    publish(&repo, &snapshot(&repo, "A", 1, "one", vec![])).unwrap();
    drop(repo);
    let mut a = child(&root, "a", Some(dir.path()));
    let mut b = child(&root, "b", Some(dir.path()));
    let start = Instant::now();
    while !dir.path().join("a.ready").exists() || !dir.path().join("b.ready").exists() {
        assert!(
            start.elapsed() < Duration::from_secs(25),
            "contenders did not stage within deadline"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let reader = hold_reader.then(|| {
        let reader = Connection::open(root.join("lintra.db")).unwrap();
        reader.execute_batch("BEGIN").unwrap();
        reader
            .query_row("SELECT COUNT(*) FROM snapshots", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap();
        reader
    });
    fs::write(dir.path().join("go"), []).unwrap();
    let mut codes = [a.0.wait().unwrap().code(), b.0.wait().unwrap().code()];
    codes.sort();
    drop(reader);
    if hold_reader {
        assert_eq!(codes, [Some(3), Some(3)]);
    }
    // With a zero busy timeout, safety does not imply that one racing attempt
    // must make progress. A resolver's short read lock may prevent the other
    // contender's COMMIT too. Both attempts can legitimately be NotPublished.
    // Unknown outcomes have already been resolved by each worker; no write is
    // replayed while its publication status remains uncertain.
    assert!(
        codes == [Some(0), Some(3)] || codes == [Some(3), Some(3)],
        "unexpected contender outcomes: {codes:?}"
    );
    let repo = open(&root);
    if codes == [Some(3), Some(3)] {
        assert_eq!(
            repo.current_generation(&namespace("A")).unwrap(),
            Some(SnapshotRevision::new(1))
        );
        for id in ["a", "b"] {
            assert!(repo.load_submission(&namespace("A"), id).unwrap().is_none());
        }
        assert!(
            repo.load_snapshot(&namespace("A"), SnapshotRevision::new(2))
                .unwrap()
                .is_none()
        );
        // All child connections have closed, and absence was checked afresh.
        // This is a single explicit new transaction after resolution, not an
        // automatic retry added to the adapter or to the racing workers.
        let candidate = snapshot(&repo, "A", 2, "a", vec![row(repo.protector(), "A", 2, "B")]);
        publish(&repo, &candidate).unwrap();
    }
    assert_eq!(
        repo.load_current_snapshot(&namespace("A"))
            .unwrap()
            .unwrap()
            .revision(),
        SnapshotRevision::new(2)
    );
    let winners = ["a", "b"]
        .iter()
        .filter(|id| repo.load_submission(&namespace("A"), id).unwrap().is_some())
        .count();
    assert_eq!(winners, 1);
}

/// A writer commits when SQLite prepares the snapshot inventory read. This
/// places publication between the old implementation's two SELECTs without
/// sleeps or scheduling assumptions. One statement must observe one read view.
#[test]
fn audit_generation_read_is_coherent_across_concurrent_publication() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    use std::sync::atomic::{AtomicBool, Ordering};

    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    publish(&repo, &snapshot(&repo, "A", 1, "one", vec![])).unwrap();
    let writer = open(&root);
    let candidate = snapshot(&writer, "A", 2, "two", vec![]);
    let published = Arc::new(AtomicBool::new(false));
    let observed = Arc::clone(&published);
    repo.lock()
        .unwrap()
        .authorizer(Some(move |ctx: AuthContext<'_>| {
            if matches!(
                ctx.action,
                AuthAction::Read {
                    table_name: "snapshots",
                    ..
                }
            ) && !observed.swap(true, Ordering::SeqCst)
            {
                publish(&writer, &candidate).unwrap();
            }
            Authorization::Allow
        }))
        .unwrap();
    assert_eq!(
        repo.current_generation(&namespace("A")),
        Ok(Some(SnapshotRevision::new(2)))
    );
    assert!(published.load(Ordering::SeqCst));
}

/// Corruption after opening must not turn a known identity into absence.
/// Both repository lookup APIs owe the same fail-closed storage contract.
#[test]
fn audit_identity_lookup_rejects_dangling_latest() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let record = row(repo.protector(), "A", 1, "A");
    publish(&repo, &snapshot(&repo, "A", 1, "one", vec![record.clone()])).unwrap();
    repo.lock()
        .unwrap()
        .execute_batch("PRAGMA foreign_keys=OFF; DELETE FROM records;")
        .unwrap();
    assert_eq!(
        repo.lookup_identity(&namespace("A"), record.identity()),
        Err(PersistenceError::CorruptStorage)
    );
}
#[test]
fn query_plans_are_indexed_and_external_writer_contention_is_explicit() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    let record = row(repo.protector(), "A", 1, "A");
    publish(&repo, &snapshot(&repo, "A", 1, "one", vec![record.clone()])).unwrap();
    let ns = codec::encode(&namespace("A")).unwrap();
    let id = codec::encode(record.identity()).unwrap();
    let c = repo.lock().unwrap();
    let plans:Vec<String>=c.prepare("EXPLAIN QUERY PLAN SELECT r.payload FROM latest l JOIN records r ON r.ns=l.ns AND r.revision=l.revision AND r.ordinal=l.ordinal WHERE l.ns=?1 AND l.identity=?2").unwrap().query_map(params![ns,id],|r|r.get(3)).unwrap().collect::<Result<_,_>>().unwrap();
    assert!(
        plans
            .iter()
            .all(|p| p.contains("SEARCH") && !p.contains("SCAN")),
        "{plans:?}"
    );
    drop(c);
    let mut other = Connection::open(root.join("lintra.db")).unwrap();
    let tx = other
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let next = snapshot(&repo, "A", 2, "busy", vec![]);
    assert_eq!(
        publish(&repo, &next).unwrap_err(),
        PersistenceError::StorageBusy
    );
    drop(tx);
    publish(&repo, &next).unwrap();
}

#[test]
fn an_unfinished_transaction_view_cannot_be_mistaken_for_publication() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    repo.lock()
        .unwrap()
        .execute_batch("BEGIN IMMEDIATE")
        .unwrap();
    assert_eq!(
        repo.load_current_snapshot(&namespace("A")).unwrap_err(),
        PersistenceError::StorageUnavailable
    );
    drop(repo);
    assert!(
        open(&root)
            .load_current_snapshot(&namespace("A"))
            .unwrap()
            .is_none()
    );
}

mod history;
mod metadata;
mod qualification;

#[test]
fn protection_audit_is_loaded_from_an_empty_archive_without_silent_reinitialization() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let audit = repo.load_protection_audit().unwrap();
    repo.protector().verify_audit(&audit).unwrap();
    assert_eq!(repo.current_generation(&namespace("A")).unwrap(), None);
    let wrong = IdentityProtector::preflight(Some("synthetic-key"), &Provider(0xbb), None).unwrap();
    assert!(matches!(
        wrong.verify_audit(&audit),
        Err(ProtectionError::KeyMismatch)
    ));
    repo.lock()
        .unwrap()
        .execute("DELETE FROM storage_meta", [])
        .unwrap();
    assert!(matches!(
        repo.load_protection_audit(),
        Err(PersistenceError::CorruptStorage)
    ));
    let count: i64 = repo
        .lock()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM storage_meta", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn occurrence_query_uses_existing_indexes_and_rejects_incoherent_provenance() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let record = row(repo.protector(), "A", 1, "A");
    let mut value = serde_json::to_value(source("A", "occurrence")).unwrap();
    value["traces"][0]["presence"] = serde_json::json!({"kind":"present","record_count":1});
    value["traces"][0]["input_sha256"] = serde_json::to_value(Sha256Digest([1; 32])).unwrap();
    let raw: SourceSubmission = serde_json::from_value(value.clone()).unwrap();
    let protected = repo.protector().protect_submission(&raw).unwrap();
    let snapshot = HistoricalSnapshot::new(
        SnapshotRevision::new(1),
        protected.clone(),
        vec![record.clone()],
    )
    .unwrap();
    publish(&repo, &snapshot).unwrap();
    let occurrence = repo
        .lookup_identity_occurrence(&namespace("A"), record.identity())
        .unwrap()
        .unwrap();
    assert_eq!(occurrence.record(), &record);
    assert_eq!(occurrence.source(), &protected);
    assert_eq!(occurrence.revision(), SnapshotRevision::new(1));
    let earlier = |before| {
        repo.lookup_identity_occurrence_before(
            &namespace("A"),
            record.identity(),
            SnapshotRevision::new(before),
        )
        .unwrap()
    };
    assert_eq!(earlier(2), Some(occurrence.clone()));
    assert_eq!(earlier(1), None);
    // T-UR-074: a revision SQLite cannot hold is a bad argument.
    assert_eq!(earlier(i64::MAX as u64), Some(occurrence.clone()));
    for before in [i64::MAX as u64 + 1, u64::MAX] {
        assert_eq!(
            repo.lookup_identity_occurrence_before(
                &namespace("A"),
                record.identity(),
                SnapshotRevision::new(before),
            ),
            Err(PersistenceError::RevisionOverflow)
        );
    }
    let ns = codec::encode(&namespace("A")).unwrap();
    let id = codec::encode(record.identity()).unwrap();
    {
        let c = repo.lock().unwrap();
        let plans: Vec<String> = c
            .prepare(&format!("EXPLAIN QUERY PLAN {OCCURRENCE_SQL}"))
            .unwrap()
            .query_map(params![ns, id], |row| row.get(3))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(plans.len() >= 3, "{plans:?}");
        assert!(
            plans
                .iter()
                .all(|p| p.contains("SEARCH") && !p.contains("SCAN")),
            "{plans:?}"
        );
        // U-CAD-07: the earlier-occurrence walk seeks too, newest first.
        let plans: Vec<String> = c
            .prepare(&format!("EXPLAIN QUERY PLAN {OCCURRENCE_BEFORE_SQL}"))
            .unwrap()
            .query_map(params![ns, id, 2], |row| row.get(3))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert!(
            plans.len() >= 2
                && plans
                    .iter()
                    .all(|p| p.contains("SEARCH") && !p.contains("SCAN") && !p.contains("TEMP")),
            "{plans:?}"
        );
        // A valid MAC for another flow is still invalid provenance for this key.
        value["schema_key"]["flow_id"] = serde_json::json!("OTHER");
        let wrong = repo
            .protector()
            .protect_submission(&serde_json::from_value(value).unwrap())
            .unwrap();
        c.execute(
            "UPDATE snapshots SET source=?1,proof=?2",
            params![
                codec::encode(&wrong).unwrap(),
                wrong.protection_evidence.0.unwrap().as_slice()
            ],
        )
        .unwrap();
    }
    assert_eq!(
        repo.lookup_identity_occurrence(&namespace("A"), record.identity()),
        Err(PersistenceError::CorruptStorage)
    );
    {
        let c = repo.lock().unwrap();
        c.execute(
            "UPDATE snapshots SET source=?1,proof=?2",
            params![
                codec::encode(&protected).unwrap(),
                protected.protection_evidence.0.unwrap().as_slice()
            ],
        )
        .unwrap();
        // Simulate external corruption while this connection is open. A dangling
        // latest pointer must not become a successful absence through an INNER join.
        c.execute_batch("PRAGMA foreign_keys=OFF; DELETE FROM records;")
            .unwrap();
    }
    assert_eq!(
        repo.lookup_identity_occurrence(&namespace("A"), record.identity()),
        Err(PersistenceError::CorruptStorage)
    );
}

/// Test harness resolution only. Retrying read/open under a transient lock is
/// bounded; neither staging nor COMMIT is retried here. Parent assertions permit
/// at most one initial publication and require generation2 with one submission
/// after a possible explicit new transaction, only once absence is established.
fn resolve_finished_contender(root: &Path, candidate: &HistoricalSnapshot) -> i32 {
    let started = Instant::now();
    loop {
        let result = SQLitePersistenceAdapter::open(root, Some("synthetic-key"), &Provider(0xaa))
            .and_then(|repo| repo.resolve_commit(candidate));
        match result {
            Ok(CommitResolution::Published(receipt)) => {
                assert_eq!(receipt.revision, candidate.revision());
                return 0;
            }
            Ok(CommitResolution::NotPublished) => return 3,
            Ok(CommitResolution::ConflictingSubmission) => {
                panic!("contender candidate conflicts with published history")
            }
            Err(PersistenceError::StorageBusy) if started.elapsed() < Duration::from_secs(20) => {
                std::thread::sleep(Duration::from_millis(10))
            }
            Err(error) => panic!("contender resolution failed: {error}"),
        }
    }
}

/// SQLite removes rollback journals during completion/recovery. A failed
/// preflight must report this transient disappearance without ever accepting
/// an unchecked object or retrying a publication.
fn disappear_during_preflight(stage: security::FileCheckStage) {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    let journal = root.join("lintra.db-journal");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    drop(options.open(&journal).unwrap());
    let result = security::check_files_with_hook(&root, false, |path, current| {
        if path == journal && current == stage {
            fs::remove_file(path).unwrap();
        }
    });
    assert_eq!(result, Err(PersistenceError::StorageBusy));
    // A fresh preflight must still validate the ordinary DB and private root.
    security::check_files(&root, false).unwrap();
    assert_eq!(repo.settings().unwrap().format_version, FORMAT as u32);
}
#[test]
fn disappeared_journal_before_metadata_requires_a_fresh_preflight() {
    disappear_during_preflight(security::FileCheckStage::BeforeMetadata);
}
#[cfg(windows)]
#[test]
fn disappeared_journal_before_named_acl_requires_a_fresh_preflight() {
    disappear_during_preflight(security::FileCheckStage::BeforePrivacy);
}

#[test]
fn existing_journal_link_and_unexpected_names_remain_unsafe() {
    let dir = parent();
    let root = dir.path().join("archive");
    let _repo = create(&root);
    let journal = root.join("lintra.db-journal");
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.join("lintra.db"), &journal).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(root.join("lintra.db"), &journal)
        .expect("native Windows qualification permits fixture symlinks");
    assert_eq!(
        security::check_files(&root, false),
        Err(PersistenceError::UnsafeStorageLocation)
    );
    fs::remove_file(&journal).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::write(&journal, []).unwrap();
        fs::set_permissions(&journal, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(
            security::check_files(&root, false),
            Err(PersistenceError::UnsafeStorageLocation)
        );
        fs::remove_file(&journal).unwrap();
    }
    fs::write(root.join("unexpected.tmp"), []).unwrap();
    assert_eq!(
        security::check_files(&root, false),
        Err(PersistenceError::UnsafeStorageLocation)
    );
}

#[test]
fn busy_at_commit_is_unknown_until_a_fresh_connection_resolves_the_candidate() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    publish(&repo, &snapshot(&repo, "A", 1, "first", vec![])).unwrap();
    let candidate = snapshot(&repo, "A", 2, "contender", vec![]);
    // An explicit read transaction holds SHARED while the writer can still
    // acquire RESERVED. The conflict therefore occurs at publication, not BEGIN.
    let reader = Connection::open(root.join("lintra.db")).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    reader
        .query_row("SELECT COUNT(*) FROM snapshots", [], |row| {
            row.get::<_, i64>(0)
        })
        .unwrap();
    assert_eq!(
        publish(&repo, &candidate).unwrap_err(),
        PersistenceError::CommitOutcomeUnknown {
            revision: candidate.revision()
        }
    );
    drop(repo);
    reader.execute_batch("ROLLBACK").unwrap();
    drop(reader);
    assert_eq!(resolve_finished_contender(&root, &candidate), 3);
    let repo = open(&root);
    assert_eq!(
        repo.current_generation(&namespace("A")).unwrap(),
        Some(SnapshotRevision::new(1))
    );
    // A new, explicit write is permitted only after NotPublished was established.
    publish(&repo, &candidate).unwrap();
    drop(repo);
    assert_eq!(resolve_finished_contender(&root, &candidate), 0);
}

/// U-OPS-06 BACKUP-B: a backup is a consistent copy (never the uncommitted
/// work of a concurrent writer), private, reopened with the key and equal to
/// the archive; it never goes over an existing folder.
#[test]
fn a_backup_is_consistent_private_verified_and_never_overwritten() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    let first = snapshot(
        &repo,
        "A",
        1,
        "backup-one",
        vec![row(repo.protector(), "A", 1, "A")],
    );
    publish(&repo, &first).unwrap();
    // Another connection is writing, not yet committed: the backup reads the
    // committed state, as SQLite readers do, and is not blocked by it.
    let mut writer = Connection::open(root.join("lintra.db")).unwrap();
    let pending = writer
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    pending
        .execute("INSERT INTO namespaces VALUES(x'00',1)", [])
        .unwrap();
    let copy = dir.path().join("backup");
    let proof = backup(&repo, &copy);
    assert_eq!(proof.format_version(), 3);
    assert_eq!(
        format!("{proof:?}"),
        "VerifiedBackup { format_version: 3, .. }"
    );
    drop(pending);
    drop(writer);
    let restored = open(&copy);
    assert_eq!(
        restored.load_current_snapshot(&namespace("A")).unwrap(),
        Some(first)
    );
    let namespaces: i64 = restored
        .lock()
        .unwrap()
        .query_row("SELECT count(*) FROM namespaces", [], |r| r.get(0))
        .unwrap();
    assert_eq!(namespaces, 1);
    assert_eq!(fs::read_dir(&copy).unwrap().count(), 1);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o7777;
        assert_eq!(mode(&copy), 0o700);
        assert_eq!(mode(&copy.join("lintra.db")), 0o600);
    }
    drop(restored);
    // Never over an existing folder, even an empty one: both are left as found.
    let before = fs::read(copy.join("lintra.db")).unwrap();
    assert_eq!(
        repo.backup(&copy, Some("synthetic-key"), &Provider(0xaa))
            .unwrap_err(),
        PersistenceError::StorageAlreadyExists
    );
    assert_eq!(fs::read(copy.join("lintra.db")).unwrap(), before);
    let empty = dir.path().join("empty");
    fs::create_dir(&empty).unwrap();
    assert_eq!(
        repo.backup(&empty, Some("synthetic-key"), &Provider(0xaa))
            .unwrap_err(),
        PersistenceError::StorageAlreadyExists
    );
    assert!(empty.exists());
    assert_eq!(
        repo.backup(
            Path::new("relative/backup"),
            Some("synthetic-key"),
            &Provider(0xaa)
        )
        .unwrap_err(),
        PersistenceError::UnsafeStorageLocation
    );
}

/// BACKUP-B: a copy that does not reopen with the given key is unverified;
/// it is removed and the archive is untouched. No proof, no upgrade.
#[test]
fn an_unverified_backup_is_removed_and_leaves_the_archive_as_it_was() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    publish(
        &repo,
        &snapshot(
            &repo,
            "A",
            1,
            "backup-one",
            vec![row(repo.protector(), "A", 1, "A")],
        ),
    )
    .unwrap();
    let before = fs::read(root.join("lintra.db")).unwrap();
    let copy = dir.path().join("backup");
    assert_eq!(
        repo.backup(&copy, Some("synthetic-key"), &Provider(0xbb))
            .unwrap_err(),
        PersistenceError::BackupUnverified
    );
    assert!(!copy.exists());
    assert_eq!(fs::read(root.join("lintra.db")).unwrap(), before);
    // A copy that reopens but differs from the archive is unverified too.
    *repo.inner.fault.lock().unwrap() = Some(TestFault::TamperBackup);
    assert_eq!(
        repo.backup(&copy, Some("synthetic-key"), &Provider(0xaa))
            .unwrap_err(),
        PersistenceError::BackupUnverified
    );
    assert!(!copy.exists());
    assert_eq!(fs::read(root.join("lintra.db")).unwrap(), before);
    backup(&repo, &copy);
}

/// U-OPS-06 R1-01: a destination another request takes after this one's
/// checks is a conflict; the losing request removes nothing, and the winning
/// backup stays complete and verified.
#[test]
fn a_backup_never_removes_a_destination_another_request_took() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    publish(
        &repo,
        &snapshot(
            &repo,
            "A",
            1,
            "backup-one",
            vec![row(repo.protector(), "A", 1, "A")],
        ),
    )
    .unwrap();
    let other = open(&root);
    let copy = dir.path().join("backup");
    let winner = std::rc::Rc::new(std::cell::RefCell::new(None));
    let (slot, target) = (winner.clone(), copy.clone());
    // The other instance completes its backup between this request's checks
    // and its creation of the folder.
    security::BEFORE_CREATE.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(move || {
            *slot.borrow_mut() =
                Some(other.backup(&target, Some("synthetic-key"), &Provider(0xaa)));
        }))
    });
    assert_eq!(
        repo.backup(&copy, Some("synthetic-key"), &Provider(0xaa))
            .unwrap_err(),
        PersistenceError::StorageAlreadyExists
    );
    let proof = winner.borrow_mut().take().unwrap().unwrap();
    assert_eq!(proof.format_version(), 3);
    assert_eq!(fs::read_dir(&copy).unwrap().count(), 1);
    open(&copy);
    // Without the hook, requests racing from two threads: one wins, every
    // other is a conflict, and the winner's copy is never removed.
    for round in 0..20 {
        let copy = dir.path().join(format!("race-{round}"));
        let outcomes = std::thread::scope(|scope| {
            let racers: Vec<_> = [&repo, &open(&root)]
                .into_iter()
                .map(|adapter| {
                    let copy = &copy;
                    let adapter = adapter.clone();
                    scope
                        .spawn(move || adapter.backup(copy, Some("synthetic-key"), &Provider(0xaa)))
                })
                .collect();
            racers
                .into_iter()
                .map(|r| r.join().unwrap())
                .collect::<Vec<_>>()
        });
        let won = outcomes.iter().filter(|o| o.is_ok()).count();
        assert!(won <= 1, "round {round}");
        assert!(
            outcomes.iter().all(|o| matches!(
                o,
                Ok(_) | Err(PersistenceError::StorageAlreadyExists | PersistenceError::StorageBusy)
            )),
            "round {round}: {outcomes:?}"
        );
        if won == 1 {
            open(&copy);
        } else {
            assert!(!copy.exists(), "round {round}");
        }
    }
}

/// U-OPS-08 (R2-01 of U-OPS-06): a folder a backup reserved and its checks
/// then refused (an unsupported filesystem, say) is removed while empty; one
/// something else has written into is left alone.
#[test]
fn a_reserved_folder_its_checks_refuse_is_removed_unless_written() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let copy = dir.path().join("backup");
    security::AFTER_CREATE.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(|| {
            Err(PersistenceError::UnsupportedStorageFilesystem)
        }))
    });
    assert_eq!(
        repo.backup(&copy, Some("synthetic-key"), &Provider(0xaa))
            .unwrap_err(),
        PersistenceError::UnsupportedStorageFilesystem
    );
    assert!(!copy.exists());
    let target = copy.clone();
    security::AFTER_CREATE.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(move || {
            fs::write(target.join("other"), b"not this request's").unwrap();
            Err(PersistenceError::UnsupportedStorageFilesystem)
        }))
    });
    assert_eq!(
        repo.backup(&copy, Some("synthetic-key"), &Provider(0xaa))
            .unwrap_err(),
        PersistenceError::UnsupportedStorageFilesystem
    );
    assert_eq!(fs::read(copy.join("other")).unwrap(), b"not this request's");
    // The name is free again after the first refusal: a backup now works.
    fs::remove_file(copy.join("other")).unwrap();
    fs::remove_dir(&copy).unwrap();
    backup(&repo, &copy);
}

/// U-OPS-06 R1-02: a backup inside the archive's own root would leave the
/// archive unopenable; it is refused before anything is created.
#[test]
fn a_backup_inside_the_archive_root_is_refused_and_the_archive_still_opens() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    let first = snapshot(
        &repo,
        "A",
        1,
        "backup-one",
        vec![row(repo.protector(), "A", 1, "A")],
    );
    publish(&repo, &first).unwrap();
    for inside in [root.join("my-backup"), root.join("nested").join("backup")] {
        assert!(matches!(
            repo.backup(&inside, Some("synthetic-key"), &Provider(0xaa)),
            Err(PersistenceError::UnsafeStorageLocation | PersistenceError::StorageUninitialized)
        ));
        let mut names: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        names.sort();
        assert_eq!(names, ["lintra.db"]);
    }
    assert_eq!(
        repo.backup(
            &root.join("my-backup"),
            Some("synthetic-key"),
            &Provider(0xaa)
        )
        .unwrap_err(),
        PersistenceError::UnsafeStorageLocation
    );
    drop(repo);
    assert_eq!(
        open(&root).load_current_snapshot(&namespace("A")).unwrap(),
        Some(first)
    );
    // Next to the archive, not inside it, is fine.
    let repo = open(&root);
    backup(&repo, &dir.path().join("archive-backup"));
}

/// BACKUP-B: the irreversible v1 -> v2 upgrade runs only against a verified
/// backup of the exact current content; otherwise it stops with nothing
/// written.
#[test]
fn an_upgrade_needs_a_backup_of_the_current_content() {
    let dir = parent();
    let legacy = |name: &str| {
        let root = dir.path().join(name);
        let repo = create(&root);
        repo.lock()
            .unwrap()
            .pragma_update(None, "user_version", 1)
            .unwrap();
        repo
    };
    let repo = legacy("archive");
    let other = legacy("other");
    publish(
        &other,
        &snapshot(
            &other,
            "B",
            1,
            "other-one",
            vec![row(other.protector(), "B", 1, "B")],
        ),
    )
    .unwrap();
    // A backup of different content proves nothing about this archive.
    let foreign = backup(&other, &dir.path().join("other-backup"));
    assert_eq!(
        repo.upgrade_storage_v1_to_v2(&foreign).unwrap_err(),
        PersistenceError::BackupRequired
    );
    assert_eq!(repo.settings().unwrap().format_version, 1);
    // A backup taken before a later write is stale.
    let stale = backup(&repo, &dir.path().join("stale"));
    assert_eq!(stale.format_version(), 1);
    repo.lock()
        .unwrap()
        .execute("INSERT INTO namespaces VALUES(x'00',1)", [])
        .unwrap();
    assert_eq!(
        repo.upgrade_storage_v1_to_v2(&stale).unwrap_err(),
        PersistenceError::BackupRequired
    );
    assert_eq!(repo.settings().unwrap().format_version, 1);
    let fresh = backup(&repo, &dir.path().join("fresh"));
    repo.upgrade_storage_v1_to_v2(&fresh).unwrap();
    assert_eq!(repo.settings().unwrap().format_version, 2);
    // The backup keeps the format it was taken at.
    assert_eq!(
        open(&dir.path().join("fresh"))
            .settings()
            .unwrap()
            .format_version,
        1
    );
}

/// U-OPS-03 R1-01: the container of private directories is refused, and left
/// as found, when it is a link, owned by someone else or modifiable by
/// another account; reading and listing by others is accepted.
#[test]
fn a_container_other_accounts_may_modify_is_refused_and_left_as_found() {
    let dir = parent();
    let container = dir.path().join("container");
    assert_eq!(
        PrivateDirectory::verify_container(&container).unwrap_err(),
        PersistenceError::StorageUninitialized
    );
    // Made by the core: private, as an account profile would be.
    drop(PrivateDirectory::provision(&container).unwrap());
    PrivateDirectory::verify_container(&container).unwrap();
    let file = dir.path().join("file");
    fs::write(&file, b"synthetic").unwrap();
    assert_eq!(
        PrivateDirectory::verify_container(&file).unwrap_err(),
        PersistenceError::UnsafeStorageLocation
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let mode = || fs::metadata(&container).unwrap().permissions().mode() & 0o7777;
        for widened in [0o770, 0o707, 0o1777] {
            fs::set_permissions(&container, fs::Permissions::from_mode(widened)).unwrap();
            assert_eq!(
                PrivateDirectory::verify_container(&container).unwrap_err(),
                PersistenceError::UnsafeStorageLocation
            );
            assert_eq!(mode(), widened);
        }
        fs::set_permissions(&container, fs::Permissions::from_mode(0o755)).unwrap();
        PrivateDirectory::verify_container(&container).unwrap();
        let alias = dir.path().join("alias");
        symlink(&container, &alias).unwrap();
        assert_eq!(
            PrivateDirectory::verify_container(&alias).unwrap_err(),
            PersistenceError::UnsafeStorageLocation
        );
    }
    #[cfg(windows)]
    {
        let icacls = |args: &[&str]| {
            let out = std::process::Command::new("icacls")
                .arg(&container)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success());
            out.stdout
        };
        // The local Users group may add, delete and rename children.
        icacls(&["/grant", "*S-1-5-32-545:(M)"]);
        let widened = icacls(&[]);
        assert_eq!(
            PrivateDirectory::verify_container(&container).unwrap_err(),
            PersistenceError::UnsafeStorageLocation
        );
        assert_eq!(icacls(&[]), widened);
        // Deleting children alone is enough to replace one.
        icacls(&["/remove:g", "*S-1-5-32-545"]);
        icacls(&["/grant", "*S-1-5-32-545:(DC)"]);
        assert_eq!(
            PrivateDirectory::verify_container(&container).unwrap_err(),
            PersistenceError::UnsafeStorageLocation
        );
        // Read, list and traverse only: accepted.
        icacls(&["/remove:g", "*S-1-5-32-545"]);
        icacls(&["/grant", "*S-1-5-32-545:(RX)"]);
        PrivateDirectory::verify_container(&container).unwrap();
        let alias = dir.path().join("alias");
        std::os::windows::fs::symlink_dir(&container, &alias).unwrap();
        assert_eq!(
            PrivateDirectory::verify_container(&alias).unwrap_err(),
            PersistenceError::UnsafeStorageLocation
        );
    }
}

/// U-OPS-03: the per-account directory applies the archive root boundary,
/// creates owner-only and reopens without repair.
#[test]
fn private_directory_is_created_private_reopened_and_never_repaired() {
    let dir = parent();
    assert_eq!(
        PrivateDirectory::provision(Path::new("relative/spool")).unwrap_err(),
        PersistenceError::UnsafeStorageLocation
    );
    assert_eq!(
        PrivateDirectory::provision(&dir.path().join("missing/spool")).unwrap_err(),
        PersistenceError::StorageUninitialized
    );
    let path = dir.path().join("spool");
    let first = PrivateDirectory::provision(&path).unwrap();
    assert_eq!(first.path(), path);
    // Contents are the caller's: an existing private directory is reused.
    fs::write(path.join("left-by-a-crash"), b"synthetic").unwrap();
    drop(first);
    PrivateDirectory::provision(&path).unwrap();
    assert_eq!(
        format!("{:?}", PrivateDirectory::provision(&path).unwrap()),
        "PrivateDirectory"
    );
    // A regular file is not a directory to provision.
    let file = dir.path().join("file");
    fs::write(&file, b"synthetic").unwrap();
    assert_eq!(
        PrivateDirectory::provision(&file).unwrap_err(),
        PersistenceError::UnsafeStorageLocation
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o7777,
            0o700
        );
        // Widened by someone else: refused, and the mode is left as found.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(
            PrivateDirectory::provision(&path).unwrap_err(),
            PersistenceError::UnsafeStorageLocation
        );
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o7777,
            0o755
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        // A link, as the last component or on the way, is never followed.
        let alias = dir.path().join("alias");
        symlink(&path, &alias).unwrap();
        assert_eq!(
            PrivateDirectory::provision(&alias).unwrap_err(),
            PersistenceError::UnsafeStorageLocation
        );
        assert_eq!(
            PrivateDirectory::provision(&alias.join("inner")).unwrap_err(),
            PersistenceError::UnsafeStorageLocation
        );
        // A parent other accounts may write to (no sticky bit) could swap the
        // directory: refused before anything is created.
        let shared = dir.path().join("shared");
        fs::create_dir(&shared).unwrap();
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(
            PrivateDirectory::provision(&shared.join("spool")).unwrap_err(),
            PersistenceError::UnsafeStorageLocation
        );
        assert!(!shared.join("spool").exists());
    }
    #[cfg(windows)]
    {
        let alias = dir.path().join("alias");
        std::os::windows::fs::symlink_dir(&path, &alias).unwrap();
        assert_eq!(
            PrivateDirectory::provision(&alias).unwrap_err(),
            PersistenceError::UnsafeStorageLocation
        );
    }
}

/// Runs `last` when a root is checked for the time after the next `checks`.
fn at_root_check(checks: u8, last: security::Check) {
    security::AFTER_CREATE.with(|hook| {
        *hook.borrow_mut() = Some(if checks == 0 {
            last
        } else {
            Box::new(move || {
                at_root_check(checks - 1, last);
                Ok(())
            })
        })
    });
}

/// T-UR-064: an archive created in the folder a backup or a restore has just
/// reserved is another request's. The loser reports the conflict and leaves
/// its committed history alone.
#[test]
fn a_losing_backup_or_restore_keeps_the_archive_created_in_its_folder() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    publish(&repo, &snapshot(&repo, "A", 1, "one", vec![])).unwrap();
    drop(repo);
    for restore in [false, true] {
        let copy = dir.path().join(format!("copy-{restore}"));
        let target = copy.clone();
        // The source archive is checked first, then the reserved folder.
        at_root_check(
            1,
            Box::new(move || {
                let other = create(&target);
                publish(&other, &snapshot(&other, "A", 1, "theirs", vec![])).unwrap();
                Ok(())
            }),
        );
        let (key, provider) = (Some("synthetic-key"), &Provider(0xaa));
        let refused = if restore {
            SQLitePersistenceAdapter::restore(&root, &copy, key, provider).unwrap_err()
        } else {
            open(&root).backup(&copy, key, provider).unwrap_err()
        };
        assert_eq!(refused, PersistenceError::StorageAlreadyExists);
        let theirs = open(&copy);
        assert_eq!(theirs.verify_history().unwrap().revisions, 1);
        assert!(
            theirs
                .load_submission(&namespace("A"), "theirs")
                .unwrap()
                .is_some()
        );
    }
}

/// T-UR-064: a restore that fails after its copy was written removes it only
/// while it is still that copy, not once another instance has committed to it.
#[test]
fn a_failed_restore_keeps_a_copy_another_instance_has_committed_to() {
    for theirs in [false, true] {
        let dir = parent();
        let root = dir.path().join("archive");
        let repo = create(&root);
        publish(&repo, &snapshot(&repo, "A", 1, "one", vec![])).unwrap();
        drop(repo);
        let copy = dir.path().join("restored");
        let target = copy.clone();
        // Roots checked before the restore opens its copy: the source, the
        // new folder and the copy, reopened by the backup.
        at_root_check(
            3,
            Box::new(move || {
                if theirs {
                    let other = open(&target);
                    publish(&other, &snapshot(&other, "A", 2, "theirs", vec![])).unwrap();
                }
                Err(PersistenceError::UnsupportedStorageFilesystem)
            }),
        );
        assert_eq!(
            SQLitePersistenceAdapter::restore(&root, &copy, Some("synthetic-key"), &Provider(0xaa))
                .unwrap_err(),
            PersistenceError::UnsupportedStorageFilesystem
        );
        assert_eq!(copy.exists(), theirs);
        if theirs {
            assert_eq!(open(&copy).verify_history().unwrap().revisions, 2);
        }
    }
}

/// T-UR-065: POSIX drops every lock a process holds on a file when it closes
/// any descriptor of it. Opening and dropping other adapters while a write is
/// in progress must still keep another process's writer out.
#[test]
fn other_adapters_of_the_process_never_release_a_writer_lock() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    publish(&repo, &snapshot(&repo, "A", 1, "one", vec![])).unwrap();
    let already_open = open(&root);
    let contender = |mode: &str, during: &mut dyn FnMut()| {
        let _ = fs::remove_file(dir.path().join("go"));
        let mut child = child(&root, mode, Some(dir.path()));
        let start = Instant::now();
        while !dir.path().join(format!("{mode}.ready")).exists() {
            if start.elapsed() > Duration::from_secs(25) {
                let _ = child.0.kill();
                panic!("{mode} did not stage within deadline");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        during();
        fs::write(dir.path().join("go"), []).unwrap();
        child.0.wait().unwrap().code()
    };
    let writer = repo.lock().unwrap();
    let mut already_open = Some(already_open);
    assert_eq!(
        contender("a", &mut || {
            writer.execute_batch("BEGIN IMMEDIATE").unwrap();
            drop(open(&root));
            already_open.take();
        }),
        Some(3),
        "the other process must find the archive busy"
    );
    writer.execute_batch("ROLLBACK").unwrap();
    assert_eq!(contender("b", &mut || {}), Some(0));
    drop(writer);
    assert_eq!(
        repo.current_generation(&namespace("A")).unwrap(),
        Some(SnapshotRevision::new(2))
    );
}

/// T-UR-052: a row `latest` lost, or one left on an older revision, is
/// corruption for every lookup, never an absence or an older provenance.
#[test]
fn lookups_do_not_trust_a_latest_index_the_records_contradict() {
    for mutation in ["DELETE FROM latest", "UPDATE latest SET revision=1"] {
        let dir = parent();
        let repo = create(&dir.path().join("archive"));
        let (ns, p) = (namespace("A"), repo.protector());
        let (first, second) = (row(p, "A", 1, "A"), row(p, "A", 1, "C"));
        for (revision, id, record) in [(1, "one", &first), (2, "two", &second)] {
            publish(
                &repo,
                &snapshot(&repo, "A", revision, id, vec![record.clone()]),
            )
            .unwrap();
        }
        let newest = repo
            .lookup_identity_occurrence(&ns, first.identity())
            .unwrap()
            .unwrap();
        assert_eq!(newest.revision(), SnapshotRevision::new(2));
        assert_eq!(newest.record(), &second);
        let never = row(p, "A", 9, "A");
        assert_eq!(repo.lookup_identity(&ns, never.identity()), Ok(None));
        repo.lock().unwrap().execute_batch(mutation).unwrap();
        assert_eq!(
            repo.lookup_identity(&ns, first.identity()),
            Err(PersistenceError::CorruptStorage),
            "{mutation}"
        );
        assert_eq!(
            repo.lookup_identity_occurrence(&ns, first.identity()).err(),
            Some(PersistenceError::CorruptStorage),
            "{mutation}"
        );
        assert_eq!(repo.lookup_identity(&ns, never.identity()), Ok(None));
    }
}

/// T-UR-075: a copy the system does not let go of is reported as still there.
#[cfg(unix)]
#[test]
fn a_copy_that_cannot_be_removed_is_not_reported_as_removed() {
    use std::os::unix::fs::PermissionsExt;
    // Answers with another key once the folder can no longer change.
    struct Locking(PathBuf);
    impl PersistenceKeyProvider for Locking {
        fn resolve(&self, _: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
            fs::set_permissions(&self.0, fs::Permissions::from_mode(0o500)).unwrap();
            Ok(Arc::new(PersistenceKey::new(vec![0xbb; 64])?))
        }
    }
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let copy = dir.path().join("backup");
    let error = repo
        .backup(&copy, Some("synthetic-key"), &Locking(copy.clone()))
        .unwrap_err();
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(
        error,
        PersistenceError::CopyNotRemoved {
            cause: Box::new(PersistenceError::BackupUnverified)
        }
    );
    assert!(copy.join("lintra.db").exists());
}

/// Run `act` when `repo` prepares a query matching `read`, until it says done.
fn during(
    repo: &SQLitePersistenceAdapter,
    read: impl Fn(&rusqlite::hooks::AuthAction<'_>) -> bool + Send + 'static,
    mut act: impl FnMut() -> bool + Send + 'static,
) {
    let mut done = false;
    repo.lock()
        .unwrap()
        .authorizer(Some(move |ctx: rusqlite::hooks::AuthContext<'_>| {
            done = done || (read(&ctx.action) && act());
            rusqlite::hooks::Authorization::Allow
        }))
        .unwrap();
}
fn reads(
    table: &'static str,
    column: &'static str,
) -> impl Fn(&rusqlite::hooks::AuthAction<'_>) -> bool + Send + 'static {
    move |action| {
        matches!(action, rusqlite::hooks::AuthAction::Read { table_name, column_name }
            if *table_name == table && *column_name == column)
    }
}

/// T-UR-070: a sound archive another process holds between two reads is busy.
/// Only what the archive itself lacks is corruption.
#[test]
fn contention_between_two_reads_is_busy_and_a_missing_row_is_corrupt() {
    type Load = fn(&SQLitePersistenceAdapter) -> Result<(), PersistenceError>;
    let load: [(&str, &str, Load); 3] = [
        ("snapshots", "record_count", |repo| {
            repo.load_current_snapshot(&namespace("A")).map(drop)
        }),
        ("snapshot_manifests", "payload", |repo| {
            repo.load_history_facts(&namespace("A"), SnapshotRevision::new(1))
                .map(drop)
        }),
        ("snapshot_manifests", "payload", |repo| {
            repo.load_snapshot(&namespace("A"), SnapshotRevision::new(1))
                .map(drop)
        }),
    ];
    for (table, column, load) in load {
        let dir = parent();
        let root = dir.path().join("archive");
        let repo = create(&root);
        publish(&repo, &snapshot(&repo, "A", 1, "one", vec![])).unwrap();
        let other = Arc::new(Mutex::new(
            Connection::open(root.join("lintra.db")).unwrap(),
        ));
        let holder = other.clone();
        during(&repo, reads(table, column), move || {
            holder
                .lock()
                .unwrap()
                .execute_batch("BEGIN EXCLUSIVE")
                .unwrap();
            true
        });
        assert_eq!(load(&repo), Err(PersistenceError::StorageBusy), "{table}");
        other.lock().unwrap().execute_batch("COMMIT").unwrap();
        load(&repo).unwrap();
        other
            .lock()
            .unwrap()
            .execute_batch("PRAGMA foreign_keys=OFF; DELETE FROM snapshot_manifests;")
            .unwrap();
        assert_eq!(load(&repo), Err(PersistenceError::CorruptStorage));
    }
}

/// T-UR-072: a publication between two queries of the verification is not a
/// gap in the history: the archive is busy, and the next verification passes.
#[test]
fn history_verification_never_takes_a_concurrent_publication_for_corruption() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    publish(&repo, &snapshot(&repo, "A", 1, "one", vec![])).unwrap();
    let writer = open(&root);
    let candidate = snapshot(&writer, "A", 2, "two", vec![]);
    let attempted = Arc::new(Mutex::new(None));
    let during_read = attempted.clone();
    let act = writer.clone();
    // After the orphan query and the heads, when the revisions are asked.
    during(&repo, reads("snapshots", "revision"), move || {
        *during_read.lock().unwrap() = Some(publish(&act, &candidate).map(drop));
        true
    });
    assert_eq!(
        repo.verify_history().unwrap_err(),
        PersistenceError::StorageBusy
    );
    // The writer is not held back by the verification.
    assert_eq!(attempted.lock().unwrap().take(), Some(Ok(())));
    assert_eq!(repo.verify_history().unwrap().revisions, 2);
    writer
        .lock()
        .unwrap()
        .execute_batch("PRAGMA foreign_keys=OFF; DELETE FROM snapshots WHERE revision=1;")
        .unwrap();
    assert_eq!(
        repo.verify_history().unwrap_err(),
        PersistenceError::CorruptStorage
    );
}

/// T-UR-073: the version a backup reports is the one of its copy, also when
/// another process upgrades the archive while the copy is being checked.
#[test]
fn a_backup_reports_the_version_of_its_own_copy() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    repo.lock()
        .unwrap()
        .pragma_update(None, "user_version", 1)
        .unwrap();
    let writer = open(&root);
    let proof = backup(&writer, &dir.path().join("proof"));
    let upgraded = Arc::new(Mutex::new(None));
    let result = upgraded.clone();
    // The copy itself holds the archive, so the first upgrade that gets through
    // falls in the digest, after it has read the version.
    during(&repo, reads("storage_meta", "audit"), move || {
        let upgraded = writer.upgrade_storage_v1_to_v2(&proof);
        *result.lock().unwrap() = Some(upgraded.clone());
        upgraded.is_ok()
    });
    let taken = backup(&repo, &dir.path().join("copy"));
    let copy = open(&dir.path().join("copy")).settings().unwrap();
    assert_eq!(taken.format_version(), copy.format_version);
    // The upgrade itself went through, on the proof of the same content.
    assert_eq!(upgraded.lock().unwrap().take(), Some(Ok(())));
    assert_eq!(repo.settings().unwrap().format_version, 2);
}
