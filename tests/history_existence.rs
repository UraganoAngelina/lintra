//! Public application path on explicitly synthetic layouts. These tests qualify
//! generic history execution; they do not label a component as the CAD83 profile.
#[path = "support/target_dir.rs"]
mod target_dir;
use lintra::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
const KEY: &str = "public-history-fixture";
const ORIGIN_DOCUMENT: &[u8] = b"Public synthetic document attesting origin in 2026 Q1";
struct Keys;
impl PersistenceKeyProvider for Keys {
    fn resolve(&self, id: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
        if id != KEY {
            return Err(ProtectionError::MissingKey);
        }
        Ok(Arc::new(PersistenceKey::new(vec![0xaa; 32])?))
    }
}
struct FixedClock;
impl Clock for FixedClock {
    fn now(&self) -> SystemTime {
        UNIX_EPOCH
    }
}
struct Repo(Value);
impl SchemaRepository for Repo {
    fn load_raw(&self, _: &SchemaKey) -> Result<RawFlowSchema, SchemaLoadError> {
        Ok(raw(self.0.clone()))
    }
}
fn raw(v: Value) -> RawFlowSchema {
    let mut r: RawFlowSchema = serde_json::from_value(v).unwrap();
    r.encoding.resolved = Some(RawResolvedEncoding::Utf8);
    r
}
fn key() -> SchemaKey {
    SchemaKey {
        flow_id: FlowId("HISTORY-SYNTHETIC".into()),
        version: SchemaVersion("v1".into()),
    }
}
#[path = "support/history_schema.rs"]
mod history_schema;
fn model() -> Value {
    history_schema::raw()
}
struct Fixture {
    dir: tempfile::TempDir,
    service: ValidationService,
    registry: Arc<SchemaRegistry>,
}
impl Fixture {
    fn new() -> Self {
        Self::with_model(model())
    }
    fn with_model(v: Value) -> Self {
        let registry = Arc::new(SchemaRegistry::new(
            Arc::new(Repo(v)),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        ));
        Self {
            dir: tempfile::tempdir().unwrap(),
            service: ValidationService::with_clock(registry.clone(), Arc::new(FixedClock)),
            registry,
        }
    }
    fn request(
        &self,
        id: &str,
        unit: &str,
        q: i64,
        owner: &str,
        target: Option<&str>,
    ) -> HistoricalSnapshotValidationRequest {
        let mut traces = vec![];
        for (trace, data) in [("O", Some(owner)), ("T", target)] {
            if let Some(data) = data {
                let path = self.dir.path().join(format!("{trace}.dat"));
                fs::write(&path, data).unwrap();
                traces.push(TraceValidationInput {
                    trace_id: TraceId(trace.into()),
                    source: InputSource::Path(path),
                });
            }
        }
        HistoricalSnapshotValidationRequest {
            validation: HistoricalValidationRequest {
                validation: ValidationRequest {
                    schema_key: key(),
                    scope: ValidationScope::Flow(FlowValidationInput { traces }),
                    mode: ValidationMode::Full,
                    options: ValidationOptions {
                        record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                        newline_policy: NewlinePolicy::AutoLfOrCrlf,
                        max_errors: None,
                    },
                },
                parameters: BTreeMap::from([
                    ("sending_ulss".into(), NamespaceValue::String(unit.into())),
                    ("year".into(), NamespaceValue::Integer(2026)),
                    ("quarter".into(), NamespaceValue::Integer(q)),
                ]),
                submission_id: id.into(),
            },
            proceed_consent: None,
            origins: vec![],
        }
    }
    fn origin(&self) -> HistoricalOriginAttestation {
        let correlation = vec![b"E01".to_vec()];
        HistoricalOriginAttestation::from_document(
            HistoricalOriginClaim {
                join_id: JoinId("initial".into()),
                correlation,
                year: 2026,
                quarter: 1,
                reference: "public-synthetic-origin".into(),
                responsible: "synthetic-reviewer".into(),
                recorded_at: "2026-01-01T00:00:00Z".into(),
            },
            ORIGIN_DOCUMENT,
            Sha256Digest(Sha256::digest(ORIGIN_DOCUMENT).into()),
        )
        .unwrap()
    }
}
#[derive(Default)]
struct Audit;
impl HistoricalAuditSink for Audit {
    fn on_diff(&mut self, _: &HistoricalDiff) -> Result<(), ReportError> {
        Ok(())
    }
    fn on_summary(&mut self, _: &HistoricalAuditSummary) -> Result<(), ReportError> {
        Ok(())
    }
}
fn execute<'r>(
    fixture: &Fixture,
    repo: &'r SQLitePersistenceAdapter,
    request: HistoricalSnapshotValidationRequest,
) -> (HistoricalValidationOutcome<'r>, VecSink) {
    let mut sink = VecSink::default();
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let result = HistoricalValidationService::new(&fixture.service, repo, &protector)
        .validate_snapshot(
            request,
            &mut sink,
            &mut Audit,
            &mut |_| {},
            &CancellationToken::default(),
        )
        .unwrap();
    (result, sink)
}
fn approve(outcome: HistoricalValidationOutcome<'_>) {
    let HistoricalValidationOutcome::Preview(mut preview) = outcome else {
        panic!("expected real preview")
    };
    let review = preview.review();
    preview
        .approve_reviewed(&review, &CancellationToken::default(), |_, _, _| Ok(()))
        .unwrap();
}
fn archive() -> (tempfile::TempDir, SQLitePersistenceAdapter) {
    let dir = target_dir::target_dir();
    let repo =
        SQLitePersistenceAdapter::create(&dir.path().join("archive"), Some(KEY), &Keys).unwrap();
    (dir, repo)
}

#[test]
fn real_snapshot_pass1_pass2_commit_reopen_absent_keeps_witness() {
    let f = Fixture::new();
    let (dir, repo) = archive();
    let request = f.request("T1", "501", 1, "E01\n", Some("E01011A\n"));
    approve(execute(&f, &repo, request).0);
    drop(repo);
    let repo =
        SQLitePersistenceAdapter::open(&dir.path().join("archive"), Some(KEY), &Keys).unwrap();
    let mut request = f.request("T2", "501", 2, "E01\n", None);
    request.proceed_consent = Some(
        MissingTraceProceedConsent::new(
            vec![TraceId("T".into())],
            chrono::DateTime::parse_from_rfc3339("2026-04-01T00:00:00Z")
                .unwrap()
                .to_utc(),
        )
        .unwrap(),
    );
    let (result, sink) = execute(&f, &repo, request);
    assert!(sink.errors().is_empty());
    approve(result);
    let ns = PersistenceNamespace::new(vec![(
        "sending_ulss".into(),
        NamespaceValue::String("501".into()),
    )])
    .unwrap();
    assert_eq!(
        repo.current_generation(&ns).unwrap(),
        Some(SnapshotRevision::new(2))
    );
    let facts = repo
        .load_history_facts(&ns, SnapshotRevision::new(1))
        .unwrap()
        .unwrap();
    assert_eq!(facts.batches()[0].fact_count(), 1);
}
#[test]
fn correction_invalidates_old_initial_and_c1_proves_false() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let mut request = f.request("T1", "501", 1, "E01\n", Some("E01011A\n"));
    request.origins.push(f.origin());
    let (result, _) = execute(&f, &repo, request);
    if let HistoricalValidationOutcome::Preview(p) = &result {
        assert_eq!(p.history_origins().len(), 1);
    } else {
        panic!("preview missing")
    };
    approve(result);
    let (result, sink) = execute(
        &f,
        &repo,
        f.request("T2", "501", 2, "E01\n", Some("E01012A\n")),
    );
    let HistoricalValidationOutcome::ValidationOnly(outcome) = result else {
        panic!("corrected initial must not survive")
    };
    assert_eq!(outcome.status, RunStatus::CompletedInvalid);
    assert!(
        sink.errors()
            .iter()
            .any(|e| e.code.as_symbol().unwrap() == "E_SYNTHETIC_INITIAL_HISTORY")
    );
}
#[test]
fn no_origin_or_other_namespace_remains_unknown_not_false() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    approve(
        execute(
            &f,
            &repo,
            f.request("T1", "501", 1, "E01\n", Some("E01011A\n")),
        )
        .0,
    );
    for (unit, q) in [("501", 2), ("502", 1)] {
        let (result, sink) = execute(
            &f,
            &repo,
            f.request("T2", unit, q, "E01\n", Some("E01012A\n")),
        );
        let HistoricalValidationOutcome::ValidationOnly(outcome) = result else {
            panic!("unknown cannot approve")
        };
        assert_eq!(outcome.status, RunStatus::CompletedValid);
        assert_eq!(
            outcome.summary.completeness(),
            ValidationCompleteness::Partial
        );
        assert!(sink.errors().is_empty());
    }
}
#[test]
fn independent_local_violation_preserves_positive_but_invalid_operand_does_not() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    for (row, positive) in [("E01011X\n", true), ("E01019A\n", false)] {
        let (result, _) = execute(&f, &repo, f.request("T1", "501", 1, "E01\n", Some(row)));
        let HistoricalValidationOutcome::ValidationOnly(outcome) = result else {
            panic!("invalid run cannot approve")
        };
        assert_eq!(outcome.status, RunStatus::CompletedInvalid);
        let control = &outcome.summary.full_validation.as_ref().unwrap().controls[0];
        assert_eq!(control.satisfied, u64::from(positive));
        assert_eq!(control.unknown, u64::from(!positive));
    }
}

/// T-UR-081: a row refused for its duplicated key attests nothing.
#[test]
fn a_row_with_a_duplicate_key_is_not_a_historical_witness() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    for (rows, proven) in [
        ("E01012A\nE01011A\n", false),
        ("E01012A\nE01011A\nE01021A\n", true),
        ("E01011A\nE01012A\n", true),
    ] {
        let (result, sink) = execute(&f, &repo, f.request("T1", "501", 1, "E01\n", Some(rows)));
        let HistoricalValidationOutcome::ValidationOnly(outcome) = result else {
            panic!("invalid run cannot approve")
        };
        assert_eq!(outcome.status, RunStatus::CompletedInvalid);
        assert_eq!(sink.errors().len(), 1, "{:?}", sink.errors());
        assert_eq!(sink.errors()[0].line_number, 2);
        let control = &outcome.summary.full_validation.as_ref().unwrap().controls[0];
        assert_eq!(control.satisfied, u64::from(proven), "{rows}");
        assert_eq!(control.unknown, u64::from(!proven), "{rows}");
        assert_eq!(
            outcome.summary.completeness() == ValidationCompleteness::Partial,
            !proven
        );
    }
}

#[test]
fn compiler_binds_semantics_and_rejects_unsupported_historical_operations() {
    let baseline = model();
    let compiled = SchemaCompiler
        .compile_historical_snapshot(raw(baseline.clone()), &[])
        .unwrap();
    assert_eq!(compiled.history_existence().len(), 1);
    let plan = &compiled.history_existence()[0];
    assert_eq!(plan.equality_bytes(), b"1");
    assert_eq!(plan.operand_index(), 2);
    assert_eq!(plan.source_dependencies(), &[0]);
    let mut changed = baseline.clone();
    changed["traces"][0]["rules"][0]["assertions"][0]["predicate"]["eq"]["value"] = json!("2");
    let other = SchemaCompiler
        .compile_historical_snapshot(raw(changed), &[])
        .unwrap();
    assert_ne!(
        plan.definition_hash(),
        other.history_existence()[0].definition_hash()
    );
    for mutation in 0..4 {
        let mut v = baseline.clone();
        match mutation {
            0 => {
                let p = v["traces"][0]["rules"][0]["assertions"][0]["predicate"]["eq"].take();
                v["traces"][0]["rules"][0]["assertions"][0]["predicate"] = json!({"ne":p});
            }
            1 => v["traces"][0]["joins"][0]["cardinality"] = json!("zero_or_one"),
            2 => v["traces"][0]["joins"][0]["namespace_parameters"] = json!([]),
            3 => v["traces"][0]["rules"] = json!([]),
            _ => unreachable!(),
        }
        assert!(
            SchemaCompiler
                .compile_historical_snapshot(raw(v), &[])
                .is_err(),
            "mutation {mutation}"
        );
    }
    assert!(SchemaCompiler.compile(raw(baseline)).is_err());
    let fixture = Fixture::new();
    assert!(fixture.registry.resolve_historical_audit(&key()).is_err());
}

#[test]
fn invalid_when_dependency_does_not_mask_an_independent_rule_on_the_same_join() {
    let mut v = model();
    let mut gate = v["traces"][1]["fields"][3].clone();
    gate["id"] = json!("gate");
    gate["physical"]["start"] = json!(4);
    v["traces"][0]["record_length"] = json!(4);
    v["traces"][0]["fields"].as_array_mut().unwrap().push(gate);
    let mut conditional = v["traces"][0]["rules"][0].clone();
    conditional["id"] = json!("conditional-initial");
    conditional["when"] = json!({"eq":{"ref":{"field":"gate"},"value":"A"}});
    v["traces"][0]["rules"]
        .as_array_mut()
        .unwrap()
        .push(conditional);
    let f = Fixture::with_model(v);
    let (_dir, repo) = archive();
    let (outcome, _) = execute(
        &f,
        &repo,
        f.request("dependency", "501", 1, "E01X\n", Some("E01011A\n")),
    );
    let HistoricalValidationOutcome::ValidationOnly(outcome) = outcome else {
        panic!("invalid gate cannot approve")
    };
    let controls = &outcome.summary.full_validation.unwrap().controls;
    assert_eq!(
        controls
            .iter()
            .find(|c| c.rule_id == "initial-required")
            .unwrap()
            .satisfied,
        1
    );
    assert_eq!(
        controls
            .iter()
            .find(|c| c.rule_id == "conditional-initial")
            .unwrap()
            .unknown,
        1
    );
}

#[test]
fn incompatible_schema_or_predicate_never_uses_old_positives_as_proof() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    approve(
        execute(
            &f,
            &repo,
            f.request("T1", "501", 1, "E01\n", Some("E01011A\n")),
        )
        .0,
    );
    let mut changed = model();
    changed["traces"][0]["rules"][0]["assertions"][0]["predicate"]["eq"]["value"] = json!("2");
    let other = Fixture::with_model(changed);
    let mut request = other.request("T2", "501", 2, "E01\n", None);
    request.proceed_consent = Some(
        MissingTraceProceedConsent::new(vec![TraceId("T".into())], FixedClock.now().into())
            .unwrap(),
    );
    let (outcome, sink) = execute(&other, &repo, request);
    let HistoricalValidationOutcome::ValidationOnly(outcome) = outcome else {
        panic!("incompatible history must not approve")
    };
    assert!(sink.errors().is_empty());
    assert_eq!(
        outcome.summary.completeness(),
        ValidationCompleteness::Partial
    );
    assert_eq!(
        outcome.summary.full_validation.unwrap().controls[0].unknown,
        1
    );
}

#[test]
fn approved_identity_inventory_without_predicate_facts_is_an_explicit_gap() {
    let f = Fixture::new();
    let (_original_dir, original) = archive();
    approve(
        execute(
            &f,
            &original,
            f.request("T1", "501", 1, "E01\n", Some("E01011A\n")),
        )
        .0,
    );
    let ns = PersistenceNamespace::new(vec![(
        "sending_ulss".into(),
        NamespaceValue::String("501".into()),
    )])
    .unwrap();
    let stored = original
        .load_snapshot(&ns, SnapshotRevision::new(1))
        .unwrap()
        .unwrap();
    // Preserve authentic approved source/tokens, deliberately publish via the
    // older constructor with no fact inventory. PK presence proves no Eq fact.
    let legacy = HistoricalSnapshot::new(
        stored.revision(),
        stored.source().clone(),
        stored.identities().to_vec(),
    )
    .unwrap();
    let (_dir, repo) = archive();
    let mut tx = repo.begin_transaction(&ns, None).unwrap();
    tx.stage_snapshot(&legacy).unwrap();
    tx.commit().unwrap();
    let mut request = f.request("T2", "501", 2, "E01\n", None);
    request.proceed_consent = Some(
        MissingTraceProceedConsent::new(vec![TraceId("T".into())], FixedClock.now().into())
            .unwrap(),
    );
    let (outcome, sink) = execute(&f, &repo, request);
    let HistoricalValidationOutcome::ValidationOnly(outcome) = outcome else {
        panic!("legacy tokens are not facts")
    };
    assert!(sink.errors().is_empty());
    assert_eq!(
        outcome.summary.completeness(),
        ValidationCompleteness::Partial
    );
    assert_eq!(
        outcome.summary.full_validation.unwrap().controls[0].unknown,
        1
    );
    assert_eq!(
        repo.current_generation(&ns).unwrap(),
        Some(SnapshotRevision::new(1))
    );
}

#[test]
fn approved_annulment_t2_requires_another_initial_t3_and_allows_reactivation() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let mut t1 = f.request("T1", "501", 1, "E01\n", Some("E01011A\n"));
    t1.origins.push(f.origin());
    approve(execute(&f, &repo, t1).0);
    approve(execute(&f, &repo, f.request("T2", "501", 2, "", Some(""))).0);
    let (result, sink) = execute(
        &f,
        &repo,
        f.request("T3-invalid", "501", 3, "E01\n", Some("E01022A\n")),
    );
    let HistoricalValidationOutcome::ValidationOnly(o) = result else {
        panic!("annulled witness survived")
    };
    assert_eq!(o.status, RunStatus::CompletedInvalid);
    assert!(
        sink.errors()
            .iter()
            .any(|e| e.code.as_symbol().unwrap() == "E_SYNTHETIC_INITIAL_HISTORY")
    );
    approve(
        execute(
            &f,
            &repo,
            f.request("T3", "501", 3, "E01\n", Some("E01011A\nE01022A\n")),
        )
        .0,
    );
}
#[test]
fn another_valid_initial_survives_and_missing_period_never_proves_false() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let mut t1 = f.request("T1", "501", 1, "E01\n", Some("E01011A\nE01021A\n"));
    t1.origins.push(f.origin());
    approve(execute(&f, &repo, t1).0);
    let (result, _) = execute(
        &f,
        &repo,
        f.request("T3-gap", "501", 3, "E01\n", Some("E01022A\n")),
    );
    let HistoricalValidationOutcome::ValidationOnly(o) = result else {
        panic!("gap cannot approve")
    };
    assert_eq!(o.status, RunStatus::CompletedValid);
    assert_eq!(o.summary.completeness(), ValidationCompleteness::Partial);
    approve(
        execute(
            &f,
            &repo,
            f.request("T2", "501", 2, "E01\n", Some("E01021A\n")),
        )
        .0,
    );
}
/// HX05 (T-UR-149): two initial evaluations of one event, with their own
/// record keys, sent in either order. The event is proven the same way, both
/// rows are kept, and each one alone goes on proving it.
#[test]
fn two_initials_prove_the_event_in_either_order_and_keep_their_own_keys() {
    let ns = PersistenceNamespace::new(vec![(
        "sending_ulss".into(),
        NamespaceValue::String("501".into()),
    )])
    .unwrap();
    let mut stored = Vec::new();
    for rows in ["E01011A\nE01021A\n", "E01021A\nE01011A\n"] {
        let f = Fixture::new();
        let (_dir, repo) = archive();
        let mut t1 = f.request("T1", "501", 1, "E01\n", Some(rows));
        t1.origins.push(f.origin());
        let (result, sink) = execute(&f, &repo, t1);
        assert!(sink.errors().is_empty(), "{rows}: {:?}", sink.errors());
        let HistoricalValidationOutcome::Preview(preview) = &result else {
            panic!("{rows}: the event was not proven")
        };
        let summary = &preview.outcome().summary;
        assert_eq!(summary.completeness(), ValidationCompleteness::Complete);
        let control = &summary.full_validation.as_ref().unwrap().controls[0];
        assert_eq!(
            (control.satisfied, control.violations, control.unknown),
            (1, 0, 0),
            "{rows}"
        );
        // The owner row and the two evaluations: no key replaced the other.
        let mut records: Vec<_> = preview
            .snapshot()
            .identities()
            .iter()
            .map(|record| serde_json::to_string(record.identity()).unwrap())
            .collect();
        records.sort();
        records.dedup();
        assert_eq!(records.len(), 3, "{rows}");
        stored.push(records);
        approve(result);
        let facts = repo
            .load_history_facts(&ns, SnapshotRevision::new(1))
            .unwrap()
            .unwrap();
        assert_eq!(facts.batches()[0].fact_count(), 2, "{rows}");
        // The next submission holds the whole trace: either row may stop being
        // an initial evaluation, not both.
        for (n, corrected, proven) in [
            (1, "E01012A\nE01021A\n", true),
            (2, "E01011A\nE01022A\n", true),
            (3, "E01012A\nE01022A\n", false),
        ] {
            let request = f.request(&format!("T2-{n}"), "501", 2, "E01\n", Some(corrected));
            let (result, sink) = execute(&f, &repo, request);
            let codes: Vec<_> = sink
                .errors()
                .iter()
                .map(|e| e.code.as_symbol().unwrap())
                .collect();
            let expected: &[&str] = if proven {
                &[]
            } else {
                &["E_SYNTHETIC_INITIAL_HISTORY"]
            };
            assert_eq!(codes, expected, "{rows} then {corrected}");
            assert_eq!(
                matches!(result, HistoricalValidationOutcome::Preview(_)),
                proven,
                "{rows} then {corrected}"
            );
        }
    }
    assert_eq!(stored[0], stored[1], "the same records in either order");
}
#[test]
fn historical_identity_does_not_reset_at_year_boundary() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    approve(
        execute(
            &f,
            &repo,
            f.request("T4", "501", 4, "E01\n", Some("E01011A\n")),
        )
        .0,
    );
    let mut next = f.request("next-year", "501", 1, "E01\n", None);
    next.validation
        .parameters
        .insert("year".into(), NamespaceValue::Integer(2027));
    next.proceed_consent = Some(
        MissingTraceProceedConsent::new(
            vec![TraceId("T".into())],
            chrono::DateTime::parse_from_rfc3339("2027-01-01T00:00:00Z")
                .unwrap()
                .to_utc(),
        )
        .unwrap(),
    );
    approve(execute(&f, &repo, next).0);
}
#[test]
fn missing_trace_needs_consent_before_history_or_input_access() {
    let f = Fixture::new();
    let request = f.request("T1", "501", 1, "E01\n", None);
    fs::remove_file(f.dir.path().join("O.dat")).unwrap();
    let repository = InMemoryPersistenceRepository::default(); // no key audit: any history read would fail
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let result = HistoricalValidationService::new(&f.service, &repository, &protector)
        .validate_snapshot(
            request,
            &mut VecSink::default(),
            &mut Audit,
            &mut |_| {},
            &CancellationToken::default(),
        );
    assert!(matches!(
        result,
        Err(HistoricalValidationError::Approval(
            SessionApprovalError::Rejected(SessionRejection::MissingProceedConsent)
        ))
    ));
}
#[test]
fn cancellation_and_error_budget_never_publish_facts() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let token = CancellationToken::default();
    let mut sink = VecSink::default();
    let result = HistoricalValidationService::new(&f.service, &repo, &protector)
        .validate_snapshot(
            f.request("cancel", "501", 1, "E01\n", Some("E01011A\n")),
            &mut sink,
            &mut Audit,
            &mut |e| {
                if matches!(e, ProgressEvent::TraceStarted { .. }) {
                    token.cancel();
                }
            },
            &token,
        )
        .unwrap();
    let HistoricalValidationOutcome::ValidationOnly(o) = result else {
        panic!("cancelled preview")
    };
    assert_eq!(o.status, RunStatus::Cancelled);
    let mut request = f.request("budget", "501", 1, "bad\n", Some("E01011A\n"));
    request.validation.validation.options.max_errors = Some(1);
    let (result, sink) = execute(&f, &repo, request);
    let HistoricalValidationOutcome::ValidationOnly(o) = result else {
        panic!("truncated preview")
    };
    assert!(o.summary.truncated);
    assert_eq!(sink.errors().len(), 1);
    let ns = PersistenceNamespace::new(vec![(
        "sending_ulss".into(),
        NamespaceValue::String("501".into()),
    )])
    .unwrap();
    assert_eq!(repo.current_generation(&ns).unwrap(), None);
}
#[test]
fn pass_two_and_approval_do_not_reopen_the_input_paths() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let result = HistoricalValidationService::new(&f.service, &repo, &protector)
        .validate_snapshot(
            f.request("T1", "501", 1, "E01\n", Some("E01011A\n")),
            &mut VecSink::default(),
            &mut Audit,
            &mut |e| {
                if e == ProgressEvent::PhaseStarted(ValidationPhase::CrossRecordValidation) {
                    for id in ["O", "T"] {
                        fs::remove_file(f.dir.path().join(format!("{id}.dat"))).unwrap();
                    }
                }
            },
            &CancellationToken::default(),
        )
        .unwrap();
    assert!(!f.dir.path().join("O.dat").exists());
    approve(result);
}
#[test]
fn report_abort_cas_and_repeat_approval_preserve_the_exact_unit() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let (result, _) = execute(
        &f,
        &repo,
        f.request("abort", "501", 1, "E01\n", Some("E01011A\n")),
    );
    let HistoricalValidationOutcome::Preview(mut abort) = result else {
        panic!("preview")
    };
    assert!(matches!(
        abort.approve_commit(&CancellationToken::default(), |_, _, _| Err(
            ReportError::Write(std::io::Error::other("synthetic report failure"))
        )),
        Err(SessionApprovalError::Report(_))
    ));
    abort.cancel().unwrap();
    assert!(matches!(
        abort.approve_commit(&CancellationToken::default(), |_, _, _| Ok(())),
        Err(SessionApprovalError::Cancelled)
    ));
    let (first, _) = execute(
        &f,
        &repo,
        f.request("one", "501", 1, "E01\n", Some("E01011A\n")),
    );
    let (second, _) = execute(
        &f,
        &repo,
        f.request("two", "501", 1, "E01\n", Some("E01011A\n")),
    );
    let HistoricalValidationOutcome::Preview(mut first) = first else {
        panic!("preview")
    };
    let HistoricalValidationOutcome::Preview(mut second) = second else {
        panic!("preview")
    };
    let receipt = first
        .approve_commit(&CancellationToken::default(), |_, _, _| Ok(()))
        .unwrap();
    assert_eq!(
        first
            .approve_commit(&CancellationToken::default(), |_, _, _| panic!(
                "replay must not republish reports"
            ))
            .unwrap(),
        receipt
    );
    assert!(matches!(
        second.approve_commit(&CancellationToken::default(), |_, _, _| Ok(())),
        Err(SessionApprovalError::Persistence(
            PersistenceError::GenerationConflict { .. }
        ))
    ));
    let ns = PersistenceNamespace::new(vec![(
        "sending_ulss".into(),
        NamespaceValue::String("501".into()),
    )])
    .unwrap();
    assert_eq!(
        repo.current_generation(&ns).unwrap(),
        Some(SnapshotRevision::new(1))
    );
    assert!(
        repo.load_history_facts(&ns, SnapshotRevision::new(2))
            .unwrap()
            .is_none()
    );
}
#[test]
fn replay_reconstructs_original_origins_after_later_approved_attestations() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    approve(
        execute(
            &f,
            &repo,
            f.request("T1", "501", 1, "E01\n", Some("E01011A\n")),
        )
        .0,
    );
    let mut later = f.request("T2", "501", 2, "E01\n", Some("E01011A\n"));
    later.origins.push(f.origin());
    approve(execute(&f, &repo, later).0);
    // T1 originally had no origin. Reconstructing its candidate with T2's C1
    // claim would change its authenticated batch and wrongly reject replay.
    let (replayed, _) = execute(
        &f,
        &repo,
        f.request("T1", "501", 1, "E01\n", Some("E01011A\n")),
    );
    approve(replayed);
    let ns = PersistenceNamespace::new(vec![(
        "sending_ulss".into(),
        NamespaceValue::String("501".into()),
    )])
    .unwrap();
    assert_eq!(
        repo.current_generation(&ns).unwrap(),
        Some(SnapshotRevision::new(2))
    );
}

#[test]
fn a_new_backdated_snapshot_cannot_read_future_facts_or_replace_live_state() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    approve(
        execute(
            &f,
            &repo,
            f.request("T2", "501", 2, "E01\n", Some("E01011A\n")),
        )
        .0,
    );
    let mut request = f.request("new-T1", "501", 1, "E01\n", Some("E01011A\n"));
    if let ValidationScope::Flow(flow) = &mut request.validation.validation.scope {
        for input in &mut flow.traces {
            input.source = InputSource::Path(f.dir.path().join("must-not-open"));
        }
    }
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    assert!(matches!(
        HistoricalValidationService::new(&f.service, &repo, &protector).validate_snapshot(
            request,
            &mut VecSink::default(),
            &mut Audit,
            &mut |_| {},
            &CancellationToken::default()
        ),
        Err(HistoricalValidationError::InvalidRequest)
    ));
}
#[test]
fn persisted_fact_tampering_is_technical_even_with_a_current_positive() {
    for mutation in [
        "DELETE FROM history_batches",
        "UPDATE history_batches SET record_proof=zeroblob(32)",
        "DELETE FROM snapshot_manifests",
    ] {
        let f = Fixture::new();
        let (dir, repo) = archive();
        approve(
            execute(
                &f,
                &repo,
                f.request("T1", "501", 1, "E01\n", Some("E01011A\n")),
            )
            .0,
        );
        let connection = rusqlite::Connection::open(dir.path().join("archive/lintra.db")).unwrap();
        connection.execute_batch(mutation).unwrap();
        drop(connection);
        let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
        let result = HistoricalValidationService::new(&f.service, &repo, &protector)
            .validate_snapshot(
                f.request("T2", "501", 2, "E01\n", Some("E01011A\n")),
                &mut VecSink::default(),
                &mut Audit,
                &mut |_| {},
                &CancellationToken::default(),
            );
        assert!(
            matches!(
                result,
                Err(HistoricalValidationError::Persistence(
                    PersistenceError::CorruptStorage
                ))
            ),
            "{mutation}"
        );
    }
}
#[test]
fn facts_and_documents_never_persist_raw_event_rows_or_key_material() {
    let f = Fixture::new();
    let (dir, repo) = archive();
    let mut request = f.request("T1", "501", 1, "E01\n", Some("E01011A\n"));
    request.origins.push(f.origin());
    approve(execute(&f, &repo, request).0);
    drop(repo);
    let bytes = fs::read(dir.path().join("archive/lintra.db")).unwrap();
    let holds = |marker: &[u8]| bytes.windows(marker.len()).any(|w| w == marker);
    // T-UR-150: the document as it is, a part of it, and as serde would write
    // its bytes.
    let numbers = serde_json::to_vec(ORIGIN_DOCUMENT).unwrap();
    for marker in [
        b"E01".as_slice(),
        b"E01011A",
        &[0xaa; 32],
        ORIGIN_DOCUMENT,
        b"synthetic document",
        &numbers[1..numbers.len() - 1],
    ] {
        assert!(!holds(marker), "{}", String::from_utf8_lossy(marker));
    }
    // What the attestation does keep: the digest, the reference, who and when.
    let digest = Sha256Digest(Sha256::digest(ORIGIN_DOCUMENT).into());
    for kept in [
        serde_json::to_vec(&digest).unwrap(),
        b"public-synthetic-origin".to_vec(),
        b"synthetic-reviewer".to_vec(),
        b"2026-01-01T00:00:00Z".to_vec(),
    ] {
        assert!(holds(&kept), "{}", String::from_utf8_lossy(&kept));
    }
}

#[test]
fn full_cad_candidate_compiles_83_source_fields_without_filler() {
    let v: Value = serde_json::from_str(include_str!(
        "../schemas/operational/CAD/2024-06.runtime-candidate.1/flow.json"
    ))
    .unwrap();
    assert_eq!(
        v["traces"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["fields"].as_array().unwrap().len())
            .sum::<usize>(),
        83
    );
    assert!(
        v["traces"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|t| t["fields"].as_array().unwrap())
            .all(|f| f["id"].as_str().unwrap().contains('.'))
    );
    let compiled = SchemaCompiler
        .compile_historical_snapshot(raw(v), &[])
        .unwrap();
    assert_eq!(compiled.profile().trace_ids().len(), 5);
    assert_eq!(compiled.history_existence().len(), 1);
}

#[test]
fn absent_source_in_explicit_snapshot_is_preserved_with_consent() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let mut request = f.request("T1", "501", 1, "", Some("E01011A\n"));
    let ValidationScope::Flow(input) = &mut request.validation.validation.scope else {
        unreachable!()
    };
    input.traces.retain(|t| t.trace_id.0 != "O");
    request.proceed_consent = Some(
        MissingTraceProceedConsent::new(
            vec![TraceId("O".into())],
            chrono::DateTime::parse_from_rfc3339("2026-01-01T00:00:00Z")
                .unwrap()
                .to_utc(),
        )
        .unwrap(),
    );
    let (result, _) = execute(&f, &repo, request);
    approve(result);
}

/// U-CAD-03: the read-only preflight binds archive, key and namespace exactly
/// as the run does, and reports the generation the run will observe.
#[test]
fn snapshot_preflight_reports_the_base_the_run_observes_and_writes_nothing() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let service = HistoricalValidationService::new(&f.service, &repo, &protector);
    let request = f.request("T1", "501", 1, "E01\n", Some("E01011A\n"));
    let parameters = request.validation.parameters.clone();
    let check = |parameters: &BTreeMap<String, NamespaceValue>, id: &str| {
        service.preflight_snapshot(&key(), parameters, id)
    };
    let first = check(&parameters, "T1").unwrap();
    assert_eq!(
        (first.base_generation, first.year, first.quarter),
        (None, 2026, 1)
    );
    // Preflight twice: still nothing written for the namespace.
    assert_eq!(check(&parameters, "T1").unwrap(), first);
    let (outcome, _) = execute(&f, &repo, request);
    let HistoricalValidationOutcome::Preview(preview) = &outcome else {
        panic!("expected real preview")
    };
    assert_eq!(preview.review().base_generation(), first.base_generation);
    approve(outcome);
    let request = f.request("T2", "501", 2, "E01\n", Some("E01011A\n"));
    let second = check(&request.validation.parameters, "T2").unwrap();
    assert_eq!(second.base_generation, Some(SnapshotRevision::new(1)));
    assert_eq!(second.quarter, 2);
    let (outcome, _) = execute(&f, &repo, request);
    let HistoricalValidationOutcome::Preview(preview) = &outcome else {
        panic!("expected real preview")
    };
    assert_eq!(preview.review().base_generation(), second.base_generation);
    // Another namespace has its own, still empty, history line.
    let other = f.request("T3", "502", 1, "E01\n", None);
    assert_eq!(
        check(&other.validation.parameters, "T3")
            .unwrap()
            .base_generation,
        None
    );
}

#[test]
fn snapshot_preflight_rejects_a_foreign_key_and_bindings_the_run_rejects() {
    struct Other;
    impl PersistenceKeyProvider for Other {
        fn resolve(&self, _: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
            Ok(Arc::new(PersistenceKey::new(vec![0xbb; 32])?))
        }
    }
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let good = f
        .request("T1", "501", 1, "E01\n", None)
        .validation
        .parameters;
    // Same Key ID, other 32 bytes: the archive audit refuses it.
    let foreign = IdentityProtector::preflight(Some(KEY), &Other, None).unwrap();
    assert!(matches!(
        HistoricalValidationService::new(&f.service, &repo, &foreign).preflight_snapshot(
            &key(),
            &good,
            "T1"
        ),
        Err(HistoricalValidationError::Protection(
            ProtectionError::KeyMismatch
        ))
    ));
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let service = HistoricalValidationService::new(&f.service, &repo, &protector);
    for id in ["", " T1", "T1 "] {
        assert!(matches!(
            service.preflight_snapshot(&key(), &good, id),
            Err(HistoricalValidationError::InvalidRequest)
        ));
    }
    let mut unknown = good.clone();
    unknown.insert("unknown".into(), NamespaceValue::Integer(1));
    let mut retyped = good.clone();
    retyped.insert("year".into(), NamespaceValue::String("2026".into()));
    let mut missing = good.clone();
    missing.remove("quarter");
    for parameters in [unknown, retyped, missing] {
        assert!(matches!(
            service.preflight_snapshot(&key(), &parameters, "T1"),
            Err(HistoricalValidationError::Approval(_))
        ));
    }
    let foreign_schema = SchemaKey {
        flow_id: FlowId("HISTORY-SYNTHETIC".into()),
        version: SchemaVersion("v2".into()),
    };
    assert!(matches!(
        service.preflight_snapshot(&foreign_schema, &good, "T1"),
        Err(HistoricalValidationError::Resolution(_))
    ));
}

/// The ID of an approved session names that session only: with another period
/// it never opens the replay frontier, nor any input.
#[test]
fn an_approved_id_with_another_period_is_refused_before_any_input() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let mut second = f.request("T2", "501", 2, "E01\n", Some("E01011A\n"));
    second.origins.push(f.origin());
    approve(execute(&f, &repo, second).0);
    approve(
        execute(
            &f,
            &repo,
            f.request("T3", "501", 3, "E01\n", Some("E01011A\n")),
        )
        .0,
    );
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    for quarter in [1, 2, 4] {
        let mut request = f.request("T3", "501", quarter, "E01\n", Some("E01012A\n"));
        if let ValidationScope::Flow(flow) = &mut request.validation.validation.scope {
            for input in &mut flow.traces {
                input.source = InputSource::Path(f.dir.path().join("must-not-open"));
            }
        }
        let mut sink = VecSink::default();
        let result = HistoricalValidationService::new(&f.service, &repo, &protector)
            .validate_snapshot(
                request,
                &mut sink,
                &mut Audit,
                &mut |_| {},
                &CancellationToken::default(),
            );
        assert!(matches!(
            result,
            Err(HistoricalValidationError::Approval(
                SessionApprovalError::Rejected(SessionRejection::ApprovedSessionImmutable)
            ))
        ));
        assert!(sink.errors().is_empty() && sink.summaries().is_empty());
    }
    // The exact session still replays on its own frontier.
    approve(
        execute(
            &f,
            &repo,
            f.request("T3", "501", 3, "E01\n", Some("E01011A\n")),
        )
        .0,
    );
}

/// An attestation built from a listed entity keeps its namespace: the same
/// logical bytes in another organisation are another entity.
#[test]
fn a_listed_origin_cannot_be_attested_in_another_namespace() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let service = HistoricalValidationService::new(&f.service, &repo, &protector);
    let run = |unit: &str, origins: Vec<HistoricalOriginAttestation>| {
        let mut request = f.request("T1", unit, 1, "E01\n", Some("E01012A\n"));
        request.origins = origins;
        let mut missing = vec![];
        let result = service.validate_snapshot_with_missing_origins(
            request,
            &mut VecSink::default(),
            &mut Audit,
            &mut |_| {},
            &CancellationToken::default(),
            &mut missing,
        );
        (result, missing)
    };
    let missing = run("501", vec![]).1;
    assert_eq!(missing.len(), 1);
    let document = b"Synthetic Q1 document about the 501 entity only";
    // T-UR-045: a time no calendar date can hold is refused, never a panic.
    for seconds in [10_000_000_000_000, 253_402_300_800] {
        let Some(time) = UNIX_EPOCH.checked_add(std::time::Duration::from_secs(seconds)) else {
            continue;
        };
        assert!(
            missing[0]
                .attest(
                    2026,
                    1,
                    "synthetic-501".into(),
                    "synthetic-reviewer".into(),
                    time,
                    document,
                    Sha256Digest(Sha256::digest(document).into()),
                )
                .is_err()
        );
    }
    // T-UR-063: an ID the archive could not store is refused before the inputs.
    let mut request = f.request("A\tB", "501", 1, "E01\n", Some("E01012A\n"));
    let ValidationScope::Flow(flow) = &mut request.validation.validation.scope else {
        unreachable!()
    };
    for input in &mut flow.traces {
        input.source = InputSource::Path("assente.txt".into());
    }
    assert!(matches!(
        service.validate_snapshot(
            request,
            &mut VecSink::default(),
            &mut Audit,
            &mut |_| {},
            &CancellationToken::default(),
        ),
        Err(HistoricalValidationError::InvalidRequest)
    ));
    let attestation = missing[0]
        .attest(
            2026,
            1,
            "synthetic-501".into(),
            "synthetic-reviewer".into(),
            UNIX_EPOCH,
            document,
            Sha256Digest(Sha256::digest(document).into()),
        )
        .unwrap();
    assert!(matches!(
        run("502", vec![attestation.clone()]).0,
        Err(HistoricalValidationError::InvalidRequest)
    ));
    // Without it 502 stays Unknown; in 501 it still proves the absence.
    for (unit, origins, status) in [
        ("502", vec![], RunStatus::CompletedValid),
        ("501", vec![attestation], RunStatus::CompletedInvalid),
    ] {
        let Ok(HistoricalValidationOutcome::ValidationOnly(outcome)) = run(unit, origins).0 else {
            panic!("no preview expected")
        };
        assert_eq!(outcome.status, status);
        assert_eq!(
            outcome.summary.completeness() == ValidationCompleteness::Complete,
            unit == "501"
        );
    }
}

/// T-UR-022: a snapshot approved for a scope other than its namespace could
/// never be read back as history, so such a profile does not compile, alone or
/// as another version of the group.
#[test]
fn history_needs_the_approval_scope_on_the_namespace_parameters() {
    let mut split = model();
    split["parameters"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"site","type":"string","allowed_values":["A"]}));
    split["persistence_policy"]["snapshot"]["scope_parameters"] = json!(["site"]);
    let refused = |current: &Value, others: &[RawFlowSchema]| {
        SchemaCompiler
            .compile_historical_snapshot(raw(current.clone()), others)
            .err()
            .unwrap()
            .issues
            .iter()
            .any(|issue| issue.message.contains("ambito e organizzazione"))
    };
    assert!(refused(&split, &[]));
    assert!(refused(&model(), &[raw(split.clone())]));
    let mut wider = split.clone();
    wider["persistence_policy"]["snapshot"]["scope_parameters"] = json!(["sending_ulss", "site"]);
    assert!(refused(&wider, &[]));
    // A profile that never reads history back is not concerned.
    for part in ["joins", "rules"] {
        split["traces"][0][part] = json!([]);
    }
    split["required_capabilities"]
        .as_array_mut()
        .unwrap()
        .retain(|c| c != "history.existence.v1" && !c.as_str().unwrap().starts_with("joins"));
    SchemaCompiler
        .compile_persistence_profile(&raw(split), &[])
        .unwrap();
}

type Hook<'a> = Option<Box<dyn FnOnce() + 'a>>;
/// Records the audit and runs one action inside each callback of the caller.
#[derive(Default)]
struct Hooked<'a> {
    diffs: Vec<Value>,
    summary: Option<HistoricalAuditSummary>,
    on_diff: Hook<'a>,
    on_audit: Hook<'a>,
}
impl HistoricalAuditSink for Hooked<'_> {
    fn on_diff(&mut self, diff: &HistoricalDiff) -> Result<(), ReportError> {
        self.diffs.push(serde_json::to_value(diff).unwrap());
        if let Some(hook) = self.on_diff.take() {
            hook();
        }
        Ok(())
    }
    fn on_summary(&mut self, summary: &HistoricalAuditSummary) -> Result<(), ReportError> {
        self.summary = Some(summary.clone());
        if let Some(hook) = self.on_audit.take() {
            hook();
        }
        Ok(())
    }
}
struct CancelAtSummary<'a>(&'a CancellationToken);
impl ValidationSink for CancelAtSummary<'_> {
    fn on_error(&mut self, _: &ValidationError) -> Result<(), ReportError> {
        Ok(())
    }
    fn on_summary(&mut self, _: &ValidationSummary) -> Result<(), ReportError> {
        self.0.cancel();
        Ok(())
    }
}
fn attempt<'r>(
    f: &Fixture,
    repo: &'r SQLitePersistenceAdapter,
    request: HistoricalSnapshotValidationRequest,
    sink: &mut dyn ValidationSink,
    audit: &mut Hooked<'_>,
    token: &CancellationToken,
) -> Result<HistoricalValidationOutcome<'r>, HistoricalValidationError> {
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    HistoricalValidationService::new(&f.service, repo, &protector).validate_snapshot(
        request,
        sink,
        audit,
        &mut |_| {},
        token,
    )
}
fn unit_501() -> PersistenceNamespace {
    PersistenceNamespace::new(vec![(
        "sending_ulss".into(),
        NamespaceValue::String("501".into()),
    )])
    .unwrap()
}

/// T-UR-043, T-UR-049: a run cancelled inside a callback is cancelled for its
/// caller, and a base moved inside one is a conflict. Neither has a preview.
#[test]
fn callbacks_that_cancel_or_move_the_base_leave_no_preview() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let request = |id: &str| f.request(id, "501", 1, "E01\n", Some("E01011A\n"));
    let token = CancellationToken::default();
    let mut audit = Hooked {
        on_diff: Some(Box::new(|| token.cancel())),
        ..Default::default()
    };
    let outcome = attempt(
        &f,
        &repo,
        request("diff"),
        &mut VecSink::default(),
        &mut audit,
        &token,
    );
    assert!(matches!(outcome, Err(HistoricalValidationError::Cancelled)));
    assert_eq!(audit.diffs.len(), 1);
    let token = CancellationToken::default();
    let outcome = attempt(
        &f,
        &repo,
        request("summary"),
        &mut CancelAtSummary(&token),
        &mut Hooked::default(),
        &token,
    );
    assert!(matches!(outcome, Err(HistoricalValidationError::Cancelled)));
    let concurrent = execute(&f, &repo, request("concurrent")).0;
    let mut audit = Hooked {
        on_audit: Some(Box::new(|| approve(concurrent))),
        ..Default::default()
    };
    let outcome = attempt(
        &f,
        &repo,
        request("overtaken"),
        &mut VecSink::default(),
        &mut audit,
        &CancellationToken::default(),
    );
    assert!(matches!(
        outcome,
        Err(HistoricalValidationError::Persistence(
            PersistenceError::GenerationConflict { .. }
        ))
    ));
    assert_eq!(
        repo.current_generation(&unit_501()).unwrap(),
        Some(SnapshotRevision::new(1))
    );
}

/// T-UR-046: the replay of an approved session shows the audit and the base of
/// its approval, alone in the archive and after a later empty session.
#[test]
fn an_exact_replay_is_audited_on_the_base_it_was_approved_on() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let run = |id: &str, quarter, owner: &str, target: &str| {
        let mut audit = Hooked::default();
        let outcome = attempt(
            &f,
            &repo,
            f.request(id, "501", quarter, owner, Some(target)),
            &mut VecSink::default(),
            &mut audit,
            &CancellationToken::default(),
        )
        .unwrap();
        let HistoricalValidationOutcome::Preview(preview) = outcome else {
            panic!("preview expected")
        };
        (preview, audit.diffs, audit.summary.unwrap())
    };
    let (mut first, diffs, summary) = run("T1", 1, "E01\n", "E01011A\n");
    assert_eq!(summary.counts.inserted, 2);
    let review = first.review();
    first
        .approve_reviewed(&review, &CancellationToken::default(), |_, _, _| Ok(()))
        .unwrap();
    let replayed = || {
        let (replay, again, repeated) = run("T1", 1, "E01\n", "E01011A\n");
        assert_eq!(replay.state(), Some(SessionState::ApprovedImmutable));
        assert_eq!(replay.review().base_generation(), None);
        assert_eq!(
            replay.review().candidate_revision(),
            review.candidate_revision()
        );
        assert_eq!(again, diffs);
        assert_eq!(repeated.counts, summary.counts);
        let bases =
            |audit: &HistoricalAuditSummary| serde_json::to_value(&audit.metadata.traces).unwrap();
        assert_eq!(bases(&repeated), bases(&summary));
        assert_eq!(repeated.metadata.namespace_generation, None);
    };
    replayed();
    let (mut empty, _, _) = run("T2", 2, "", "");
    let next = empty.review();
    assert_eq!(next.base_generation(), Some(SnapshotRevision::new(1)));
    empty
        .approve_reviewed(&next, &CancellationToken::default(), |_, _, _| Ok(()))
        .unwrap();
    replayed();
    assert_eq!(
        repo.current_generation(&unit_501()).unwrap(),
        Some(SnapshotRevision::new(2))
    );
    // A new session still sees the present frontier.
    let (_, _, third) = run("T3", 3, "E01\n", "E01011A\n");
    assert_eq!(third.counts.reactivated, 2);
}

/// T-UR-044: the audit of a committed revision needs the rows the archive
/// holds, not only their authentic source.
#[test]
fn a_committed_audit_is_bound_to_the_archived_identities() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    approve(
        execute(
            &f,
            &repo,
            f.request("T1", "501", 1, "E01\nE02\n", Some("E01011A\nE02011A\n")),
        )
        .0,
    );
    let resolved = f.registry.resolve_historical_snapshot(&key()).unwrap();
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let service = HistoricalAuditService::for_profile(resolved.profile(), &protector, &repo);
    let token = CancellationToken::default();
    let stored = repo
        .load_snapshot(&unit_501(), SnapshotRevision::new(1))
        .unwrap()
        .unwrap();
    let rows = stored.identities().to_vec();
    let audit = |rows: Vec<StoredIdentity>| {
        let supplied =
            HistoricalSnapshot::new(stored.revision(), stored.source().clone(), rows).unwrap();
        service
            .prepare_committed(&supplied, &token)?
            .write_diffs(&token, |_| Ok(()))
            .map(|summary| summary.counts.inserted)
    };
    let mut reordered = rows.clone();
    reordered.reverse();
    for authentic in [rows.clone(), reordered] {
        assert_eq!(audit(authentic).unwrap(), 4);
    }
    for altered in [vec![], rows[1..].to_vec()] {
        assert!(matches!(
            audit(altered),
            Err(HistoricalAuditError::InconsistentHistory)
        ));
    }
}

/// T-UR-047: an identity reused for another event is a violation of the
/// record, in the same session and against an approved one.
#[test]
fn a_reused_historical_identity_is_a_normative_outcome() {
    const CODE: &str = "E_SYNTHETIC_PROGRESSIVE_REUSE";
    let mut v = model();
    v["persistence_policy"]["history_identity_invariants"] = json!([{"trace":"T",
        "progressive_fields":["seq"],"event_fields":["event"],
        "on_reassignment_error":CODE,"reactivate_same_event":true}]);
    let f = Fixture::with_model(v);
    let (_dir, repo) = archive();
    let rejected = |request, line| {
        let (outcome, sink) = execute(&f, &repo, request);
        let HistoricalValidationOutcome::ValidationOnly(outcome) = outcome else {
            panic!("a reused identity cannot be approved")
        };
        assert_eq!(outcome.status, RunStatus::CompletedInvalid);
        let [error] = sink.errors() else {
            panic!("{:?}", sink.errors())
        };
        error.validate().unwrap();
        assert_eq!(error.code.as_symbol().unwrap(), CODE);
        assert_eq!((&*error.trace_id.0, error.line_number), ("T", line));
        let summary = &outcome.summary;
        assert_eq!(summary.run_status, RunStatus::CompletedInvalid);
        assert_eq!(
            (
                summary.records_processed,
                summary.valid_records,
                summary.invalid_records,
                summary.total_errors
            ),
            (4, 3, 1, 1)
        );
        assert_eq!(summary.errors_by_code[&error.code], 1);
        write_run_summary(Vec::new(), summary).unwrap();
    };
    let owners = "E01\nE02\n";
    rejected(
        f.request("same", "501", 1, owners, Some("E01011A\nE02011A\n")),
        2,
    );
    assert_eq!(repo.current_generation(&unit_501()).unwrap(), None);
    approve(
        execute(
            &f,
            &repo,
            f.request("T1", "501", 1, owners, Some("E01011A\nE02021A\n")),
        )
        .0,
    );
    rejected(
        f.request("T2", "501", 2, owners, Some("E01021A\nE02031A\n")),
        1,
    );
    approve(
        execute(
            &f,
            &repo,
            f.request("T2", "501", 2, owners, Some("E01011A\nE02021A\n")),
        )
        .0,
    );
}

/// T-UR-053: a present trace with a record whose key is not proven has no
/// reliable inventory, so the run cannot be approved.
#[test]
fn an_inconclusive_key_of_a_present_trace_leaves_nothing_to_approve() {
    let mut v = model();
    let mut extra = serde_json::from_str::<Value>(include_str!("golden/synthetic/v1/schema.json"))
        .unwrap()["traces"][0]
        .clone();
    extra["id"] = json!("X");
    extra["fields"][0]["missing_value"] = json!({"kind":"spaces"});
    v["traces"].as_array_mut().unwrap().push(extra);
    v["persistence_policy"]["cross_run_audit"]
        .as_array_mut()
        .unwrap()
        .push(json!({"trace":"X","key":"record_key"}));
    let f = Fixture::with_model(v);
    let (_dir, repo) = archive();
    let run = |id: &str, quarter, extra: &str| {
        let mut request = f.request(id, "501", quarter, "E01\n", Some("E01011A\n"));
        let path = f.dir.path().join("X.dat");
        fs::write(&path, extra).unwrap();
        let ValidationScope::Flow(flow) = &mut request.validation.validation.scope else {
            unreachable!()
        };
        flow.traces.push(TraceValidationInput {
            trace_id: TraceId("X".into()),
            source: InputSource::Path(path),
        });
        execute(&f, &repo, request).0
    };
    approve(run("T1", 1, "AAAAAA\n"));
    let HistoricalValidationOutcome::ValidationOnly(outcome) = run("T2", 2, "      \n") else {
        panic!("the inventory of X is not known")
    };
    assert_eq!(outcome.status, RunStatus::CompletedValid);
    assert_eq!(
        outcome.summary.completeness(),
        ValidationCompleteness::Partial
    );
    let full = outcome.summary.full_validation.as_ref().unwrap();
    assert_eq!(full.traces[2].inconclusive_record_keys, 1);
    assert!(full.has_non_definitive_evaluations());
    assert_eq!(
        repo.current_generation(&unit_501()).unwrap(),
        Some(SnapshotRevision::new(1))
    );
    // Proven keys and a proven empty trace keep their meaning.
    approve(run("T2", 2, "BBBBBB\n"));
    approve(run("T3", 3, ""));
}

/// Answers with an error on the chosen load, as a file replaced between reads.
struct Flaky(Value, std::sync::atomic::AtomicUsize, usize);
impl SchemaRepository for Flaky {
    fn load_raw(&self, key: &SchemaKey) -> Result<RawFlowSchema, SchemaLoadError> {
        if self.1.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == self.2 {
            return Err(SchemaLoadError::NotFound { key: key.clone() });
        }
        Ok(raw(self.0.clone()))
    }
}

/// T-UR-050: a run offered for approval never becomes a snapshot run, however
/// the schema reads from one moment to the next, and reads no input for it.
#[test]
fn a_reviewed_text_run_refuses_the_snapshot_workflow_before_its_inputs() {
    let (_dir, repo) = archive();
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let missing = Fixture::new();
    for failing in 0..6 {
        let registry = Arc::new(SchemaRegistry::new(
            Arc::new(Flaky(model(), Default::default(), failing)),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        ));
        let validation = ValidationService::with_clock(registry, Arc::new(FixedClock));
        let service = HistoricalValidationService::new(&validation, &repo, &protector);
        match (failing, validation.text_runs_as_snapshot(&key())) {
            // Only the second read tells a snapshot profile.
            (1, Err(HistoricalValidationError::Resolution(_))) => {}
            (0 | 2.., Ok(true)) => {}
            (_, other) => panic!("{failing}: {other:?}"),
        }
        let mut request = missing.request("R", "501", 1, "", Some("")).validation;
        let ValidationScope::Flow(flow) = &mut request.validation.scope else {
            unreachable!()
        };
        for input in &mut flow.traces {
            input.source = InputSource::Path(missing.dir.path().join("must-not-open"));
        }
        let outcome = service.validate_text_for_review(
            HistoricalTextValidationRequest {
                validation: request.validation,
                parameters: BTreeMap::from([
                    ("sending_ulss".into(), "501".into()),
                    ("year".into(), "2026".into()),
                    ("quarter".into(), "1".into()),
                ]),
                submission_id: "R".into(),
            },
            &mut VecSink::default(),
            &mut Hooked::default(),
            &mut |_| {},
            &CancellationToken::default(),
        );
        assert!(matches!(
            outcome,
            Err(HistoricalValidationError::Resolution(_))
        ));
    }
}

/// T-UR-054: a missing component of a secondary identity is the invalid record
/// it was reported as, not a failure of the run.
#[test]
fn a_missing_secondary_component_stays_a_normative_error() {
    let mut v = model();
    v["traces"][1]["fields"][3]["missing_value"] = json!({"kind":"spaces"});
    v["persistence_policy"]["history_identity_invariants"] = json!([{"trace":"T",
        "progressive_fields":["seq"],"event_fields":["other"],
        "on_reassignment_error":"E_SYNTHETIC_PROGRESSIVE_REUSE","reactivate_same_event":true}]);
    let f = Fixture::with_model(v);
    let (_dir, repo) = archive();
    let (outcome, sink) = execute(
        &f,
        &repo,
        f.request("T1", "501", 1, "E01\n", Some("E01011 \n")),
    );
    let HistoricalValidationOutcome::ValidationOnly(outcome) = outcome else {
        panic!("an invalid record cannot be approved")
    };
    assert_eq!(outcome.status, RunStatus::CompletedInvalid);
    assert_eq!(sink.errors().len(), 1);
    assert_eq!(sink.errors()[0].trace_id.0, "T");
    assert_eq!(repo.current_generation(&unit_501()).unwrap(), None);
    let valid = f.request("T1", "501", 1, "E01\n", Some("E01011A\n"));
    approve(execute(&f, &repo, valid).0);
}

/// T-UR-062: the public draft has neither the facts of a history rule nor the
/// gate on its unknown results, so it approves no profile that has one.
#[test]
fn a_public_draft_cannot_approve_a_profile_that_reads_history() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let resolved = f.registry.resolve_historical_snapshot(&key()).unwrap();
    let request = f.request("T1", "501", 1, "E01\n", Some("E01011A\n"));
    let parameters = request.validation.parameters.clone();
    let HistoricalValidationOutcome::Preview(mut preview) = execute(&f, &repo, request).0 else {
        panic!("preview expected")
    };
    let mut parts: SourceSubmissionParts =
        serde_json::from_value(serde_json::to_value(preview.snapshot().source()).unwrap()).unwrap();
    parts.state = SessionState::Draft;
    parts.period = None;
    parts.fingerprint = Fingerprint::new("seed".into(), "synthetic".into(), vec![1]).unwrap();
    let draft = |parts: SourceSubmissionParts| {
        ApprovalDraft::new(resolved.profile(), parameters.clone(), parts, None).unwrap()
    };
    let rows = preview.snapshot().identities().to_vec();
    assert!(matches!(
        draft(parts.clone()).validated(preview.outcome(), rows, &protector),
        Err(SessionApprovalError::UnsupportedSessionPolicy)
    ));
    assert!(matches!(
        draft(parts.clone()).validated_with_identity_records(preview.outcome(), vec![], &protector),
        Err(SessionApprovalError::UnsupportedSessionPolicy)
    ));
    // An unknown rule of a run without its origin, valid otherwise.
    let request = f.request("U1", "501", 1, "E01\n", Some("E01012A\n"));
    let HistoricalValidationOutcome::ValidationOnly(unknown) = execute(&f, &repo, request).0 else {
        panic!("an unknown rule cannot be approved")
    };
    assert_eq!(unknown.status, RunStatus::CompletedValid);
    parts.submission_id = "U1".into();
    for trace in &mut parts.traces {
        let input = unknown
            .summary
            .inputs
            .iter()
            .find(|i| i.trace_id == trace.trace_id);
        let InputAuditCompletion::Complete { sha256 } = &input.unwrap().completion else {
            panic!("complete input")
        };
        trace.input_sha256 = Some(sha256.clone());
    }
    assert!(matches!(
        draft(parts).validated(
            &unknown,
            preview.snapshot().identities().to_vec(),
            &protector
        ),
        Err(SessionApprovalError::UnsupportedSessionPolicy)
    ));
    // The service still publishes the facts with the snapshot.
    preview
        .approve_commit(&CancellationToken::default(), |_, _, _| Ok(()))
        .unwrap();
    let facts = repo
        .load_history_facts(&unit_501(), SnapshotRevision::new(1))
        .unwrap()
        .unwrap();
    assert_eq!(facts.batches().len(), 1);
}
