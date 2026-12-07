//! U-CAD-01 probe. Built as an example of the core crate with the feature set the
//! desktop adapter uses (`default-features = false, features = ["embedded-bundle"]`).
//! Compile time: the exact library calls of the historical CAD scope type-check
//! through the public API, and the values the adapter must hold across IPC
//! requests are Send/Sync. Run time: which schemas resolve with which historical
//! producer, and which read methods a real SQLite archive answers. Synthetic
//! key and empty archive only; no record data. Prints one JSON document.
use lintra::*;
use std::{collections::BTreeMap, path::Path, sync::Arc};

/// Never called: the type checker is the oracle. One function per scope step.
#[allow(dead_code)]
fn open_archive(root: &Path, key_file: &Path) {
    if let Ok(provider) = FilePersistenceKeyProvider::load("probe-key", key_file) {
        let _: Result<SQLitePersistenceAdapter, PersistenceError> =
            SQLitePersistenceAdapter::open(root, Some("probe-key"), &provider);
        let _: Result<SQLitePersistenceAdapter, PersistenceError> =
            SQLitePersistenceAdapter::create(root, Some("probe-key"), &provider);
    }
}
#[allow(dead_code)]
fn snapshot_preview_review_approve<'r>(
    validation: &ValidationService,
    repository: &'r SQLitePersistenceAdapter,
    request: HistoricalSnapshotValidationRequest,
    sink: &mut dyn ValidationSink,
    audit: &mut dyn HistoricalAuditSink,
    progress: &mut dyn ProgressObserver,
    token: &CancellationToken,
    abandon: bool,
) {
    let service = HistoricalValidationService::new(validation, repository, repository.protector());
    let outcome: Result<HistoricalValidationOutcome<'r>, HistoricalValidationError> =
        service.validate_snapshot(request, sink, audit, progress, token);
    match outcome {
        Ok(HistoricalValidationOutcome::Preview(mut preview)) => {
            let review: HistoricalReview = preview.review();
            let _: String = review.confirmation();
            let _: Option<SnapshotRevision> = review.base_generation();
            let _: SnapshotRevision = review.candidate_revision();
            let _: &[HistoricalOriginReview] = preview.history_origins();
            let _: &ValidationRunOutcome = preview.outcome();
            // D-3: read the state before asking for an approval.
            match preview.state() {
                Some(SessionState::Validated) => {}
                // Replay: the existing receipt, never a new approval or commit.
                Some(SessionState::ApprovedImmutable) => return,
                Some(_) | None => return,
            }
            if abandon {
                let _: Result<(), SessionApprovalError> = preview.cancel();
                return;
            }
            match preview.approve_reviewed(&review, token, |_outcome, _audit, _snapshot| Ok(())) {
                Ok(_receipt) => {}
                Err(SessionApprovalError::Persistence(PersistenceError::CommitOutcomeUnknown { .. })) => {
                    // One read-only reconciliation; no write retry.
                    let _: &'static str = match preview.resolve_outcome() {
                        Ok(CommitResolution::Published(_receipt)) => "published",
                        Ok(CommitResolution::NotPublished) => "not_published",
                        Ok(CommitResolution::ConflictingSubmission) => "conflicting_submission",
                        Err(_) => "unavailable",
                    };
                }
                Err(_) => {}
            }
        }
        Ok(HistoricalValidationOutcome::ValidationOnly(outcome)) => {
            let _: Box<ValidationRunOutcome> = outcome;
        }
        Err(_) => {}
    }
}
#[allow(dead_code)]
fn snapshot_request(
    request: ValidationRequest,
    parameters: BTreeMap<String, NamespaceValue>,
    claim: HistoricalOriginClaim,
    document: &[u8],
    expected: Sha256Digest,
    absent: Vec<TraceId>,
) -> Option<HistoricalSnapshotValidationRequest> {
    let origin = HistoricalOriginAttestation::from_document(claim, document, expected).ok()?;
    let consent = MissingTraceProceedConsent::new(absent, chrono::DateTime::UNIX_EPOCH).ok();
    Some(HistoricalSnapshotValidationRequest {
        validation: HistoricalValidationRequest {
            validation: request,
            parameters,
            submission_id: "probe".into(),
        },
        proceed_consent: consent,
        origins: vec![origin],
    })
}
#[allow(dead_code)]
fn read_history(repository: &dyn PersistentContextRepository, namespace: &PersistenceNamespace) {
    let _: Result<Option<HistoricalSnapshot>, PersistenceError> = repository.load_current_snapshot(namespace);
    let _ = repository.load_snapshot(namespace, SnapshotRevision::new(1));
    let _ = repository.load_submission(namespace, "probe");
    let _ = repository.load_submission_page(namespace, None);
    let _ = repository.load_history_facts(namespace, SnapshotRevision::new(1));
    let _ = repository.current_generation(namespace);
}
fn send<T: Send>() {}
fn sync<T: Sync>() {}

fn classify(registry: &SchemaRegistry, key: &SchemaKey) -> &'static str {
    if registry.resolve_historical_snapshot(key).is_ok() {
        "snapshot"
    } else if registry.resolve_historical_validation(key).is_ok() {
        "audit_or_cross_run"
    } else {
        "none"
    }
}
fn catalog(repository: Arc<dyn SchemaRepository>, entries: &[SchemaCatalogEntry]) -> serde_json::Value {
    let registry = SchemaRegistry::new(repository, SchemaCompiler, RawResolvedEncoding::Utf8);
    entries
        .iter()
        .map(|e| serde_json::json!({"schema": format!("{}/{}", e.key.flow_id.0, e.key.version.0), "historical_producer": classify(&registry, &e.key)}))
        .collect()
}
fn read_status<T>(result: Result<T, PersistenceError>) -> &'static str {
    match result {
        Ok(_) => "ok",
        Err(PersistenceError::StorageUnavailable) => "storage_unavailable",
        Err(_) => "other_error",
    }
}

fn main() {
    // Values an adapter keeps on its worker thread or shares with the IPC thread.
    send::<SQLitePersistenceAdapter>();
    sync::<SQLitePersistenceAdapter>();
    send::<HistoricalValidationPreview<'static>>();
    send::<HistoricalReview>();
    sync::<HistoricalReview>();
    send::<FilePersistenceKeyProvider>();
    send::<ValidationService>();
    sync::<ValidationService>();

    let args: Vec<String> = std::env::args().collect();
    let (repo_root, scratch) = (Path::new(&args[1]), Path::new(&args[2]));
    let builtin = AnalysisBundle::builtin().expect("embedded bundle");
    let operational = Arc::new(FileSystemSchemaRepository::new(repo_root.join("schemas/operational")).expect("schemas/operational"));
    let operational_entries = operational.list_schemas().expect("list operational");

    // Synthetic 32-byte key with private permissions and an empty archive.
    let key_file = scratch.join("probe.key");
    std::fs::write(&key_file, [0x5a_u8; 32]).expect("key");
    #[cfg(unix)]
    std::fs::set_permissions(&key_file, std::os::unix::fs::PermissionsExt::from_mode(0o600)).expect("chmod");
    let provider = FilePersistenceKeyProvider::load("probe-key", &key_file).expect("key provider");
    let archive = scratch.join("archive");
    let created = SQLitePersistenceAdapter::create(&archive, Some("probe-key"), &provider).map(|_| ());
    let opened = SQLitePersistenceAdapter::open(&archive, Some("probe-key"), &provider);
    let missing = SQLitePersistenceAdapter::open(&scratch.join("absent"), Some("probe-key"), &provider);
    let mut reads = serde_json::Map::new();
    if let Ok(repo) = &opened {
        let ns = PersistenceNamespace::new(vec![
            ("sending_ulss".into(), NamespaceValue::String("050".into())),
            ("year".into(), NamespaceValue::Integer(2026)),
            ("quarter".into(), NamespaceValue::Integer(1)),
        ])
        .expect("namespace");
        let r: &dyn PersistentContextRepository = repo;
        for (name, status) in [
            ("load_current_snapshot", read_status(r.load_current_snapshot(&ns))),
            ("load_snapshot", read_status(r.load_snapshot(&ns, SnapshotRevision::new(1)))),
            ("load_submission", read_status(r.load_submission(&ns, "probe"))),
            ("load_submission_page", read_status(r.load_submission_page(&ns, None))),
            ("load_history_facts", read_status(r.load_history_facts(&ns, SnapshotRevision::new(1)))),
            ("current_generation", read_status(r.current_generation(&ns))),
        ] {
            reads.insert(name.into(), status.into());
        }
    }
    let report = serde_json::json!({
        "format": "lintra.u-cad-01.scope-probe.v1",
        "features": "default-features=false, embedded-bundle",
        "preview_branch_calls": ["state", "cancel", "approve_reviewed", "resolve_outcome"],
        "send_sync_asserted": ["SQLitePersistenceAdapter: Send+Sync", "HistoricalValidationPreview: Send",
            "HistoricalReview: Send+Sync", "FilePersistenceKeyProvider: Send", "ValidationService: Send+Sync"],
        "embedded_bundle": catalog(builtin.repository(), builtin.entries()),
        "schemas_operational": catalog(operational.clone(), &operational_entries),
        "archive": {
            "create": created.is_ok(),
            "open_after_create": opened.is_ok(),
            "open_missing_is_error": missing.is_err(),
            "empty_namespace_reads": reads,
        },
    });
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
