//! U-NORM-04, DEC-SIOC-SCOPE-01: the operational SIOC profile holds traces
//! 1–3 only. It is `cross-run.1` without 4.1 and 4.2, which Azienda Zero
//! sends on its own; `cross-run.1` and its 4.x logic stay unchanged.
//!
//! Loaded as the app loads it: filesystem repository rooted at
//! `schemas/operational`, real historical service, synthetic golden records.
use lintra::*;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

const VERSION: &str = "2026-04-20.cross-run-monthly.1";
const OPERATIONAL: [&str; 3] = ["1", "2", "3"];
const PARENT: &str = "schemas/sioc/2026-04-20.cross-run.1/flow_schema.json";
const PROFILE: &str = "schemas/operational/SIOC/2026-04-20.cross-run-monthly.1/flow.json";

struct Key;
impl PersistenceKeyProvider for Key {
    fn resolve(&self, _: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
        Ok(Arc::new(PersistenceKey::new(vec![0xab; 32])?))
    }
}
fn protector() -> IdentityProtector {
    IdentityProtector::preflight(Some("synthetic"), &Key, None).unwrap()
}
struct Fixed;
impl Clock for Fixed {
    fn now(&self) -> SystemTime {
        UNIX_EPOCH
    }
}
struct Audit;
impl HistoricalAuditSink for Audit {
    fn on_diff(&mut self, _: &HistoricalDiff) -> Result<(), ReportError> {
        Ok(())
    }
    fn on_summary(&mut self, _: &HistoricalAuditSummary) -> Result<(), ReportError> {
        Ok(())
    }
}
fn root(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}
fn json(path: &str) -> Value {
    serde_json::from_slice(&fs::read(root(path)).unwrap()).unwrap()
}

struct Fixture {
    dir: tempfile::TempDir,
    service: ValidationService,
}
impl Fixture {
    fn new() -> Self {
        let registry = Arc::new(SchemaRegistry::new(
            Arc::new(FileSystemSchemaRepository::new(root("schemas/operational")).unwrap()),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        ));
        // CARGO_TARGET_DIR may live elsewhere; the scratch parent must exist.
        fs::create_dir_all(root("target")).unwrap();
        let f = Self {
            dir: tempfile::tempdir_in(root("target")).unwrap(),
            service: ValidationService::with_clock(registry, Arc::new(Fixed)),
        };
        let golden = root("tests/golden/cross-trace/sioc-referential/v1/valid");
        for id in ["1", "2", "3", "4.1", "4.2"] {
            f.put(
                id,
                &fs::read(golden.join(format!("trace-{id}.dat"))).unwrap(),
            );
        }
        f
    }
    fn path(&self, trace: &str) -> PathBuf {
        self.dir.path().join(format!("{trace}.dat"))
    }
    fn put(&self, trace: &str, bytes: &[u8]) {
        fs::write(self.path(trace), bytes).unwrap();
    }
    fn request(&self, id: &str, month: i64, traces: &[&str]) -> HistoricalValidationRequest {
        HistoricalValidationRequest {
            validation: ValidationRequest {
                schema_key: SchemaKey {
                    flow_id: FlowId("SIOC".into()),
                    version: SchemaVersion(VERSION.into()),
                },
                scope: ValidationScope::Flow(FlowValidationInput {
                    traces: traces
                        .iter()
                        .map(|id| TraceValidationInput {
                            trace_id: TraceId((*id).into()),
                            source: InputSource::Path(self.path(id)),
                        })
                        .collect(),
                }),
                mode: ValidationMode::Full,
                options: ValidationOptions {
                    record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                    newline_policy: NewlinePolicy::AutoLfOrCrlf,
                    max_errors: None,
                },
            },
            parameters: BTreeMap::from([
                ("organisation_namespace".into(), NamespaceValue::Integer(1)),
                ("reporting_year".into(), NamespaceValue::Integer(2026)),
                ("reporting_month".into(), NamespaceValue::Integer(month)),
            ]),
            submission_id: id.into(),
        }
    }
    fn run<'a>(
        &self,
        repo: &'a dyn PersistentContextRepository,
        request: HistoricalValidationRequest,
    ) -> Result<(HistoricalValidationOutcome<'a>, VecSink), HistoricalValidationError> {
        let mut sink = VecSink::default();
        HistoricalValidationService::new(&self.service, repo, &protector())
            .validate(
                request,
                &mut sink,
                &mut Audit,
                &mut |_| {},
                &CancellationToken::default(),
            )
            .map(|outcome| (outcome, sink))
    }
    /// The approved empty January submission that proves the initial
    /// baseline (SIOC_CROSS_RUN.md), then the golden inputs again.
    fn initialize(&self, repo: &dyn PersistentContextRepository) {
        let saved: Vec<_> = OPERATIONAL
            .iter()
            .map(|id| fs::read(self.path(id)).unwrap())
            .collect();
        for id in OPERATIONAL {
            self.put(id, b"");
        }
        let (outcome, _) = self
            .run(repo, self.request("initial-baseline", 1, &OPERATIONAL))
            .unwrap();
        commit(outcome);
        for (id, bytes) in OPERATIONAL.iter().zip(saved) {
            self.put(id, &bytes);
        }
    }
}
fn summary<'a>(outcome: &'a HistoricalValidationOutcome<'_>) -> &'a ValidationSummary {
    match outcome {
        HistoricalValidationOutcome::Preview(p) => &p.outcome().summary,
        HistoricalValidationOutcome::ValidationOnly(o) => &o.summary,
    }
}
fn commit(outcome: HistoricalValidationOutcome<'_>) -> CommitReceipt {
    let HistoricalValidationOutcome::Preview(mut preview) = outcome else {
        panic!("not a preview: {:?}", summary(&outcome));
    };
    preview
        .approve_commit(&CancellationToken::default(), |_, _, _| Ok(()))
        .unwrap()
}
fn cross_run(summary: &ValidationSummary, trace: &str) -> CrossRunTraceSummary {
    let audit = summary.full_validation.as_ref().unwrap();
    let cross_run = audit.cross_run_validation.as_ref().unwrap();
    cross_run
        .traces
        .iter()
        .find(|t| t.trace_id.0 == trace)
        .unwrap()
        .clone()
}
fn repo() -> InMemoryPersistenceRepository {
    InMemoryPersistenceRepository::with_protection_audit(protector().audit().unwrap())
}

/// The profile is its parent without 4.1 and 4.2: every other byte of
/// meaning is the parent's, so no SIOC rule is added, dropped or changed for
/// traces 1–3.
#[test]
fn operational_profile_is_cross_run_1_without_traces_4_1_and_4_2() {
    let parent = json(PARENT);
    let profile = json(PROFILE);
    let keep = |list: &Value| -> Value {
        Value::Array(
            list.as_array()
                .unwrap()
                .iter()
                .filter(|e| {
                    OPERATIONAL.contains(
                        &e["trace"]
                            .as_str()
                            .unwrap_or(e["id"].as_str().unwrap_or("")),
                    )
                })
                .cloned()
                .collect(),
        )
    };
    let mut expected = parent.clone();
    expected["schema_version"] = VERSION.into();
    expected["traces"] = keep(&parent["traces"]);
    for list in ["run_uniqueness", "cross_run_audit"] {
        expected["persistence_policy"][list] = keep(&parent["persistence_policy"][list]);
    }
    expected["persistence_policy"]["cross_run_validation"]["traces"] =
        keep(&parent["persistence_policy"]["cross_run_validation"]["traces"]);
    // The one change to 1–3 (author, 14/12/2026): a repeated primary key is
    // the second-pass check, as for 4.1 in the parent.
    for trace in expected["persistence_policy"]["cross_run_validation"]["traces"]
        .as_array_mut()
        .unwrap()
    {
        trace["duplicate_in_second_pass"] = true.into();
    }
    let source = expected["source"].as_object_mut().unwrap();
    let digest = Sha256::digest(fs::read(root(PARENT)).unwrap());
    let digest: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    source.insert(
        "parent_schema_version".into(),
        "2026-04-20.cross-run.1".into(),
    );
    source.insert("parent_profile_sha256".into(), digest.into());
    source.insert(
        "operational_scope_decision".into(),
        "DEC-SIOC-SCOPE-01".into(),
    );
    source.insert("excluded_traces".into(), serde_json::json!(["4.1", "4.2"]));
    source.insert(
        "second_pass_duplicate_traces".into(),
        serde_json::json!(["1", "2", "3"]),
    );
    assert_eq!(profile, expected);
    let ids: Vec<_> = profile["traces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].clone())
        .collect();
    assert_eq!(ids, ["1", "2", "3"]);
    // Traces 1–3 never join 4.x, so dropping 4.x leaves no dangling join.
    for trace in profile["traces"].as_array().unwrap() {
        for join in trace["joins"].as_array().unwrap() {
            assert!(OPERATIONAL.contains(&join["target_trace"].as_str().unwrap()));
        }
    }
    assert!(root("docs/normative/DEC-SIOC-SCOPE-01.md").is_file());
}

/// Before the profile, a submission without 4.1/4.2 left them Unavailable:
/// Partial, never approvable. With it, a complete 1–3 submission is approved
/// month after month and the cumulative re-coverage of C20 still holds.
#[test]
fn monthly_submissions_of_traces_1_to_3_are_complete_and_approvable() {
    let f = Fixture::new();
    let repo = repo();
    f.initialize(&repo);
    for (id, month, new, carried) in [("jan", 1, 1, 0), ("feb", 2, 0, 1)] {
        let (outcome, sink) = f.run(&repo, f.request(id, month, &OPERATIONAL)).unwrap();
        assert!(sink.errors().is_empty(), "{:?}", sink.errors());
        let s = summary(&outcome);
        assert_eq!(s.completeness(), ValidationCompleteness::Complete);
        assert_eq!(s.run_status, RunStatus::CompletedValid);
        let audit = s.full_validation.as_ref().unwrap();
        let traces: Vec<_> = audit.traces.iter().map(|t| t.trace_id.0.as_str()).collect();
        assert_eq!(traces, OPERATIONAL);
        for trace in OPERATIONAL {
            let c = cross_run(s, trace);
            assert_eq!((c.new_records, c.carry_forward_identical), (new, carried));
        }
        commit(outcome);
    }
    let namespace = PersistenceNamespace::new(vec![(
        "organisation_namespace".into(),
        NamespaceValue::Integer(1),
    )])
    .unwrap();
    assert_eq!(
        repo.current_generation(&namespace).unwrap(),
        Some(SnapshotRevision::new(3))
    );
}

/// The cross-run rules of 1–3 are the parent's: a changed record already
/// approved is still a normative rejection, and an omitted one still makes
/// the submission Partial.
#[test]
fn changed_or_omitted_records_of_traces_1_to_3_are_still_refused() {
    let f = Fixture::new();
    let repo = repo();
    f.initialize(&repo);
    commit(f.run(&repo, f.request("jan", 1, &OPERATIONAL)).unwrap().0);
    let original = fs::read(f.path("1")).unwrap();
    let mut row = original.clone();
    row[20] = if row[20] == b'X' { b'Y' } else { b'X' };
    f.put("1", &row);
    let (outcome, sink) = f.run(&repo, f.request("changed", 2, &OPERATIONAL)).unwrap();
    assert_eq!(summary(&outcome).run_status, RunStatus::CompletedInvalid);
    assert!(sink.errors().iter().any(|e| e.trace_id.0 == "1"
        && e.code.as_symbol().ok() == Some("E_HISTORICAL_KEY_CONTENT_MISMATCH")));
    assert!(matches!(
        outcome,
        HistoricalValidationOutcome::ValidationOnly(_)
    ));
    f.put("1", &original);
    f.put("3", b"");
    let (outcome, _) = f.run(&repo, f.request("omitted", 2, &OPERATIONAL)).unwrap();
    assert_eq!(
        cross_run(summary(&outcome), "3").missing_previous_records,
        1
    );
    assert_eq!(
        summary(&outcome).completeness(),
        ValidationCompleteness::Partial
    );
    assert!(matches!(
        outcome,
        HistoricalValidationOutcome::ValidationOnly(_)
    ));
}

/// Author, 14/12/2026 (DEC-SIOC-SCOPE-01): in one submission a primary key
/// of 1–3 belongs to one record only. A repeat, identical or with other
/// content, is the second-pass primary-key check, like the history check and
/// like 4.1 in the parent: `E_DUPLICATE_RECORD_KEY` emitted after pass one,
/// the repeated record invalid and never a second identity.
#[test]
fn a_repeated_primary_key_of_traces_1_to_3_is_refused_in_the_second_pass() {
    use std::{cell::Cell, rc::Rc};
    struct PhaseSink {
        second: Rc<Cell<bool>>,
        errors: Vec<(bool, ValidationError)>,
    }
    impl ValidationSink for PhaseSink {
        fn on_error(&mut self, error: &ValidationError) -> Result<(), ReportError> {
            self.errors.push((self.second.get(), error.clone()));
            Ok(())
        }
        fn on_summary(&mut self, _: &ValidationSummary) -> Result<(), ReportError> {
            Ok(())
        }
    }
    // First byte of the excluded block, outside the primary key.
    for (trace, outside_key) in [("1", 20), ("2", 20), ("3", 40)] {
        for changed in [false, true] {
            let f = Fixture::new();
            let repo = repo();
            f.initialize(&repo);
            let mut bytes = fs::read(f.path(trace)).unwrap();
            let mut repeat = bytes.clone();
            if changed {
                repeat[outside_key] = if repeat[outside_key] == b'X' {
                    b'Y'
                } else {
                    b'X'
                };
            }
            bytes.extend(repeat);
            f.put(trace, &bytes);
            let second = Rc::new(Cell::new(false));
            let shared = second.clone();
            let mut sink = PhaseSink {
                second,
                errors: Vec::new(),
            };
            let outcome = HistoricalValidationService::new(&f.service, &repo, &protector())
                .validate(
                    f.request("repeat", 1, &OPERATIONAL),
                    &mut sink,
                    &mut Audit,
                    &mut |event| {
                        if event
                            == ProgressEvent::PhaseStarted(ValidationPhase::CrossRecordValidation)
                        {
                            shared.set(true);
                        }
                    },
                    &CancellationToken::default(),
                )
                .unwrap();
            let case = format!("trace {trace}, changed {changed}");
            assert_eq!(sink.errors.len(), 1, "{case}: {:?}", sink.errors);
            let (in_second_pass, error) = &sink.errors[0];
            assert!(in_second_pass, "{case}: emitted in pass one");
            assert_eq!(error.trace_id.0, trace, "{case}");
            assert_eq!(error.line_number, 2, "{case}");
            assert_eq!(
                error.code.as_symbol().ok(),
                Some("E_DUPLICATE_RECORD_KEY"),
                "{case}"
            );
            let s = summary(&outcome);
            assert_eq!(s.invalid_records, 1, "{case}");
            assert_eq!(s.run_status, RunStatus::CompletedInvalid, "{case}");
            // The repeat is not a second identity in the history.
            assert_eq!(cross_run(s, trace).new_records, 1, "{case}");
            assert!(
                matches!(outcome, HistoricalValidationOutcome::ValidationOnly(_)),
                "{case}"
            );
        }
    }
}

/// The history of the year's submissions is consulted as for CAD (U-CAD-07,
/// U-NORM-04): the line binds from the namespace parameter alone, and a key
/// typed field by field protects to the identity the run stored.
#[test]
fn the_sioc_history_line_and_a_record_key_bind_for_consultation() {
    let f = Fixture::new();
    let repo = repo();
    f.initialize(&repo);
    commit(f.run(&repo, f.request("jan", 1, &OPERATIONAL)).unwrap().0);
    let protector = protector();
    let service = HistoricalValidationService::new(&f.service, &repo, &protector);
    let key = SchemaKey {
        flow_id: FlowId("SIOC".into()),
        version: SchemaVersion(VERSION.into()),
    };
    let line = BTreeMap::from([("organisation_namespace".into(), NamespaceValue::Integer(1))]);
    let read = service.history_namespace(&key, &line).unwrap();
    assert_eq!(read.generation, Some(SnapshotRevision::new(2)));
    // The period is a run's, never part of the line.
    let mut with_period = line.clone();
    with_period.insert("reporting_month".into(), NamespaceValue::Integer(1));
    assert!(service.history_namespace(&key, &with_period).is_err());
    let trace = TraceId("1".into());
    let fields: Vec<_> = historical_record_key_fields(&read.profile, &trace)
        .unwrap()
        .into_iter()
        .map(|f| (f.field_id.0, f.width))
        .collect();
    assert_eq!(
        fields,
        [("1.1".into(), 20), ("1.17".into(), 6), ("1.18".into(), 6)]
    );
    let lookup = |last: &[u8]| {
        let identity = protect_historical_record_key(
            &read.profile,
            &read.namespace,
            &trace,
            &[b"E001", b"050001", last],
            &protector,
        )
        .unwrap();
        repo.lookup_identity_occurrence(&read.namespace, &identity)
            .unwrap()
            .map(|o| o.source().submission_id().to_owned())
    };
    assert_eq!(lookup(b"STS001"), Some("jan".to_owned()));
    assert_eq!(lookup(b"STS999"), None);
}

/// A 4.1 or 4.2 file given to the operational profile is refused before
/// any evaluation (`TraceNotFound`), never silently ignored; a missing
/// operational trace is refused as well, as for every Full flow.
#[test]
fn a_4_1_or_4_2_input_is_refused_and_a_missing_operational_trace_too() {
    let f = Fixture::new();
    let repo = repo();
    f.initialize(&repo);
    for extra in ["4.1", "4.2"] {
        let traces = ["1", "2", "3", extra];
        match f.run(&repo, f.request("with-4x", 1, &traces)) {
            Err(HistoricalValidationError::Validation(ValidationRunError::InvalidRequest(
                InvalidRequestError::Input(InputPlanError::TraceNotFound(trace)),
            ))) => assert_eq!(trace.0, extra),
            other => panic!("{extra}: {:?}", other.map(|(o, _)| summary(&o).run_status)),
        }
    }
    match f.run(&repo, f.request("only-1-2", 1, &["1", "2"])) {
        Err(HistoricalValidationError::Validation(ValidationRunError::InvalidRequest(
            InvalidRequestError::MissingRequiredTrace(trace),
        ))) => assert_eq!(trace.0, "3"),
        other => panic!("{:?}", other.map(|(o, _)| summary(&o).run_status)),
    }
}

/// Why the profile exists: the parent `cross-run.1` refuses a submission of
/// traces 1–3 alone, because 4.1 and 4.2 are required traces of its flow.
#[test]
fn the_parent_profile_refuses_a_submission_without_4_1_and_4_2() {
    struct Parent;
    impl SchemaRepository for Parent {
        fn load_raw(&self, _: &SchemaKey) -> Result<RawFlowSchema, SchemaLoadError> {
            Ok(serde_json::from_value(json(PARENT)).unwrap())
        }
    }
    let registry = Arc::new(SchemaRegistry::new(
        Arc::new(Parent),
        SchemaCompiler,
        RawResolvedEncoding::Utf8,
    ));
    let mut f = Fixture::new();
    f.service = ValidationService::with_clock(registry, Arc::new(Fixed));
    let repo = repo();
    let mut request = f.request("parent", 1, &OPERATIONAL);
    request.validation.schema_key.version = SchemaVersion("2026-04-20.cross-run.1".into());
    match f.run(&repo, request) {
        Err(HistoricalValidationError::Validation(ValidationRunError::InvalidRequest(
            InvalidRequestError::MissingRequiredTrace(trace),
        ))) => assert_eq!(trace.0, "4.1"),
        other => panic!("{:?}", other.map(|(o, _)| summary(&o).run_status)),
    }
}

/// The CLI reaches the same profile from a schema directory laid out as
/// `schemas/operational` (`SIOC/<version>/flow.json`): a 1–3 submission
/// previews with the cumulative counts, a 4.1 input is a technical refusal.
#[test]
fn cli_previews_traces_1_to_3_and_refuses_a_4_1_input() {
    use std::process::Command;
    let f = Fixture::new();
    let bundle = f.dir.path().join("private bundle");
    // The backend provisions an owned private parent on each OS.
    drop(SQLitePersistenceAdapter::create(&bundle, Some("synthetic"), &Key).unwrap());
    let key = bundle.join("hmac.key");
    fs::write(&key, [0xab; 32]).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&key, fs::Permissions::from_mode(0o600)).unwrap();
    }
    let references = bundle.join("reference-data");
    fs::create_dir(&references).unwrap();
    let archive = f.dir.path().join("archive");
    {
        let repo = SQLitePersistenceAdapter::create(&archive, Some("synthetic"), &Key).unwrap();
        f.initialize(&repo);
        commit(f.run(&repo, f.request("jan", 1, &OPERATIONAL)).unwrap().0);
    }
    for (id, traces, code) in [
        ("feb", &OPERATIONAL[..], 0),
        ("with-4.1", &["1", "2", "3", "4.1"][..], 1),
    ] {
        let output = f.dir.path().join(id);
        fs::create_dir(&output).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_lintra"));
        command.args([
            "history",
            "preview",
            "--flow",
            "SIOC",
            "--schema-version",
            VERSION,
            "--encoding",
            "utf8",
            "--key-id",
            "synthetic",
            "--submission-id",
            id,
            "--parameter",
            "organisation_namespace=1",
            "--parameter",
            "reporting_year=2026",
            "--parameter",
            "reporting_month=2",
        ]);
        for (flag, path) in [
            ("--schema-dir", root("schemas/operational")),
            ("--reference-data-dir", references.clone()),
            ("--key-file", key.clone()),
            ("--archive", archive.clone()),
            ("--errors", output.join("errors.jsonl")),
            ("--summary", output.join("summary.json")),
            ("--audit", output.join("audit.jsonl")),
            ("--audit-summary", output.join("audit-summary.json")),
        ] {
            command.arg(flag).arg(path);
        }
        for trace in traces {
            let mut value = std::ffi::OsString::from(format!("{trace}="));
            value.push(f.path(trace));
            command.arg("--trace-input").arg(value);
        }
        let result = command.output().unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(code), "{id}: {stderr}");
        if code != 0 {
            assert!(
                !output.join("summary.json").exists(),
                "{id} published a summary"
            );
            continue;
        }
        let summary: Value =
            serde_json::from_slice(&fs::read(output.join("summary.json")).unwrap()).unwrap();
        let traces: Vec<_> = summary["full_validation"]["cross_run_validation"]["traces"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| {
                (
                    t["trace_id"].as_str().unwrap().to_owned(),
                    t["carry_forward_identical"].clone(),
                )
            })
            .collect();
        assert_eq!(
            traces,
            OPERATIONAL.map(|t| (t.to_owned(), Value::from(1))).to_vec()
        );
        assert_eq!(summary["full_validation"]["completeness"], "complete");
    }
}

/// The desktop's preflight binds what the run binds, reads no input and
/// writes nothing: the generation it reports is the one the run extends.
#[test]
fn cross_run_preflight_binds_period_and_generation_like_the_run() {
    let f = Fixture::new();
    let repo = repo();
    let key = SchemaKey {
        flow_id: FlowId("SIOC".into()),
        version: SchemaVersion(VERSION.into()),
    };
    let preflight = |month: i64, id: &str| {
        let parameters = f.request(id, month, &OPERATIONAL).parameters;
        HistoricalValidationService::new(&f.service, &repo, &protector()).preflight_cross_run(
            &key,
            &parameters,
            id,
        )
    };
    let empty = preflight(1, "initial-baseline").unwrap();
    assert_eq!(
        (empty.base_generation, empty.year, empty.month),
        (None, 2026, Some(1))
    );
    f.initialize(&repo);
    let bound = preflight(2, "feb").unwrap();
    assert_eq!(
        (bound.base_generation, bound.year, bound.month),
        (Some(SnapshotRevision::new(1)), 2026, Some(2))
    );
    let (outcome, _) = f.run(&repo, f.request("feb", 2, &OPERATIONAL)).unwrap();
    commit(outcome);
    assert_eq!(
        preflight(3, "mar").unwrap().base_generation,
        Some(SnapshotRevision::new(2))
    );
    // Out-of-domain month and a padded submission ID: refused by both.
    assert!(preflight(13, "bad-month").is_err());
    assert!(
        f.run(&repo, f.request("bad-month", 13, &OPERATIONAL))
            .is_err()
    );
    assert!(matches!(
        preflight(2, " feb"),
        Err(HistoricalValidationError::InvalidRequest)
    ));
    // T-UR-063: so is an ID the archive could not store, before the inputs,
    // here absent, are opened.
    assert!(matches!(
        preflight(2, "A\tB"),
        Err(HistoricalValidationError::InvalidRequest)
    ));
    let mut request = f.request("A\tB", 2, &OPERATIONAL);
    let ValidationScope::Flow(flow) = &mut request.validation.scope else {
        unreachable!()
    };
    for input in &mut flow.traces {
        input.source = InputSource::Path("assente.txt".into());
    }
    assert!(matches!(
        f.run(&repo, request),
        Err(HistoricalValidationError::InvalidRequest)
    ));
    // A wrong key is refused before any generation is read.
    struct Other;
    impl PersistenceKeyProvider for Other {
        fn resolve(&self, _: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
            Ok(Arc::new(PersistenceKey::new(vec![0xcd; 32])?))
        }
    }
    let other = IdentityProtector::preflight(Some("synthetic"), &Other, None).unwrap();
    let parameters = f.request("x", 2, &OPERATIONAL).parameters;
    assert!(matches!(
        HistoricalValidationService::new(&f.service, &repo, &other).preflight_cross_run(
            &key,
            &parameters,
            "x"
        ),
        Err(HistoricalValidationError::Protection(_))
    ));
}

/// D09 for the desktop SIOC run: the historical budget preflight resolves the
/// cross-run profile on the run's path and rechecks the same files.
#[test]
fn historical_budget_preflight_accepts_the_cross_run_profile() {
    let f = Fixture::new();
    let service =
        build_default_local_service(root("schemas/operational"), RawResolvedEncoding::Utf8)
            .unwrap();
    let request = f.request("budget", 1, &OPERATIONAL).validation;
    let references = f.dir.path().join("reference-data");
    fs::create_dir(&references).unwrap();
    let token = CancellationToken::default();
    let budget = ResourceBudget {
        version: 1,
        measurement_source: "synthetic test oracle, not a product threshold".into(),
        input_bytes: std::num::NonZeroU64::new(1),
        reference_bytes: std::num::NonZeroU64::new(1),
    };
    let prepared = service
        .historical_resource_preflight(
            request.clone(),
            ResourceReferenceSource::Filesystem(&references),
            &budget,
            &token,
        )
        .unwrap();
    assert!(prepared.audit().input_budget_exceeded);
    let accepted = prepared.accept(true).unwrap();
    accepted
        .verify_unchanged(&service, &request, &token)
        .unwrap();
    f.put("1", b"changed\n");
    assert!(matches!(
        accepted.verify_unchanged(&service, &request, &token),
        Err(ResourcePreflightError::ChangedFile)
    ));
}

/// The public engine boundary has no historical producer: it refuses the
/// genuine operational schema before opening any input.
#[test]
fn the_public_flow_validator_refuses_full_without_the_cross_run_producer() {
    let f = Fixture::new();
    let registry = SchemaRegistry::new(
        Arc::new(FileSystemSchemaRepository::new(root("schemas/operational")).unwrap()),
        SchemaCompiler,
        RawResolvedEncoding::Utf8,
    );
    let key = f.request("x", 2, &OPERATIONAL).validation.schema_key;
    let historical = registry.resolve_historical_validation(&key).unwrap();
    let local = registry.resolve_local_only(&key).unwrap();
    for schema in [historical.schema(), local.schema()] {
        let missing = f.path("must-not-open");
        let inputs: Vec<_> = schema
            .traces()
            .iter()
            .map(|t| FlowTraceInput {
                trace_id: t.id(),
                path: &missing,
            })
            .collect();
        let audits = InputAuditSession::new();
        let mut summary = ValidationSummaryBuilder::new(
            schema.key().clone(),
            ScopeSummary::Flow {
                trace_ids: schema.traces().iter().map(|t| t.id().clone()).collect(),
            },
        );
        let parameters = [
            ("organisation_namespace", "1"),
            ("reporting_year", "2026"),
            ("reporting_month", "2"),
        ]
        .map(|(id, v)| (id.into(), JoinParameterValue::Integer(v.parse().unwrap())))
        .into();
        let result = FlowValidator::new(schema, NewlinePolicy::AutoLfOrCrlf)
            .unwrap()
            .validate(
                &inputs,
                &parameters,
                FlowExecutionPorts {
                    sink: &mut VecSink::default(),
                    summary: &mut summary,
                    audits: &audits,
                    control: &mut FlowControl {
                        is_cancelled: &|| false,
                        on_event: &mut |_| panic!("no input may start"),
                    },
                    reference_observers: None,
                    cross_observer: None,
                },
            );
        assert!(matches!(result, Err(FlowValidationError::InvalidPlan)));
    }
}
