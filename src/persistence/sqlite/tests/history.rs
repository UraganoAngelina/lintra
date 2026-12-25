//! Fact payload/atomicity qualification, not a simulated clinical service.
use super::*;
use crate::persistence::history::*;
use serde_json::{Value, json};

pub(super) fn candidate(
    repo: &SQLitePersistenceAdapter,
    revision: u64,
    id: &str,
) -> HistoricalSnapshot {
    let p = repo.protector();
    let record = row(p, "A", 1, "RAW");
    let mut value = serde_json::to_value(source("A", id)).unwrap();
    value["state"] = serde_json::to_value(SessionState::ApprovedImmutable).unwrap();
    value["validation_mode"] = serde_json::to_value(ValidationMode::Full).unwrap();
    value["period"] = json!("synthetic-2026-Q1");
    value["traces"][0]["presence"] =
        serde_json::to_value(TracePresence::Present { record_count: 1 }).unwrap();
    value["traces"][0]["input_sha256"] = serde_json::to_value(Sha256Digest([9; 32])).unwrap();
    let source = p
        .protect_submission(&serde_json::from_value::<SourceSubmission>(value).unwrap())
        .unwrap();
    let entity_scope = IdentityProtectionScope::new(
        namespace("A"),
        FlowId("SYNTHETIC".into()),
        PersistenceSchemaScope::SchemaVersion {
            version: SchemaVersion("v1".into()),
        },
        TraceId("T1".into()),
        "history.entity.v1".into(),
    )
    .unwrap();
    let key = crate::context::join_key::build_join_key_from_components(
        [b"PUBLIC-EVENT-NEVER-PERSISTED".as_slice()]
            .into_iter()
            .map(Ok),
    )
    .unwrap();
    let entity = p
        .protect_key(&entity_scope, &key)
        .unwrap()
        .key_fingerprint()
        .clone();
    let payload = HistoryBatchPayload {
        format: 1,
        schema_key: source.schema_key().clone(),
        schema_hash: source.schema_hash().clone(),
        namespace: namespace("A"),
        target_trace: TraceId("T1".into()),
        plan_digest: Sha256Digest([7; 32]),
        source_fingerprint: source.fingerprint().clone(),
        revision: SnapshotRevision::new(revision),
        base_generation: revision
            .checked_sub(1)
            .filter(|v| *v != 0)
            .map(SnapshotRevision::new),
        period: HistoryPeriod {
            year: 2026,
            quarter: 1,
        },
        source_period: source.period().unwrap().to_owned(),
        facts: vec![HistoryFactRow {
            entity: Some(entity),
            witness_ordinal: 0,
            witness_key: record.identity().key_fingerprint().clone(),
            witness_record: record.record_fingerprint().clone(),
            assessment: HistoryAssessment::Positive,
        }],
        origins: vec![],
    };
    let batch = HistoryFactBatch::create(payload, &source, p).unwrap();
    HistoricalSnapshot::new(SnapshotRevision::new(revision), source, vec![record])
        .unwrap()
        .with_history_facts(vec![batch], p)
        .unwrap()
}
#[test]
fn history_batch_roundtrip_reopen_and_private_attestation() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    assert_eq!(repo.settings().unwrap().format_version, 3);
    let value = candidate(&repo, 1, "fact-one");
    publish(&repo, &value).unwrap();
    drop(repo);
    let repo = open(&root);
    let read = repo
        .load_snapshot(&namespace("A"), SnapshotRevision::new(1))
        .unwrap()
        .unwrap();
    assert_eq!(value, read);
    assert_eq!(read.history_facts().len(), 1);
    assert_eq!(read.history_facts()[0].fact_count(), 1);
    let facts = repo
        .load_history_facts(&namespace("A"), SnapshotRevision::new(1))
        .unwrap()
        .unwrap();
    assert!(facts.inventory_supported());
    assert_eq!(facts.source(), read.source());
    assert_eq!(facts.batches(), read.history_facts());
    assert!(matches!(
        repo.resolve_commit(&value).unwrap(),
        CommitResolution::Published(_)
    ));
    let bytes = fs::read(root.join("lintra.db")).unwrap();
    assert!(
        !bytes
            .windows(b"PUBLIC-EVENT-NEVER-PERSISTED".len())
            .any(|v| v == b"PUBLIC-EVENT-NEVER-PERSISTED")
    );
}
#[test]
fn history_payload_tampering_cannot_reuse_a_valid_identity_token() {
    for change in 0..5 {
        let dir = parent();
        let root = dir.path().join("archive");
        let repo = create(&root);
        let value = candidate(&repo, 1, "fact-one");
        publish(&repo, &value).unwrap();
        let connection = repo.lock().unwrap();
        let bytes: Vec<u8> = connection
            .query_row("SELECT payload FROM history_batches", [], |r| r.get(0))
            .unwrap();
        let mut payload: Value = serde_json::from_slice(&bytes).unwrap();
        match change {
            0 => payload["facts"][0]["assessment"] = json!({"kind":"non_witness"}),
            1 => payload["period"]["quarter"] = json!(2),
            2 => payload["facts"] = json!([]),
            3 => {
                payload["origins"] = json!([{"entity":payload["facts"][0]["entity"].clone(),"from":{"year":2026,"quarter":1},"evidence_sha256":Sha256Digest([8;32]),"evidence_reference":"fake","responsible":"fake","recorded_at":"2026-01-01T00:00:00Z"}])
            }
            4 => payload["format"] = json!(99),
            _ => unreachable!(),
        }
        connection
            .execute(
                "UPDATE history_batches SET payload=?1",
                [serde_json::to_vec(&payload).unwrap()],
            )
            .unwrap();
        drop(connection);
        assert!(matches!(
            repo.load_current_snapshot(&namespace("A")),
            Err(PersistenceError::CorruptStorage)
        ));
    }
}
#[test]
fn history_facts_share_transaction_cas_and_ambiguous_commit_resolution() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    let first = candidate(&repo, 1, "fact-one");
    *repo.inner.fault.lock().unwrap() = Some(TestFault::Before);
    assert!(publish(&repo, &first).is_err());
    assert_eq!(repo.current_generation(&namespace("A")).unwrap(), None);
    assert_eq!(
        repo.lock()
            .unwrap()
            .query_row("SELECT count(*) FROM history_batches", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    *repo.inner.fault.lock().unwrap() = Some(TestFault::AfterLost);
    assert!(matches!(
        publish(&repo, &first),
        Err(PersistenceError::CommitOutcomeUnknown { .. })
    ));
    assert!(matches!(
        repo.resolve_commit(&first).unwrap(),
        CommitResolution::Published(_)
    ));
    let second = candidate(&repo, 2, "fact-two");
    let mut a = repo
        .begin_transaction(&namespace("A"), Some(SnapshotRevision::new(1)))
        .unwrap();
    let mut b = repo
        .begin_transaction(&namespace("A"), Some(SnapshotRevision::new(1)))
        .unwrap();
    a.stage_snapshot(&second).unwrap();
    b.stage_snapshot(&second).unwrap();
    a.commit().unwrap();
    assert!(matches!(
        b.commit(),
        Err(PersistenceError::GenerationConflict { .. })
    ));
    assert_eq!(
        repo.lock()
            .unwrap()
            .query_row("SELECT count(*) FROM history_batches", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        2
    );
}
#[test]
fn legacy_two_is_not_implicitly_upgraded_or_given_fact_coverage() {
    let dir = parent();
    let root = dir.path().join("archive");
    let repo = create(&root);
    let value = candidate(&repo, 1, "fact-one");
    repo.lock()
        .unwrap()
        .execute("DROP TABLE history_batches", [])
        .unwrap();
    repo.lock()
        .unwrap()
        .pragma_update(None, "user_version", 2)
        .unwrap();
    let mut tx = repo.begin_transaction(&namespace("A"), None).unwrap();
    assert!(matches!(
        tx.stage_snapshot(&value),
        Err(PersistenceError::StorageUpgradeRequired {
            found: 2,
            required: 3
        })
    ));
    drop(tx);
    let proof = super::backup(&repo, &root.with_file_name("backup"));
    repo.upgrade_storage_v1_to_v2(&proof).unwrap();
    assert_eq!(repo.settings().unwrap().format_version, 2);
    assert_eq!(repo.current_generation(&namespace("A")).unwrap(), None);
}

#[test]
fn deleting_batches_records_or_manifest_is_corruption_not_negative_evidence() {
    for mutation in [
        "DELETE FROM history_batches",
        "DELETE FROM snapshot_manifests",
        // Adjusting the unauthenticated SQL count cannot repair the inventory.
        "DELETE FROM latest; DELETE FROM records; UPDATE snapshots SET record_count=0",
    ] {
        let dir = parent();
        let repo = create(&dir.path().join("archive"));
        let value = candidate(&repo, 1, "fact-one");
        publish(&repo, &value).unwrap();
        repo.lock().unwrap().execute_batch(mutation).unwrap();
        assert!(
            matches!(
                repo.load_current_snapshot(&namespace("A")),
                Err(PersistenceError::CorruptStorage)
            ),
            "{mutation}"
        );
        assert!(!matches!(
            repo.resolve_commit(&value),
            Ok(CommitResolution::Published(_))
        ));
    }
}

#[test]
fn authenticated_fact_must_reference_a_physical_record_in_its_own_snapshot() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let snapshot = candidate(&repo, 1, "fact-one");
    for mutation in 0..3 {
        let mut payload = snapshot.history_facts()[0].payload.clone();
        let other = row(repo.protector(), "A", 2, "NEW");
        if mutation == 0 {
            payload.facts[0].witness_key = other.identity().key_fingerprint().clone();
        } else if mutation == 1 {
            payload.facts[0].witness_record = other.record_fingerprint().clone();
        } else {
            payload.facts[0].witness_ordinal = u64::MAX;
        }
        let batch = HistoryFactBatch::create(payload, snapshot.source(), repo.protector()).unwrap();
        let bare = HistoricalSnapshot::new(
            snapshot.revision(),
            snapshot.source().clone(),
            snapshot.identities().to_vec(),
        )
        .unwrap();
        assert!(matches!(
            bare.with_history_facts(vec![batch], repo.protector()),
            Err(PersistenceError::CorruptStorage)
        ));
    }
}

#[test]
fn facts_only_read_has_indexed_access_and_distinguishes_missing_legacy_and_empty() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    assert!(
        repo.load_history_facts(&namespace("A"), SnapshotRevision::new(1))
            .unwrap()
            .is_none()
    );
    let value = snapshot(&repo, "A", 1, "empty", vec![]);
    publish(&repo, &value).unwrap();
    let read = repo
        .load_history_facts(&namespace("A"), SnapshotRevision::new(1))
        .unwrap()
        .unwrap();
    assert!(read.inventory_supported());
    assert!(read.batches().is_empty()); // inventory support does not prove coverage
    let connection = repo.lock().unwrap();
    for query in [
        "EXPLAIN QUERY PLAN SELECT source,proof FROM snapshots WHERE ns=?1 AND revision=?2",
        "EXPLAIN QUERY PLAN SELECT payload,seal,key_proof,record_proof FROM snapshot_manifests WHERE ns=?1 AND revision=?2",
        "EXPLAIN QUERY PLAN SELECT definition,payload,seal,key_proof,record_proof FROM history_batches WHERE ns=?1 AND revision=?2 ORDER BY definition",
    ] {
        let plan: String = connection
            .query_row(
                query,
                params![codec::encode(&namespace("A")).unwrap(), 1],
                |row| row.get(3),
            )
            .unwrap();
        assert!(
            plan.contains("SEARCH") && plan.contains("PRIMARY KEY"),
            "{plan}"
        );
    }
    connection.pragma_update(None, "user_version", 2).unwrap();
    drop(connection);
    let legacy = repo
        .load_history_facts(&namespace("A"), SnapshotRevision::new(1))
        .unwrap()
        .unwrap();
    assert!(!legacy.inventory_supported());
    assert!(legacy.batches().is_empty());
    assert_eq!(legacy.source(), value.source());
}

#[test]
fn facts_only_inventory_detects_deleted_or_modified_root_and_batch() {
    for mutation in [
        "DELETE FROM history_batches",
        "DELETE FROM snapshot_manifests",
        "UPDATE snapshot_manifests SET payload=x'7b7d'",
        "UPDATE snapshot_manifests SET record_proof=zeroblob(32)",
        "UPDATE history_batches SET definition=zeroblob(32)",
    ] {
        let dir = parent();
        let repo = create(&dir.path().join("archive"));
        publish(&repo, &candidate(&repo, 1, "fact-one")).unwrap();
        repo.lock().unwrap().execute_batch(mutation).unwrap();
        assert!(
            matches!(
                repo.load_history_facts(&namespace("A"), SnapshotRevision::new(1)),
                Err(PersistenceError::CorruptStorage)
            ),
            "{mutation}"
        );
    }
}

#[test]
fn batch_order_is_canonical_and_duplicate_definitions_are_rejected() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let value = candidate(&repo, 1, "fact-one");
    let one = value.history_facts()[0].clone();
    let mut payload = one.payload.clone();
    payload.plan_digest = Sha256Digest([6; 32]);
    let two = HistoryFactBatch::create(payload, value.source(), repo.protector()).unwrap();
    assert!(matches!(
        value
            .clone()
            .with_history_facts(vec![one.clone(), one.clone()], repo.protector()),
        Err(PersistenceError::CorruptStorage)
    ));
    let normal = value
        .clone()
        .with_history_facts(vec![two.clone(), one.clone()], repo.protector())
        .unwrap();
    let reversed = value
        .with_history_facts(vec![one, two], repo.protector())
        .unwrap();
    assert_eq!(normal, reversed);
    publish(&repo, &normal).unwrap();
    assert_eq!(
        repo.load_current_snapshot(&namespace("A"))
            .unwrap()
            .unwrap(),
        normal
    );
}

#[test]
fn manifest_cannot_be_replayed_between_revisions() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let first = candidate(&repo, 1, "first");
    let second = candidate(&repo, 2, "second");
    publish(&repo, &first).unwrap();
    publish(&repo, &second).unwrap();
    repo.lock().unwrap().execute_batch("UPDATE snapshot_manifests SET (seal,key_proof,record_proof)=(SELECT seal,key_proof,record_proof FROM snapshot_manifests WHERE revision=1) WHERE revision=2").unwrap();
    assert!(matches!(
        repo.load_current_snapshot(&namespace("A")),
        Err(PersistenceError::CorruptStorage)
    ));
    assert_eq!(
        repo.load_snapshot(&namespace("A"), SnapshotRevision::new(1))
            .unwrap()
            .unwrap(),
        first
    );
}

#[test]
fn logical_fact_v1_v2_are_explicit_and_v1_bytes_remain_unchanged() {
    let dir = parent();
    let repo = create(&dir.path().join("archive"));
    let value = candidate(&repo, 1, "codec-versions");
    let original = value.history_facts()[0].payload.clone();
    let encoded = serde_json::to_value(&original).unwrap();
    assert_eq!(
        encoded["facts"][0]["entity"],
        serde_json::to_value(original.facts[0].entity.as_ref().unwrap()).unwrap()
    );
    let decoded: HistoryBatchPayload = serde_json::from_value(encoded.clone()).unwrap();
    assert!(serde_json::to_value(decoded).unwrap() == encoded);
    let mut nullable = original.clone();
    nullable.facts[0].entity = None;
    nullable.facts[0].assessment = HistoryAssessment::Indeterminate {
        reason: HistoryIndeterminate::UnqualifiedCorrelation,
    };
    assert!(HistoryFactBatch::create(nullable.clone(), value.source(), repo.protector()).is_err());
    nullable.format = 2;
    let batch =
        HistoryFactBatch::create(nullable.clone(), value.source(), repo.protector()).unwrap();
    let snapshot = value
        .clone()
        .with_history_facts(vec![batch], repo.protector())
        .unwrap();
    publish(&repo, &snapshot).unwrap();
    assert_eq!(
        repo.load_snapshot(&namespace("A"), SnapshotRevision::new(1))
            .unwrap()
            .unwrap(),
        snapshot
    );
    nullable.format = 3;
    assert!(HistoryFactBatch::create(nullable, value.source(), repo.protector()).is_err());
}

/// U-OPS-08: an archive with two namespaces, history facts and three
/// revisions, backed up; the backup's path.
fn restorable(dir: &Path) -> (SQLitePersistenceAdapter, Vec<HistoricalSnapshot>, PathBuf) {
    let repo = create(&dir.join("archive"));
    let one = candidate(&repo, 1, "fact-one");
    publish(&repo, &one).unwrap();
    let two = candidate(&repo, 2, "fact-two");
    publish(&repo, &two).unwrap();
    let other = snapshot(
        &repo,
        "B",
        1,
        "other-one",
        vec![row(repo.protector(), "B", 1, "B")],
    );
    publish(&repo, &other).unwrap();
    let copy = dir.join("backup");
    super::backup(&repo, &copy);
    (repo, vec![one, two, other], copy)
}
fn restore(
    backup: &Path,
    destination: &Path,
    key: u8,
) -> Result<(SQLitePersistenceAdapter, HistoryInventory), PersistenceError> {
    SQLitePersistenceAdapter::restore(backup, destination, Some("synthetic-key"), &Provider(key))
}

/// U-OPS-08: the restore is a new, private archive with the backup's whole
/// history verified and counted; backup and original are only read, and no
/// existing folder is ever written over.
#[test]
fn a_restore_is_an_isolated_copy_with_its_whole_history_verified() {
    let dir = parent();
    let (repo, published, backup) = restorable(dir.path());
    let expected = HistoryInventory {
        namespaces: 2,
        revisions: 3,
        records: 3,
        facts: 2,
    };
    assert_eq!(repo.verify_history().unwrap(), expected);
    let original = fs::read(dir.path().join("archive/lintra.db")).unwrap();
    let saved = fs::read(backup.join("lintra.db")).unwrap();
    let target = dir.path().join("restored");
    let (restored, inventory) = restore(&backup, &target, 0xaa).unwrap();
    assert_eq!(inventory, expected);
    for snapshot in &published {
        assert_eq!(
            restored
                .load_snapshot(snapshot.namespace(), snapshot.revision())
                .unwrap()
                .as_ref(),
            Some(snapshot)
        );
    }
    // Lookups see the same identities, through the same occurrences.
    for snapshot in &published {
        for record in snapshot.identities() {
            let (ns, id) = (snapshot.namespace(), record.identity());
            assert_eq!(
                restored.lookup_identity(ns, id).unwrap(),
                repo.lookup_identity(ns, id).unwrap()
            );
            assert!(restored.lookup_identity(ns, id).unwrap().is_some());
            assert_eq!(
                restored.lookup_identity_occurrence(ns, id).unwrap(),
                repo.lookup_identity_occurrence(ns, id).unwrap()
            );
        }
    }
    assert_eq!(restored.settings().unwrap().format_version, 3);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&target).unwrap().permissions().mode() & 0o7777,
            0o700
        );
    }
    drop(restored);
    assert_eq!(fs::read(backup.join("lintra.db")).unwrap(), saved);
    assert_eq!(
        fs::read(dir.path().join("archive/lintra.db")).unwrap(),
        original
    );
    // Never over an existing folder (the restored one, or the live archive),
    // never inside the backup; both left as found.
    let restored_bytes = fs::read(target.join("lintra.db")).unwrap();
    for (taken, error) in [
        (target.clone(), PersistenceError::StorageAlreadyExists),
        (
            dir.path().join("archive"),
            PersistenceError::StorageAlreadyExists,
        ),
        (
            backup.join("inside"),
            PersistenceError::UnsafeStorageLocation,
        ),
    ] {
        assert_eq!(
            restore(&backup, &taken, 0xaa).err(),
            Some(error),
            "{taken:?}"
        );
    }
    assert_eq!(fs::read(target.join("lintra.db")).unwrap(), restored_bytes);
    assert_eq!(
        fs::read(dir.path().join("archive/lintra.db")).unwrap(),
        original
    );
    assert_eq!(fs::read_dir(&backup).unwrap().count(), 1);
    // A wrong key or a damaged backup creates nothing.
    let refused = dir.path().join("refused");
    assert_eq!(
        restore(&backup, &refused, 0xbb).err(),
        Some(PersistenceError::Protection(ProtectionError::KeyMismatch))
    );
    assert!(!refused.exists());
    let mut damaged = saved.clone();
    let middle = damaged.len() / 2;
    damaged[middle] ^= 0xff;
    damaged[0] ^= 1;
    let broken = dir.path().join("broken");
    drop(create(&broken));
    fs::write(broken.join("lintra.db"), &damaged).unwrap();
    assert!(restore(&broken, &refused, 0xaa).is_err());
    assert!(!refused.exists());
    assert_eq!(fs::read(broken.join("lintra.db")).unwrap(), damaged);
}

/// U-OPS-08: a backup that opens but whose history does not verify (facts,
/// manifest or a whole revision removed, head behind or far beyond the
/// revisions, a lookup index or identity column foreign keys cannot catch) is
/// never restored: the copy is removed and the backup is left as it was.
#[test]
fn a_restore_whose_history_does_not_verify_is_removed() {
    // Namespace B's only record: its row and its index entry.
    let b = "ns IN (SELECT ns FROM snapshots WHERE submission='other-one')";
    for mutation in [
        "DELETE FROM history_batches WHERE revision=2",
        "DELETE FROM snapshot_manifests WHERE revision=1",
        "UPDATE namespaces SET generation=1 WHERE generation=2",
        // R1-01: never sized by the stored head, never a panic.
        "UPDATE namespaces SET generation=9223372036854775807 WHERE generation=2",
        // R1-02: `latest` missing, stale (A's identity back at revision 1),
        // extra, and an identity column changed together with its index entry.
        "DELETE FROM latest WHERE revision=2",
        "UPDATE latest SET revision=1 WHERE revision=2",
        "INSERT INTO latest SELECT ns,x'00',revision,ordinal FROM records WHERE revision=2",
        &format!(
            "UPDATE records SET identity=x'00' WHERE {b}; UPDATE latest SET identity=x'00' WHERE {b}"
        ),
        "DELETE FROM latest WHERE revision=1; DELETE FROM records WHERE revision=1; \
         DELETE FROM history_batches WHERE revision=1; DELETE FROM snapshot_manifests WHERE revision=1; \
         DELETE FROM snapshots WHERE revision=1 AND submission='fact-one'",
    ] {
        let dir = parent();
        let (repo, _, backup) = restorable(dir.path());
        drop(repo);
        let db = backup.join("lintra.db");
        Connection::open(&db)
            .unwrap()
            .execute_batch(mutation)
            .unwrap();
        // The damage is in the history, not in what `open` checks.
        let opened = open(&backup);
        assert_eq!(
            opened.verify_history().err(),
            Some(PersistenceError::CorruptStorage),
            "{mutation}"
        );
        drop(opened);
        let saved = fs::read(&db).unwrap();
        let target = dir.path().join("restored");
        assert_eq!(
            restore(&backup, &target, 0xaa).err(),
            Some(PersistenceError::CorruptStorage),
            "{mutation}"
        );
        assert!(!target.exists(), "{mutation}");
        assert_eq!(fs::read(&db).unwrap(), saved, "{mutation}");
    }
}

/// U-OPS-08 R1-03: a backup left with a hot journal (a transaction that wrote
/// pages and never committed) is refused before anything is copied, with
/// either key: restore opens it read-only, so SQLite cannot roll the journal
/// back into the backup. The ordinary `open` still recovers it.
#[test]
fn a_backup_with_a_hot_journal_is_refused_and_left_as_it_is() {
    let dir = parent();
    let (repo, _, backup) = restorable(dir.path());
    drop(repo);
    let (db, journal) = (backup.join("lintra.db"), backup.join("lintra.db-journal"));
    let saved = fs::read(&db).unwrap();
    // PERSIST keeps the journal file SQLite created (its permissions are the
    // database's); the bytes captured mid-transaction are written back into
    // it, so no process holds a lock and the journal is hot.
    let writer = Connection::open(&db).unwrap();
    writer
        .execute_batch(
            "PRAGMA journal_mode=PERSIST; PRAGMA synchronous=FULL; PRAGMA cache_size=1; BEGIN; \
             CREATE TABLE junk(x); \
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<64) \
             INSERT INTO junk SELECT randomblob(3000) FROM n;",
        )
        .unwrap();
    let (hot_db, hot_journal) = (fs::read(&db).unwrap(), fs::read(&journal).unwrap());
    assert_ne!(hot_db, saved, "the transaction spilled into the database");
    writer.execute_batch("ROLLBACK").unwrap();
    drop(writer);
    fs::write(&db, &hot_db).unwrap();
    fs::write(&journal, &hot_journal).unwrap();
    let target = dir.path().join("restored");
    for key in [0xbb, 0xaa] {
        assert_eq!(
            restore(&backup, &target, key).err(),
            Some(PersistenceError::BackupUnverified),
            "{key:#x}"
        );
        assert!(!target.exists());
        assert_eq!(fs::read(&db).unwrap(), hot_db);
        assert_eq!(fs::read(&journal).unwrap(), hot_journal);
    }
    // The journal was really hot: the ordinary open rolls it back.
    drop(open(&backup));
    assert_eq!(fs::read(&db).unwrap(), saved);
}

/// M-FLUSSI-02 (D-10): the lines of a verified archive, one per namespace in
/// namespace order, each with the verified source of every revision in
/// revision order and its record count; the totals are `verify_history`'s.
#[test]
fn verified_lines_list_each_namespace_with_its_sources_in_revision_order() {
    let dir = parent();
    let (repo, published, _) = restorable(dir.path());
    let (inventory, lines) = repo.verify_history_lines().unwrap();
    assert_eq!(inventory, repo.verify_history().unwrap());
    assert_eq!(lines.len(), 2);
    let mut expected: Vec<(&PersistenceNamespace, Vec<&SourceSubmission>, u64)> = Vec::new();
    for snapshot in &published {
        match expected
            .iter_mut()
            .find(|(ns, _, _)| *ns == snapshot.namespace())
        {
            Some(line) => {
                line.1.push(snapshot.source());
                line.2 += snapshot.identities().len() as u64;
            }
            None => expected.push((
                snapshot.namespace(),
                vec![snapshot.source()],
                snapshot.identities().len() as u64,
            )),
        }
    }
    for line in &lines {
        let (_, sources, records) = expected
            .iter()
            .find(|(ns, _, _)| **ns == line.namespace)
            .expect("every verified line is a published namespace");
        assert_eq!(line.revisions.iter().collect::<Vec<_>>(), *sources);
        assert_eq!(line.records, *records);
    }
    assert_eq!(
        lines.iter().map(|l| l.records).sum::<u64>(),
        inventory.records
    );
}

fn damage(root: &Path, change: &str) {
    Connection::open(root.join("lintra.db"))
        .unwrap()
        .execute_batch(change)
        .unwrap();
}

/// T-UR-066: the submission column lookups seek must repeat the signed ID;
/// otherwise a missing ID is not a publication that never happened.
#[test]
fn a_submission_id_other_than_the_signed_one_is_corruption() {
    let dir = parent();
    let (repo, published, backup) = restorable(dir.path());
    let absent = candidate(&repo, 3, "fact-three");
    assert_eq!(
        repo.resolve_commit(&absent),
        Ok(CommitResolution::NotPublished)
    );
    for root in [dir.path().join("archive"), backup.clone()] {
        damage(
            &root,
            "UPDATE snapshots SET submission='altro' WHERE submission='fact-one'",
        );
    }
    let corrupt = Some(PersistenceError::CorruptStorage);
    assert_eq!(repo.resolve_commit(&published[0]).err(), corrupt);
    assert_eq!(repo.resolve_commit(&absent).err(), corrupt);
    assert_eq!(
        publish(&repo, &candidate(&repo, 3, "fact-one")).err(),
        corrupt
    );
    assert_eq!(repo.verify_history().err(), corrupt);
    let target = dir.path().join("restored");
    assert_eq!(restore(&backup, &target, 0xaa).err(), corrupt);
    assert!(!target.exists());
}

/// T-UR-067: no adapter publishes a record its source could not have carried.
#[test]
fn records_of_another_provenance_are_refused_before_publication() {
    let dir = parent();
    let sqlite = create(&dir.path().join("archive"));
    let memory = crate::InMemoryPersistenceRepository::default();
    let p = sqlite.protector();
    let foreign = |flow: &str, version: &str, trace: &str| {
        let scope = IdentityProtectionScope::new(
            namespace("A"),
            FlowId(flow.into()),
            PersistenceSchemaScope::SchemaVersion {
                version: SchemaVersion(version.into()),
            },
            TraceId(trace.into()),
            "record_key".into(),
        )
        .unwrap();
        let key = crate::context::join_key::build_join_key_from_components(
            [b"K".as_slice()].into_iter().map(Ok),
        )
        .unwrap();
        p.protect_projection(&scope, &key, &Sha256Digest([17; 32]), &key)
            .unwrap()
    };
    for repo in [&sqlite as &dyn PersistentContextRepository, &memory] {
        let stage = |rows| {
            let value = snapshot(&sqlite, "A", 1, "provenance", rows);
            let mut tx = repo.begin_transaction(&namespace("A"), None).unwrap();
            tx.stage_snapshot(&value)?;
            tx.commit()
        };
        for wrong in [
            foreign("OTHER", "v1", "T1"),
            foreign("SYNTHETIC", "v2", "T1"),
            foreign("SYNTHETIC", "v1", "T9"),
        ] {
            assert_eq!(
                stage(vec![wrong]).err(),
                Some(PersistenceError::ProvenanceMismatch)
            );
            assert_eq!(repo.current_generation(&namespace("A")), Ok(None));
        }
        // The source declares T1 absent: its rows can still be cumulative.
        let valid = foreign("SYNTHETIC", "v1", "T1");
        stage(vec![valid.clone()]).unwrap();
        let found = repo
            .lookup_identity_occurrence(&namespace("A"), valid.identity())
            .unwrap()
            .unwrap();
        assert_eq!(found.record(), &valid);
    }
}

/// T-UR-068: the declared format, its tables and what they hold agree, or the
/// archive neither opens nor restores.
#[test]
fn a_format_that_disagrees_with_its_tables_does_not_open() {
    let corrupt = Some(PersistenceError::CorruptStorage);
    let dir = parent();
    let (repo, _, backup) = restorable(dir.path());
    // An earlier format would hide the two facts the archive holds.
    damage(&backup, "PRAGMA user_version=2");
    damage(&dir.path().join("archive"), "PRAGMA user_version=2");
    assert_eq!(repo.verify_history().err(), corrupt);
    assert_eq!(
        repo.load_history_facts(&namespace("A"), SnapshotRevision::new(1))
            .err(),
        corrupt
    );
    let reopen = |root: &Path| {
        SQLitePersistenceAdapter::open(root, Some("synthetic-key"), &Provider(0xaa)).err()
    };
    assert_eq!(reopen(&backup), corrupt);
    let target = dir.path().join("restored");
    assert_eq!(restore(&backup, &target, 0xaa).err(), corrupt);
    assert!(!target.exists());
    for table in ["snapshot_manifests", "history_batches"] {
        let empty = dir.path().join(table);
        drop(create(&empty));
        assert_eq!(reopen(&empty), None);
        damage(&empty, &format!("DROP TABLE {table}"));
        assert_eq!(reopen(&empty), corrupt, "{table}");
    }
}

/// T-UR-069: a head behind the stored revisions serves no current snapshot, no
/// transaction and no receipt; nor does an index the publication left behind.
#[test]
fn a_head_or_index_behind_the_revisions_attests_nothing() {
    let corrupt = Some(PersistenceError::CorruptStorage);
    let dir = parent();
    let (repo, published, _) = restorable(dir.path());
    assert!(matches!(
        repo.resolve_commit(&published[1]),
        Ok(CommitResolution::Published(receipt)) if receipt.revision().value() == 2
    ));
    let root = dir.path().join("archive");
    damage(
        &root,
        "UPDATE namespaces SET generation=1 WHERE generation=2",
    );
    assert_eq!(repo.load_current_snapshot(&namespace("A")).err(), corrupt);
    for expected in [1, 2] {
        assert_eq!(
            repo.begin_transaction(&namespace("A"), Some(SnapshotRevision::new(expected)))
                .err(),
            corrupt
        );
    }
    assert_eq!(repo.resolve_commit(&published[1]).err(), corrupt);
    // The other namespace is untouched.
    assert!(matches!(
        repo.resolve_commit(&published[2]),
        Ok(CommitResolution::Published(_))
    ));
    damage(
        &root,
        "UPDATE namespaces SET generation=2 WHERE ns IN (SELECT ns FROM snapshots WHERE revision=2); \
         UPDATE latest SET revision=1 WHERE revision=2",
    );
    assert_eq!(repo.resolve_commit(&published[1]).err(), corrupt);
}

/// T-UR-071: an identity absent below a revision is a fact only while the
/// column the walk seeks holds the identities of the records.
#[test]
fn an_earlier_occurrence_hidden_by_its_column_is_not_an_absence() {
    for change in [
        "UPDATE records SET identity=x'00' WHERE revision=1",
        "DELETE FROM latest WHERE revision=1; DELETE FROM records WHERE revision=1",
    ] {
        let dir = parent();
        let repo = create(&dir.path().join("archive"));
        let x = row(repo.protector(), "A", 1, "X");
        let never = row(repo.protector(), "A", 2, "Y");
        for (revision, rows) in [(1, vec![x.clone()]), (2, vec![]), (3, vec![x.clone()])] {
            let id = format!("s{revision}");
            publish(&repo, &snapshot(&repo, "A", revision, &id, rows)).unwrap();
        }
        let before = |row: &StoredIdentity, revision| {
            repo.lookup_identity_occurrence_before(
                &namespace("A"),
                row.identity(),
                SnapshotRevision::new(revision),
            )
            .map(|found| found.map(|found| found.revision().value()))
        };
        assert_eq!(before(&x, 3), Ok(Some(1)));
        assert_eq!(before(&x, 1), Ok(None));
        assert_eq!(before(&never, 3), Ok(None));
        damage(&dir.path().join("archive"), change);
        assert_eq!(before(&x, 3), Err(PersistenceError::CorruptStorage));
        assert_eq!(before(&never, 3), Err(PersistenceError::CorruptStorage));
        assert_eq!(before(&x, 1), Ok(None));
    }
}
