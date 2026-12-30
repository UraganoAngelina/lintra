//! Full 83-field CAD profile through filesystem schema/catalogs and the public
//! snapshot service. Every value below is a public synthetic fixture, no PHI.
#[path = "support/target_dir.rs"]
mod target_dir;
use lintra::*;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
const VERSION: &str = "2024-06.runtime-candidate.1";
const KEY: &str = "public-cad83-fixture";
#[path = "support/cad83_records.rs"]
mod cad83_records;
use cad83_records::*;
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
        UNIX_EPOCH + Duration::from_secs(1_794_225_600)
    }
}
fn profile_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("schemas/operational/CAD")
        .join(VERSION)
}
fn key() -> SchemaKey {
    SchemaKey {
        flow_id: FlowId("CAD".into()),
        version: SchemaVersion(VERSION.into()),
    }
}
fn namespace(unit: &str) -> PersistenceNamespace {
    PersistenceNamespace::new(vec![(
        "sending_ulss".into(),
        NamespaceValue::String(unit.into()),
    )])
    .unwrap()
}
struct Fixture {
    dir: tempfile::TempDir,
    service: ValidationService,
}
impl Fixture {
    fn new() -> Self {
        Self::with_data_of(VERSION)
    }
    fn with_data_of(version: &str) -> Self {
        let data = profile_root().with_file_name(version);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas/operational");
        let registry = Arc::new(SchemaRegistry::new(
            Arc::new(FileSystemSchemaRepository::new(root).unwrap()),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        ));
        let service = ValidationService::with_clock(registry, Arc::new(FixedClock))
            .with_reference_data(
                Arc::new(FileSystemReferenceDataPreparer::new(data).unwrap()),
                DatasetPreparationPolicy::Strict,
            );
        Self {
            dir: target_dir::target_dir(),
            service,
        }
    }
    fn request(
        &self,
        id: &str,
        unit: &str,
        quarter: u8,
        rows: &BTreeMap<String, Vec<Vec<u8>>>,
    ) -> HistoricalSnapshotValidationRequest {
        let mut traces = Vec::new();
        for (trace, records) in rows.iter().rev() {
            let path = self.dir.path().join(format!("{trace}.dat"));
            let mut bytes = Vec::new();
            for record in records {
                bytes.extend(record);
                bytes.push(b'\n');
            }
            fs::write(&path, bytes).unwrap();
            traces.push(TraceValidationInput {
                trace_id: TraceId(trace.clone()),
                source: InputSource::Path(path),
            });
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
                    (
                        "quarter".into(),
                        NamespaceValue::Integer(i64::from(quarter)),
                    ),
                ]),
                submission_id: id.into(),
            },
            proceed_consent: None,
            origins: Vec::new(),
        }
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
fn execute<'a>(
    fixture: &Fixture,
    repo: &'a SQLitePersistenceAdapter,
    request: HistoricalSnapshotValidationRequest,
) -> Result<(HistoricalValidationOutcome<'a>, VecSink), HistoricalValidationError> {
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let mut sink = VecSink::default();
    let result = HistoricalValidationService::new(&fixture.service, repo, &protector)
        .validate_snapshot(
            request,
            &mut sink,
            &mut Audit,
            &mut |_| {},
            &CancellationToken::default(),
        )?;
    Ok((result, sink))
}
fn archive() -> (tempfile::TempDir, SQLitePersistenceAdapter) {
    let dir = target_dir::target_dir();
    let repo =
        SQLitePersistenceAdapter::create(&dir.path().join("archive"), Some(KEY), &Keys).unwrap();
    (dir, repo)
}
fn approve(outcome: HistoricalValidationOutcome<'_>) {
    let HistoricalValidationOutcome::Preview(mut preview) = outcome else {
        panic!("full CAD must produce a real preview")
    };
    let review = preview.review();
    preview
        .approve_reviewed(&review, &CancellationToken::default(), |_, _, _| Ok(()))
        .unwrap();
}
fn summary<'a>(outcome: &'a HistoricalValidationOutcome<'_>) -> &'a ValidationSummary {
    match outcome {
        HistoricalValidationOutcome::Preview(p) => &p.outcome().summary,
        HistoricalValidationOutcome::ValidationOnly(o) => &o.summary,
    }
}
fn set(trace: &str, record: &mut [u8], id: &str, value: &str) {
    let v = declaration();
    let t = v["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == trace)
        .unwrap();
    let f = t["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == id)
        .unwrap();
    let start = f["physical"]["start"].as_u64().unwrap() as usize - 1;
    let width = f["physical"]["length"].as_u64().unwrap() as usize;
    assert!(value.len() <= width);
    record[start..start + width].fill(b' ');
    record[start..start + value.len()].copy_from_slice(value.as_bytes());
}
fn has_code(sink: &VecSink, code: &str) -> bool {
    sink.errors()
        .iter()
        .any(|e| e.code.as_symbol().unwrap() == code)
}
fn origin() -> HistoricalOriginAttestation {
    let document=b"Public synthetic evidence: namespace501 entity000000000001 begins in2026Q1. No patient data.";
    HistoricalOriginAttestation::from_document(
        HistoricalOriginClaim {
            join_id: JoinId("B1_INITIAL_HISTORY".into()),
            correlation: vec![EVENT.as_bytes().to_vec()],
            year: 2026,
            quarter: 1,
            reference: "cad83-public-origin-document".into(),
            responsible: "public-synthetic-curator".into(),
            recorded_at: "2026-01-01T00:00:00Z".into(),
        },
        document,
        Sha256Digest(Sha256::digest(document).into()),
    )
    .unwrap()
}

#[test]
fn complete_cad83_t1_t2_t3_with_real_catalogs_reopened_sqlite_and_independent_progressives() {
    let f = Fixture::new();
    let (dir, mut repo) = archive();
    let expected: Value = serde_json::from_str(include_str!(
        "golden/cross-trace/cad-history/2024-06.runtime-candidate.1/expected-timeline.json"
    ))
    .unwrap();
    let mut timeline = Vec::new();
    for quarter in 1..=3 {
        let records = rows("501", quarter);
        let (outcome, sink) = execute(
            &f,
            &repo,
            f.request(&format!("T{quarter}"), "501", quarter, &records),
        )
        .unwrap();
        let summary = match &outcome {
            HistoricalValidationOutcome::Preview(p) => &p.outcome().summary,
            HistoricalValidationOutcome::ValidationOnly(o) => &o.summary,
        };
        assert!(sink.errors().is_empty(), "q{quarter}: {:?}", sink.errors());
        assert_eq!(summary.run_status, RunStatus::CompletedValid);
        assert_eq!(
            summary.completeness(),
            ValidationCompleteness::Complete,
            "{:?}",
            summary.full_validation
        );
        assert_eq!(summary.inputs.len(), 5);
        let trace_counts = summary
            .full_validation
            .as_ref()
            .unwrap()
            .traces
            .iter()
            .map(|t| (t.trace_id.0.clone(), t.records_processed))
            .collect::<BTreeMap<_, _>>();
        timeline.push(serde_json::json!({"quarter":quarter,"status":summary.run_status,"completeness":summary.completeness(),"records":trace_counts,"historical_facts":if quarter == 1 {1} else {2}}));
        assert_eq!(
            summary
                .reference_validation
                .as_ref()
                .unwrap()
                .datasets
                .len(),
            2
        );
        approve(outcome);
        drop(repo);
        repo =
            SQLitePersistenceAdapter::open(&dir.path().join("archive"), Some(KEY), &Keys).unwrap();
        let snapshot = repo
            .load_snapshot(&namespace("501"), SnapshotRevision::new(u64::from(quarter)))
            .unwrap()
            .unwrap();
        assert_eq!(snapshot.source().state(), SessionState::ApprovedImmutable);
        assert_eq!(snapshot.history_facts().len(), 1);
        assert_eq!(
            snapshot.history_facts()[0].fact_count(),
            if quarter == 1 { 1 } else { 2 }
        );
    }
    assert_eq!(serde_json::json!(timeline), expected);
}

#[test]
fn cad83_historical_violation_jsonl_has_a_fixed_normative_oracle_and_stable_bytes() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let mut records = rows("501", 1);
    records.insert("B1".into(), vec![evaluation("2", "01032026", 2)]);
    let mut outputs = Vec::new();
    for _ in 0..2 {
        let mut request = f.request("negative-golden", "501", 1, &records);
        request.origins.push(origin());
        let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
        let mut sink = JsonlSink::new(Vec::new());
        let outcome = HistoricalValidationService::new(&f.service, &repo, &protector)
            .validate_snapshot(
                request,
                &mut sink,
                &mut Audit,
                &mut |_| {},
                &CancellationToken::default(),
            )
            .unwrap();
        assert_eq!(summary(&outcome).run_status, RunStatus::CompletedInvalid);
        assert!(matches!(
            outcome,
            HistoricalValidationOutcome::ValidationOnly(_)
        ));
        outputs.push(sink.finish().unwrap());
    }
    assert_eq!(outputs[0], outputs[1]);
    let lines = std::str::from_utf8(&outputs[0])
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["code"], "E_CAD_INITIAL_EVALUATION_REQUIRED");
    assert_eq!(lines[0]["trace"], "B1");
    assert_eq!(lines[0]["line"], 1);
    assert_eq!(
        lines[0]["message"],
        "Una rivalutazione richiede una valutazione iniziale valida nello storico approvato o nell’invio corrente. Campi controllati: 2.1 (Identificativo evento assistenziale di CD), 2.8 (Tipo valutazione)."
    );
    assert_eq!(repo.current_generation(&namespace("501")).unwrap(), None);
}

#[test]
fn missing_b2_is_partial_with_exact_consent_and_cannot_publish_facts() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let mut records = rows("501", 1);
    records.remove("B2");
    let mut request = f.request("missing-B2", "501", 1, &records);
    request.proceed_consent = Some(
        MissingTraceProceedConsent::new(vec![TraceId("B2".into())], FixedClock.now().into())
            .unwrap(),
    );
    let (outcome, _) = execute(&f, &repo, request).unwrap();
    assert_eq!(summary(&outcome).run_status, RunStatus::CompletedValid);
    assert_eq!(
        summary(&outcome).completeness(),
        ValidationCompleteness::Partial
    );
    assert_eq!(summary(&outcome).inputs.len(), 4);
    assert!(matches!(
        outcome,
        HistoricalValidationOutcome::ValidationOnly(_)
    ));
    assert_eq!(repo.current_generation(&namespace("501")).unwrap(), None);
}

/// Explicit measurement, not a timing-sensitive pass/fail threshold. The caller
/// records RSS/IO externally and chooses the event count; fixture construction
/// is excluded from timings. Each sample includes the actual catalogs, both
/// passes, history, review, atomic approval and SQLite close/reopen.
#[test]
#[ignore = "explicit CAD83 application performance qualification"]
fn measure_full_cad83_history_application() {
    let count = std::env::var("LINTRA_CAD83_EVENT_COUNT")
        .unwrap_or_else(|_| "100".into())
        .parse::<usize>()
        .unwrap();
    assert!((1..=10_000).contains(&count));
    let f = Fixture::new();
    let (dir, mut repo) = archive();
    let schema = declaration();
    let mut milliseconds = Vec::new();
    for unit in ["501", "502"] {
        for quarter in 1..=3 {
            let base = rows(unit, quarter);
            let mut records = BTreeMap::new();
            for (trace, event_id, progressive_id) in [
                ("A", "1.23", None),
                ("B1", "2.1", Some("2.36")),
                ("B2", "3.1", Some("3.5")),
                ("C", "4.1", Some("4.11")),
                ("D", "5.1", Some("5.7")),
            ] {
                let declaration = schema["traces"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|t| t["id"] == trace)
                    .unwrap();
                let mut expanded = Vec::new();
                for event in 1..=count {
                    for (position, record) in base[trace].iter().enumerate() {
                        let mut record = record.clone();
                        for (id, number) in [
                            (Some(event_id), event),
                            (progressive_id, event * 10 + position),
                        ] {
                            if let Some(id) = id {
                                let field = declaration["fields"]
                                    .as_array()
                                    .unwrap()
                                    .iter()
                                    .find(|v| v["id"] == id)
                                    .unwrap();
                                let start =
                                    field["physical"]["start"].as_u64().unwrap() as usize - 1;
                                let width = field["physical"]["length"].as_u64().unwrap() as usize;
                                let value = format!("{number:0width$}");
                                record[start..start + width].copy_from_slice(value.as_bytes());
                            }
                        }
                        expanded.push(record);
                    }
                }
                records.insert(trace.into(), expanded);
            }
            let request = f.request(
                &format!("measure-{unit}-Q{quarter}"),
                unit,
                quarter,
                &records,
            );
            let started = std::time::Instant::now();
            let (outcome, sink) = execute(&f, &repo, request).unwrap();
            assert!(sink.errors().is_empty(), "{:?}", sink.errors());
            assert_eq!(
                summary(&outcome).completeness(),
                ValidationCompleteness::Complete
            );
            approve(outcome);
            drop(repo);
            repo = SQLitePersistenceAdapter::open(&dir.path().join("archive"), Some(KEY), &Keys)
                .unwrap();
            milliseconds.push(started.elapsed().as_secs_f64() * 1000.0);
        }
    }
    let mut sorted = milliseconds.clone();
    sorted.sort_by(f64::total_cmp);
    let db_bytes = fs::metadata(dir.path().join("archive/lintra.db"))
        .unwrap()
        .len();
    println!(
        "CAD83_MEASUREMENT {}",
        serde_json::json!({"events_per_namespace":count,"namespaces":2,"approved_snapshots":6,"samples_ms":milliseconds,"empirical_p95_ms":sorted[((sorted.len() as f64*0.95).ceil() as usize)-1],"database_bytes":db_bytes,"profile":"CAD/2024-06.runtime-candidate.1"})
    );
}

#[test]
fn source_mapping_retains_all_83_notes_layouts_and_complete_normative_keys() {
    let v = declaration();
    let mut count = 0;
    for trace in v["traces"].as_array().unwrap() {
        let id = trace["id"].as_str().unwrap();
        let expected: Value = serde_json::from_slice(
            &fs::read(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(format!("docs/normative/cad/{id}-fields.json")),
            )
            .unwrap(),
        )
        .unwrap();
        for field in trace["fields"].as_array().unwrap() {
            let source = expected["fields"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["id"] == field["id"])
                .unwrap();
            assert_eq!(field["name"], source["name"]);
            assert_eq!(field["regulatory_metadata"], source["regulatory_metadata"]);
            for property in ["start", "length", "type"] {
                assert_eq!(
                    field["physical"][property], source["physical"][property],
                    "{} {property}",
                    field["id"]
                );
            }
            count += 1;
        }
    }
    assert_eq!(count, 83);
    let c = v["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "C")
        .unwrap();
    assert_eq!(
        c["record_key"]["fields"],
        serde_json::json!(["4.1", "4.2", "4.4", "4.5", "4.11"])
    );
    let d = v["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "D")
        .unwrap();
    assert_eq!(
        d["record_key"]["fields"],
        serde_json::json!(["5.1", "5.2", "5.3", "5.4", "5.7"])
    );
    let join = d["joins"]
        .as_array()
        .unwrap()
        .iter()
        .find(|j| j["id"] == "D_TO_C_ACCESS")
        .unwrap();
    assert_eq!(
        join["source_fields"],
        serde_json::json!(["5.1", "5.2", "5.3", "5.4"])
    );
    assert_eq!(v["reference_data"].as_array().unwrap().len(), 2);
}
#[test]
fn cad_initial_annulled_in_t2_does_not_resurrect_for_t3_reevaluation() {
    let f = Fixture::new();
    let (dir, repo) = archive();
    let mut t1 = f.request("T1", "501", 1, &rows("501", 1));
    t1.origins.push(origin());
    approve(execute(&f, &repo, t1).unwrap().0);
    drop(repo);
    let repo =
        SQLitePersistenceAdapter::open(&dir.path().join("archive"), Some(KEY), &Keys).unwrap();
    let empty = BTreeMap::from([
        ("A".into(), vec![]),
        ("B1".into(), vec![]),
        ("B2".into(), vec![]),
        ("C".into(), vec![]),
        ("D".into(), vec![]),
    ]);
    approve(
        execute(&f, &repo, f.request("T2", "501", 2, &empty))
            .unwrap()
            .0,
    );
    let mut records = rows("501", 3);
    records.get_mut("B1").unwrap().remove(0);
    let (result, sink) = execute(&f, &repo, f.request("T3-invalid", "501", 3, &records)).unwrap();
    assert_eq!(summary(&result).run_status, RunStatus::CompletedInvalid);
    assert!(has_code(&sink, "E_CAD_INITIAL_EVALUATION_REQUIRED"));
    assert!(matches!(
        result,
        HistoricalValidationOutcome::ValidationOnly(_)
    ));
    assert_eq!(
        repo.current_generation(&namespace("501")).unwrap(),
        Some(SnapshotRevision::new(2))
    );
    approve(
        execute(&f, &repo, f.request("T3", "501", 3, &rows("501", 3)))
            .unwrap()
            .0,
    );
}
#[test]
fn cad_namespaces_with_the_same_event_are_independent_and_unknown_is_not_a_violation() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    approve(
        execute(&f, &repo, f.request("T1-501", "501", 1, &rows("501", 1)))
            .unwrap()
            .0,
    );
    let mut other = rows("502", 1);
    other.insert("B1".into(), vec![evaluation("2", "01032026", 2)]);
    let (result, sink) = execute(&f, &repo, f.request("T1-502-unknown", "502", 1, &other)).unwrap();
    assert_eq!(summary(&result).run_status, RunStatus::CompletedValid);
    assert_eq!(
        summary(&result).completeness(),
        ValidationCompleteness::Partial
    );
    assert!(!has_code(&sink, "E_CAD_INITIAL_EVALUATION_REQUIRED"));
    assert!(matches!(
        result,
        HistoricalValidationOutcome::ValidationOnly(_)
    ));
    approve(
        execute(&f, &repo, f.request("T1-502", "502", 1, &rows("502", 1)))
            .unwrap()
            .0,
    );
    for unit in ["501", "502"] {
        assert_eq!(
            repo.current_generation(&namespace(unit)).unwrap(),
            Some(SnapshotRevision::new(1))
        );
    }
}
#[test]
fn normative_dates_professional_15_and_invalid_dates_keep_distinct_outcomes() {
    let f = Fixture::new();
    for (start, invalid) in [("01012024", false), ("01012025", true), ("99012025", false)] {
        let (_dir, repo) = archive();
        let mut records = rows("501", 1);
        set("B1", &mut records.get_mut("B1").unwrap()[0], "2.4", start);
        set("B1", &mut records.get_mut("B1").unwrap()[0], "2.9", start);
        set("C", &mut records.get_mut("C").unwrap()[0], "4.5", "15");
        set("D", &mut records.get_mut("D").unwrap()[0], "5.4", "15");
        let (result, sink) = execute(&f, &repo, f.request("T1", "501", 1, &records)).unwrap();
        assert_eq!(
            has_code(&sink, "E_CAD_PROFESSIONAL_15_AFTER_2024"),
            invalid,
            "{start}: {:?}",
            sink.errors()
        );
        if start == "01012024" {
            assert_eq!(summary(&result).run_status, RunStatus::CompletedValid);
            assert!(sink.errors().is_empty());
        } else {
            assert_eq!(summary(&result).run_status, RunStatus::CompletedInvalid);
        }
    }
}
/// T-UR-077 (G03): position 60 of 2.22 is 1 or 2 for a UCPDOM evaluation and
/// a space for the other type, on the composed operational profile.
#[test]
fn t70_position_60_follows_the_evaluation_type_in_full() {
    let f = Fixture::new();
    for (kind, sixty, valid) in [
        (b'1', b' ', true),
        (b'1', b'1', false),
        (b'1', b'2', false),
        (b'2', b'1', true),
        (b'2', b'2', true),
        (b'2', b' ', false),
    ] {
        let (_dir, repo) = archive();
        let mut records = rows("501", 1);
        records.insert("B1".into(), vec![evaluation_t70(kind, sixty)]);
        let (result, sink) = execute(&f, &repo, f.request("T1", "501", 1, &records)).unwrap();
        let case = format!("{} {:?}: {:?}", kind as char, sixty as char, sink.errors());
        assert_eq!(sink.errors().len(), usize::from(!valid), "{case}");
        assert_eq!(has_code(&sink, "E_CROSS_FIELD"), !valid, "{case}");
        assert_eq!(
            summary(&result).run_status,
            if valid {
                RunStatus::CompletedValid
            } else {
                RunStatus::CompletedInvalid
            },
            "{case}"
        );
        assert_eq!(
            matches!(result, HistoricalValidationOutcome::Preview(_)),
            valid,
            "{case}"
        );
    }
}
#[test]
fn all_suspension_reasons_apply_to_interior_home_access_and_boundaries_remain_allowed() {
    let f = Fixture::new();
    for (begin, end, violation) in [
        ("01022026", "01042026", true),
        ("01032026", "01042026", false),
        ("01022026", "01032026", false),
    ] {
        let (_dir, repo) = archive();
        let mut records = rows("501", 1);
        records.insert(
            "B2".into(),
            vec![row(
                "B2",
                &[
                    ("3.1", EVENT),
                    ("3.2", begin),
                    ("3.3", end),
                    ("3.4", "7"),
                    ("3.5", "000000000002"),
                ],
            )],
        );
        let (result, sink) = execute(&f, &repo, f.request("T1", "501", 1, &records)).unwrap();
        assert_eq!(
            has_code(&sink, "E_CAD_HOME_ACCESS_DURING_SUSPENSION"),
            violation,
            "{:?}",
            sink.errors()
        );
        // The fields of the other trace are named too.
        let names = "La data cade all’interno di un periodo escluso, estremi non compresi. Campi controllati: 4.2 (Data accesso), 3.2 (Data inizio sospensione, tracciato B2), 3.3 (Data fine sospensione, tracciato B2)";
        for error in sink.errors() {
            assert!(error.message.contains(names), "{}", error.message);
        }
        assert_eq!(
            summary(&result).run_status,
            if violation {
                RunStatus::CompletedInvalid
            } else {
                RunStatus::CompletedValid
            }
        );
    }
}
#[test]
fn missing_d_with_proceed_is_partial_validation_only_and_not_a_fake_empty_file() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let mut records = rows("501", 1);
    records.remove("D");
    let mut request = f.request("T1", "501", 1, &records);
    request.proceed_consent = Some(
        MissingTraceProceedConsent::new(
            vec![TraceId("D".into())],
            chrono::DateTime::parse_from_rfc3339("2026-03-01T00:00:00Z")
                .unwrap()
                .to_utc(),
        )
        .unwrap(),
    );
    let (result, sink) = execute(&f, &repo, request).unwrap();
    assert_eq!(summary(&result).run_status, RunStatus::CompletedValid);
    assert_eq!(
        summary(&result).completeness(),
        ValidationCompleteness::Partial
    );
    assert!(sink.errors().is_empty());
    assert!(matches!(
        result,
        HistoricalValidationOutcome::ValidationOnly(_)
    ));
    assert_eq!(repo.current_generation(&namespace("501")).unwrap(), None);
}

/// U-CAD-04: a reevaluation with no initial and no origin is listed as a
/// missing origin of that same run; the attestation built from the listing
/// names exactly that entity, so the next run reaches the C1 verdict.
#[test]
fn missing_origin_is_listed_by_the_same_run_and_its_attestation_resolves_it() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
    let service = HistoricalValidationService::new(&f.service, &repo, &protector);
    let run = |origins: Vec<HistoricalOriginAttestation>,
               missing: &mut Vec<MissingHistoricalOrigin>| {
        let mut records = rows("501", 1);
        records.insert("B1".into(), vec![evaluation("2", "01032026", 2)]);
        let mut request = f.request("missing-origin", "501", 1, &records);
        request.origins = origins;
        let mut sink = VecSink::default();
        let outcome = service.validate_snapshot_with_missing_origins(
            request,
            &mut sink,
            &mut Audit,
            &mut |_| {},
            &CancellationToken::default(),
            missing,
        );
        outcome.map(|o| (summary(&o).clone(), sink))
    };
    let mut missing = Vec::new();
    let (first, sink) = run(Vec::new(), &mut missing).unwrap();
    assert_eq!(first.completeness(), ValidationCompleteness::Partial);
    assert!(!has_code(&sink, "E_CAD_INITIAL_EVALUATION_REQUIRED"));
    assert_eq!(missing.len(), 1, "{missing:?}");
    let event = missing[0].clone();
    assert_eq!(event.join_id(), &JoinId("B1_INITIAL_HISTORY".into()));
    assert_eq!(event.trace_id(), &TraceId("B1".into()));
    assert_eq!(event.lines(), [1]);
    let display = event.correlation_display();
    assert_eq!(display.len(), 1);
    assert_eq!(display[0].1.display, EVENT);
    assert_eq!(display[0].1.raw_hex, None);
    assert!(!format!("{event:?}").contains(EVENT));

    let document = b"Public synthetic origin evidence, no patient data.";
    let digest = Sha256Digest(Sha256::digest(document).into());
    let attest = |quarter, expected: &Sha256Digest| {
        event.attest(
            2026,
            quarter,
            "cad83-public-origin-document".into(),
            "public-synthetic-curator".into(),
            FixedClock.now(),
            document,
            expected.clone(),
        )
    };
    // The document must be the one whose hash the operator declared.
    assert!(attest(1, &Sha256Digest([0; 32])).is_err());
    // An origin after the run's period is refused by the run, not trusted.
    assert!(matches!(
        run(vec![attest(2, &digest).unwrap()], &mut missing),
        Err(HistoricalValidationError::InvalidRequest)
    ));
    assert!(missing.is_empty());

    let (second, sink) = run(vec![attest(1, &digest).unwrap()], &mut missing).unwrap();
    assert_eq!(second.run_status, RunStatus::CompletedInvalid);
    assert!(has_code(&sink, "E_CAD_INITIAL_EVALUATION_REQUIRED"));
    assert!(missing.is_empty(), "{missing:?}");

    // A live initial needs no origin: nothing is listed.
    let mut request = f.request("complete", "501", 1, &rows("501", 1));
    request.origins = Vec::new();
    service
        .validate_snapshot_with_missing_origins(
            request,
            &mut VecSink::default(),
            &mut Audit,
            &mut |_| {},
            &CancellationToken::default(),
            &mut missing,
        )
        .unwrap();
    assert!(missing.is_empty());
}

/// T-UR-078: the initial evaluation is a requirement of the event, so an event
/// left without B1 rows has it too.
#[test]
fn an_event_without_evaluations_still_needs_a_live_initial() {
    let f = Fixture::new();
    for (attested, sent) in [(true, true), (false, true), (true, false)] {
        let (_dir, repo) = archive();
        let mut first = f.request("T1", "501", 1, &rows("501", 1));
        if attested {
            first.origins.push(origin());
        }
        approve(execute(&f, &repo, first).unwrap().0);
        let mut records = rows("501", 2);
        for trace in ["B1", "B2", "C", "D"] {
            records.insert(trace.into(), Vec::new());
        }
        if !sent {
            records.remove("B1");
        }
        let mut request = f.request("T2", "501", 2, &records);
        if !sent {
            request.proceed_consent = Some(
                MissingTraceProceedConsent::new(
                    vec![TraceId("B1".into())],
                    FixedClock.now().into(),
                )
                .unwrap(),
            );
        }
        let protector = protector();
        let mut sink = VecSink::default();
        let mut missing = Vec::new();
        let result = HistoricalValidationService::new(&f.service, &repo, &protector)
            .validate_snapshot_with_missing_origins(
                request,
                &mut sink,
                &mut Audit,
                &mut |_| {},
                &CancellationToken::default(),
                &mut missing,
            )
            .unwrap();
        let found: Vec<_> = sink
            .errors()
            .iter()
            .map(|e| (e.code.as_symbol().unwrap(), e.trace_id.0.as_str()))
            .collect();
        let control = summary(&result)
            .full_validation
            .as_ref()
            .unwrap()
            .controls
            .iter()
            .find(|c| c.rule_id == "CAD-EVENT-INITIAL-HISTORY")
            .unwrap()
            .clone();
        match (attested, sent) {
            // Annulled, with its whole history covered.
            (true, true) => assert_eq!(found, [("E_CAD_INITIAL_EVALUATION_REQUIRED", "A")]),
            // Annulled, but nobody attests where the event began.
            (false, true) => {
                assert!(found.is_empty(), "{found:?}");
                assert_eq!(control.unknown, 1);
                assert_eq!(missing.len(), 1);
                assert_eq!(missing[0].join_id(), &JoinId("A_INITIAL_HISTORY".into()));
                assert_eq!(missing[0].trace_id(), &TraceId("A".into()));
            }
            // B1 not sent annuls nothing: the approved initial is still alive.
            _ => {
                assert!(found.is_empty(), "{found:?}");
                assert_eq!(control.satisfied, 1);
            }
        }
        assert!(matches!(
            result,
            HistoricalValidationOutcome::ValidationOnly(_)
        ));
    }
}

/// IR-03: with B1 rows of its own the event is asked there, and the rule on A
/// says so: never a historical True, whatever those rows prove.
#[test]
fn the_event_rule_is_not_applicable_where_the_evaluations_answer() {
    let f = Fixture::new();
    let initial = rows("501", 1)["B1"][0].clone();
    let again = |day: &str, progressive| evaluation("2", day, progressive);
    // Satisfied, not applicable, unknown and skipped of A, then of B1.
    // The rule on B1 is about reevaluations: an initial row satisfies it.
    type Case = (&'static str, Option<Vec<Vec<u8>>>, [u64; 4], [u64; 4]);
    let cases: [Case; 5] = [
        (
            "valid initial",
            Some(vec![initial.clone()]),
            [0, 1, 0, 0],
            [1, 0, 0, 0],
        ),
        (
            "no initial, no origin",
            Some(vec![again("01032026", 2)]),
            [0, 1, 0, 0],
            [0, 0, 1, 0],
        ),
        (
            "the only initial repeats a key",
            Some(vec![again("01032026", 1), initial, again("02032026", 2)]),
            [0, 1, 0, 0],
            [1, 0, 2, 0],
        ),
        ("empty file", Some(vec![]), [0, 0, 1, 0], [0; 4]),
        ("file left out", None, [0, 0, 1, 0], [0; 4]),
    ];
    for (case, evaluations, a, b1) in cases {
        let (_dir, repo) = archive();
        let mut records = rows("501", 1);
        for trace in ["B1", "B2", "C", "D"] {
            records.insert(trace.into(), Vec::new());
        }
        let omitted = evaluations.is_none();
        match evaluations {
            Some(rows) => records.insert("B1".into(), rows),
            None => records.remove("B1"),
        };
        let mut request = f.request("T1", "501", 1, &records);
        if omitted {
            request.proceed_consent = Some(
                MissingTraceProceedConsent::new(
                    vec![TraceId("B1".into())],
                    FixedClock.now().into(),
                )
                .unwrap(),
            );
        }
        let (result, sink) = execute(&f, &repo, request).unwrap();
        let full = summary(&result).full_validation.as_ref().unwrap().clone();
        let counts = |trace: &str| {
            let found = full.controls.iter().find(|c| {
                c.trace_id.0 == trace
                    && c.rule_id
                        == if trace == "A" {
                            "CAD-EVENT-INITIAL-HISTORY"
                        } else {
                            "CAD-INITIAL-HISTORY"
                        }
            });
            let c = found.unwrap_or_else(|| panic!("{:?}", full.controls));
            [c.satisfied, c.not_applicable, c.unknown, c.skipped]
        };
        assert_eq!(
            (counts("A"), counts("B1")),
            (a, b1),
            "{case}: {:?}",
            sink.errors()
        );
    }
}

/// T-UR-079: the prescribed code for a provision without its access.
#[test]
fn a_provision_without_access_has_the_prescribed_code() {
    let f = Fixture::new();
    let mut other = rows("501", 1);
    set("C", &mut other.get_mut("C").unwrap()[0], "4.4", "2");
    let mut empty = rows("501", 1);
    empty.insert("C".into(), Vec::new());
    for (records, missing) in [(empty, true), (other, true), (rows("501", 1), false)] {
        let (_dir, repo) = archive();
        let (_, sink) = execute(&f, &repo, f.request("T1", "501", 1, &records)).unwrap();
        assert_eq!(
            has_code(&sink, "E_CAD_MISSING_ACCESS_FOR_PROVISION"),
            missing,
            "{:?}",
            sink.errors()
        );
        assert!(!has_code(&sink, "E_CAD_RELATED_RECORD_MISSING"));
    }
    let (_dir, repo) = archive();
    let mut records = rows("501", 1);
    records.remove("C");
    let mut request = f.request("T1", "501", 1, &records);
    request.proceed_consent = Some(
        MissingTraceProceedConsent::new(vec![TraceId("C".into())], FixedClock.now().into())
            .unwrap(),
    );
    let (result, sink) = execute(&f, &repo, request).unwrap();
    assert!(sink.errors().is_empty(), "{:?}", sink.errors());
    assert_eq!(
        summary(&result).completeness(),
        ValidationCompleteness::Partial
    );
}

/// T-UR-080: two accesses or two provisions of one event cannot share the
/// identifier. The second row is the violation and nothing is published.
#[test]
fn a_progressive_repeated_within_the_event_is_a_violation_of_its_row() {
    let f = Fixture::new();
    for (trace, date) in [("C", "4.2"), ("D", "5.2")] {
        let (_dir, repo) = archive();
        let mut records = rows("501", 1);
        if trace == "D" {
            let mut access = records["C"][0].clone();
            set("C", &mut access, "4.2", "02032026");
            set("C", &mut access, "4.11", "000000000002");
            records.get_mut("C").unwrap().push(access);
        }
        let mut second = records[trace][0].clone();
        set(trace, &mut second, date, "02032026");
        records.get_mut(trace).unwrap().push(second);
        let (result, sink) = execute(&f, &repo, f.request("T1", "501", 1, &records)).unwrap();
        assert_eq!(summary(&result).run_status, RunStatus::CompletedInvalid);
        let found: Vec<_> = sink
            .errors()
            .iter()
            .map(|e| (e.trace_id.0.as_str(), e.line_number))
            .collect();
        assert_eq!(found, [(trace, 2)], "{:?}", sink.errors());
        assert!(matches!(
            result,
            HistoricalValidationOutcome::ValidationOnly(_)
        ));
        assert_eq!(repo.current_generation(&namespace("501")).unwrap(), None);
    }
}

// U-CAD-07: read-only consultation of the committed history.

/// Audit sink that keeps what the core emitted, to compare a later read.
#[derive(Default)]
struct Captured {
    diffs: Vec<Value>,
    counts: Option<HistoricalAuditCounts>,
    traces: Option<Value>,
}
impl HistoricalAuditSink for Captured {
    fn on_diff(&mut self, diff: &HistoricalDiff) -> Result<(), ReportError> {
        self.diffs.push(serde_json::to_value(diff).unwrap());
        Ok(())
    }
    fn on_summary(&mut self, summary: &HistoricalAuditSummary) -> Result<(), ReportError> {
        self.counts = Some(summary.counts.clone());
        self.traces = Some(serde_json::to_value(&summary.metadata.traces).unwrap());
        Ok(())
    }
}
fn protector() -> IdentityProtector {
    IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap()
}
fn approve_captured(
    f: &Fixture,
    repo: &SQLitePersistenceAdapter,
    id: &str,
    unit: &str,
    quarter: u8,
) -> Captured {
    let protector = protector();
    let mut audit = Captured::default();
    let outcome = HistoricalValidationService::new(&f.service, repo, &protector)
        .validate_snapshot(
            f.request(id, unit, quarter, &rows(unit, quarter)),
            &mut VecSink::default(),
            &mut audit,
            &mut |_| {},
            &CancellationToken::default(),
        )
        .unwrap();
    approve(outcome);
    audit
}
fn read_line(
    f: &Fixture,
    repo: &SQLitePersistenceAdapter,
    unit: &str,
) -> Result<HistoricalNamespaceRead, HistoricalValidationError> {
    HistoricalValidationService::new(&f.service, repo, &protector()).history_namespace(
        &key(),
        &BTreeMap::from([("sending_ulss".into(), NamespaceValue::String(unit.into()))]),
    )
}
fn committed_audit(
    repo: &SQLitePersistenceAdapter,
    line: &HistoricalNamespaceRead,
    revision: u64,
) -> Result<Captured, HistoricalAuditError> {
    let protector = protector();
    let snapshot = repo
        .load_snapshot(&line.namespace, SnapshotRevision::new(revision))
        .unwrap()
        .unwrap();
    let service = HistoricalAuditService::for_profile(&line.profile, &protector, repo);
    let prepared = service.prepare_committed(&snapshot, &CancellationToken::default())?;
    let mut read = Captured {
        traces: Some(serde_json::to_value(&prepared.metadata().traces).unwrap()),
        ..Default::default()
    };
    let summary = prepared.write_diffs(&CancellationToken::default(), |diff| {
        read.diffs.push(serde_json::to_value(diff).unwrap());
        Ok(())
    })?;
    read.counts = Some(summary.counts);
    Ok(read)
}

#[test]
fn a_committed_revision_reads_back_the_exact_audit_of_its_approval() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    let approved: Vec<Captured> = (1..=3)
        .map(|quarter| approve_captured(&f, &repo, &format!("T{quarter}"), "501", quarter))
        .collect();
    let line = read_line(&f, &repo, "501").unwrap();
    assert_eq!(line.generation, Some(SnapshotRevision::new(3)));
    // Read after T3 is committed: revision 1 and 2 still compare only with
    // what preceded them, exactly as when they were approved.
    for (revision, at_approval) in (1..=3).zip(&approved) {
        let read = committed_audit(&repo, &line, revision)
            .unwrap_or_else(|e| panic!("revision {revision}: {e:?}"));
        assert_eq!(read.counts, at_approval.counts, "revision {revision}");
        assert_eq!(read.diffs, at_approval.diffs, "revision {revision}");
        assert_eq!(read.traces, at_approval.traces, "revision {revision}");
    }
    let second = committed_audit(&repo, &line, 2).unwrap();
    let counts = second.counts.unwrap();
    assert!(counts.inserted + counts.updated + counts.unchanged > 0);
    assert!(!second.diffs.is_empty());
}

#[test]
fn a_committed_revision_must_be_the_one_the_archive_holds() {
    let f = Fixture::new();
    let (_a, first) = archive();
    let (_b, second) = archive();
    for quarter in 1..=2 {
        approve_captured(&f, &first, &format!("T{quarter}"), "501", quarter);
    }
    approve_captured(&f, &second, "T1", "501", 1);
    approve_captured(&f, &second, "OTHER-T2", "501", 2);
    let line = read_line(&f, &first, "501").unwrap();
    let protector = protector();
    let foreign = second
        .load_snapshot(&line.namespace, SnapshotRevision::new(2))
        .unwrap()
        .unwrap();
    let service = HistoricalAuditService::for_profile(&line.profile, &protector, &first);
    assert!(matches!(
        service.prepare_committed(&foreign, &CancellationToken::default()),
        Err(HistoricalAuditError::InconsistentHistory)
    ));
}

#[test]
fn a_history_line_binds_exactly_its_namespace_parameters() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    assert_eq!(read_line(&f, &repo, "501").unwrap().generation, None);
    approve_captured(&f, &repo, "T1", "501", 1);
    let line = read_line(&f, &repo, "501").unwrap();
    assert_eq!(line.generation, Some(SnapshotRevision::new(1)));
    assert_eq!(line.namespace, namespace("501"));
    assert_eq!(read_line(&f, &repo, "502").unwrap().generation, None);
    let bind = |values: BTreeMap<String, NamespaceValue>| {
        HistoricalValidationService::new(&f.service, &repo, &protector())
            .history_namespace(&key(), &values)
    };
    let unit = (
        "sending_ulss".to_owned(),
        NamespaceValue::String("501".into()),
    );
    // A period narrows nothing in a read: refused, as an unknown or absent value.
    for values in [
        BTreeMap::from([unit.clone(), ("year".into(), NamespaceValue::Integer(2026))]),
        BTreeMap::from([("other".into(), NamespaceValue::String("501".into()))]),
        BTreeMap::from([(
            "sending_ulss".into(),
            NamespaceValue::String("not-a-unit".into()),
        )]),
        BTreeMap::new(),
    ] {
        assert!(
            matches!(
                bind(values.clone()),
                Err(HistoricalValidationError::Approval(
                    SessionApprovalError::InvalidBinding
                ))
            ),
            "{values:?}"
        );
    }
}

/// The raw bytes of `field` in a record of `trace` built by `row`.
fn raw_field<'r>(trace: &str, record: &'r [u8], field: &str) -> &'r [u8] {
    let schema = declaration();
    let t = schema["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == trace)
        .unwrap();
    let f = t["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == field)
        .unwrap();
    let start = f["physical"]["start"].as_u64().unwrap() as usize - 1;
    &record[start..start + f["physical"]["length"].as_u64().unwrap() as usize]
}

#[test]
fn a_typed_record_key_finds_its_last_occurrence_only_in_its_line() {
    let f = Fixture::new();
    let (_dir, repo) = archive();
    for quarter in 1..=3 {
        approve_captured(&f, &repo, &format!("T{quarter}"), "501", quarter);
    }
    approve_captured(&f, &repo, "T1-502", "502", 1);
    let protector = protector();
    let line = read_line(&f, &repo, "501").unwrap();
    let trace = TraceId("C".into());
    let fields = historical_record_key_fields(&line.profile, &trace).unwrap();
    let ids: Vec<_> = fields.iter().map(|f| f.field_id.0.as_str()).collect();
    assert_eq!(ids, ["4.1", "4.2", "4.4", "4.5", "4.11"]);
    let lookup = |line: &HistoricalNamespaceRead, record: &[u8], trim: bool| {
        let components: Vec<&[u8]> = ids
            .iter()
            .map(|id| {
                let raw = raw_field("C", record, id);
                if trim { raw.trim_ascii_end() } else { raw }
            })
            .collect();
        let identity = protect_historical_record_key(
            &line.profile,
            &line.namespace,
            &trace,
            &components,
            &protector,
        )
        .unwrap();
        repo.lookup_identity_occurrence(&line.namespace, &identity)
            .unwrap()
            .map(|o| (o.revision().value(), o.source().submission_id().to_owned()))
    };
    // The C record of each quarter: T1 and T2 were replaced, T3 is current.
    for (quarter, date) in [(1, "01032026"), (2, "01062026"), (3, "01092026")] {
        let record = access(date);
        let expected = Some((quarter, format!("T{quarter}")));
        assert_eq!(lookup(&line, &record, false), expected, "{date}");
        // The CAD key fields are `exact` and full width, so the trimmed form
        // is the same bytes; completion with a declared fill is covered by
        // `a_typed_key_component_is_completed_with_the_declared_fill`
        // (tests/history_audit.rs).
        assert_eq!(lookup(&line, &record, true), expected, "{date} trimmed");
    }
    assert_eq!(lookup(&line, &access("01122026"), false), None);
    let other = read_line(&f, &repo, "502").unwrap();
    assert_eq!(
        lookup(&other, &access("01032026"), false),
        Some((1, "T1-502".into()))
    );
    assert_eq!(lookup(&other, &access("01062026"), false), None);
    // Shape errors name the component, never its value.
    let long = vec![b'9'; fields[0].width + 1];
    let mut components: Vec<&[u8]> = vec![b"1"; ids.len()];
    components[0] = &long;
    for (components, index) in [(components, 0), (vec![&b"1"[..]; 2], 2)] {
        assert!(matches!(
            protect_historical_record_key(
                &line.profile,
                &line.namespace,
                &trace,
                &components,
                &protector
            ),
            Err(HistoricalProjectionError::KeyComponent { index: i }) if i == index
        ));
    }
    assert!(matches!(
        historical_record_key_fields(&line.profile, &TraceId("Z".into())),
        Err(HistoricalProjectionError::NotDeclared)
    ));
}

/// Drops the `is_present` that ADI-06 puts before a test of the same field.
fn without_guards(node: &mut Value) {
    match node {
        Value::Array(items) => items.iter_mut().for_each(without_guards),
        Value::Object(map) => {
            map.values_mut().for_each(without_guards);
            let Some(Value::Array(all)) = map.get_mut("and") else {
                return;
            };
            let guarded = |test: &Value, field: &Value| {
                let mut tests = ["eq", "ne", "in", "not_in"].iter();
                !field.is_null() && tests.any(|op| test[op]["ref"] == *field)
            };
            if all.len() > 1 && guarded(&all[1], &all[0]["is_present"]["ref"]) {
                all.remove(0);
            }
            if all.len() == 1 {
                *node = all.remove(0);
            }
        }
        _ => {}
    }
}

/// Author decisions of 2026-12-22 and 2026-12-23. Candidate 1 stays byte-identical:
/// every change lives in candidate 2.
#[test]
fn candidate_2_changes_only_what_its_readme_lists() {
    const NEXT: &str = "2024-06.runtime-candidate.2";
    let codes = |v: &Value| v.as_array().unwrap().clone();
    let mut expected = declaration();
    expected["schema_version"] = NEXT.into();
    let field = expected["traces"][0]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .position(|f| f["id"] == "1.1")
        .unwrap();
    let mut all = codes(&expected["parameters"][0]["allowed_values"]);
    all.extend(["901", "912", "952"].map(Value::from));
    expected["parameters"][0]["allowed_values"] = all.clone().into();
    expected["traces"][0]["fields"][field]["constraints"][0]["values"] = all.into();
    for (trace, progressive) in [("C", "4.11"), ("D", "5.7")] {
        let traces = expected["traces"].as_array_mut().unwrap();
        let trace = traces.iter_mut().find(|t| t["id"] == trace).unwrap();
        trace["unique_keys"] = serde_json::json!([{"fields": [progressive],
            "uniqueness_scope": "trace", "error_code": "E_CAD_DUPLICATE_PROGRESSIVE"}]);
    }
    // Conclusion 96 (ADI-07), and 2.28 forbidden for either of its two reasons.
    let mut b1 = expected["traces"][1]["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut();
    let conclusion = b1.find(|f| f["id"] == "2.7").unwrap();
    let mut all = codes(&conclusion["constraints"][0]["values"]);
    all.insert(all.iter().position(|v| v == "97").unwrap(), "96".into());
    conclusion["constraints"][0]["values"] = all.into();
    let network = b1.find(|f| f["id"] == "2.28").unwrap();
    network["presence"]["forbidden_if"] = serde_json::json!([
        {"ne": {"ref": {"field": "2.3"}, "value": "2"}},
        {"ne": {"ref": {"field": "2.27"}, "value": "1"}},
    ]);
    let path = profile_root().with_file_name(NEXT).join("flow.json");
    let mut actual: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let mut b1 = actual["traces"][1]["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut();
    let conclusion = b1.find(|f| f["id"] == "2.7").unwrap();
    let metadata = conclusion["regulatory_metadata"].as_object_mut().unwrap();
    assert!(metadata.remove("source_change").is_some());
    without_guards(&mut actual);
    assert_eq!(actual, expected);

    let f = Fixture::new();
    for unit in ["501", "901", "912", "952", "999"] {
        let (_dir, repo) = archive();
        let old = execute(&f, &repo, f.request("T1", unit, 1, &rows(unit, 1)));
        assert_eq!(old.is_ok(), unit == "501", "candidate 1, {unit}");
        let mut request = f.request("T1", unit, 1, &rows(unit, 1));
        request.validation.validation.schema_key.version = SchemaVersion(NEXT.into());
        let new = execute(&f, &repo, request);
        assert_eq!(new.is_ok(), unit != "999", "candidate 2, {unit}");
        if let Ok((_, sink)) = new {
            assert_eq!(sink.errors(), [], "candidate 2, {unit}");
        }
    }

    // Several accesses of one event are ordinary work: each has its own
    // progressive. Only a repeated progressive is wrong, on its own line.
    let second = |trace: &str, progressive: &str| {
        let (mut record, field) = match trace {
            "C" => (access("02032026"), "4.11"),
            _ => (provision("02032026"), "5.7"),
        };
        set(trace, &mut record, field, progressive);
        record
    };
    for (c, d, repeated) in [
        ("000000000002", "000000000098", None),
        ("000000000001", "000000000098", Some("C")),
        ("000000000002", "000000000099", Some("D")),
    ] {
        let mut files = rows("501", 1);
        files.get_mut("C").unwrap().push(second("C", c));
        files.get_mut("D").unwrap().push(second("D", d));
        let (_dir, repo) = archive();
        let mut request = f.request("T1", "501", 1, &files);
        request.validation.validation.schema_key.version = SchemaVersion(NEXT.into());
        let (outcome, sink) = execute(&f, &repo, request).unwrap();
        let found: Vec<_> = sink
            .errors()
            .iter()
            .map(|e| {
                (
                    e.code.as_symbol().unwrap(),
                    e.trace_id.0.as_str(),
                    e.line_number,
                )
            })
            .collect();
        let expected: Vec<_> = repeated
            .map(|trace| ("E_CAD_DUPLICATE_PROGRESSIVE", trace, 2))
            .into_iter()
            .collect();
        assert_eq!(found, expected);
        let approvable = matches!(outcome, HistoricalValidationOutcome::Preview(_));
        assert_eq!(approvable, repeated.is_none());
    }
}

/// Codes and fields found by a Full run of one ADI quarter, with the B1, C and D changes.
/// 2.22 of a UCPDOM evaluation, and of an ordinary one: position 60 (T-UR-077).
const T70_UCPDOM: &str = "2222222222222222222222222222222222222222222222222222222222222222222222";
const T70_ORDINARY: &str = "22222222222222222222222222222222222222222222222222222222222 2222222222";

fn adi_run(changes: [&[(&str, &str)]; 3]) -> (bool, Vec<(String, String, String)>) {
    let schema = adi();
    let mut files = rows("501", 1);
    // Ordinary ADI evaluation: heart failure, no concomitant pathology.
    let mut b1 = vec![("2.11", "K77"), ("2.37", "I50.9")];
    b1.extend(changes[0]);
    for (trace, changes) in [("B1", &b1[..]), ("C", changes[1]), ("D", changes[2])] {
        for record in files.get_mut(trace).unwrap() {
            *record = adi_record(&schema, trace, record, changes);
        }
    }
    let f = Fixture::with_data_of(ADI);
    let (_dir, repo) = archive();
    let mut request = f.request("T1", "501", 1, &files);
    request.validation.validation.schema_key.version = SchemaVersion(ADI.into());
    let (outcome, sink) = execute(&f, &repo, request).unwrap();
    let errors = sink.errors().iter().map(|e| {
        let field = e.field.as_ref().map(|f| f.id.0.clone());
        (
            e.code.as_symbol().unwrap().to_owned(),
            e.trace_id.0.clone(),
            field.unwrap_or_default(),
        )
    });
    let errors = errors.collect();
    let approvable = matches!(outcome, HistoricalValidationOutcome::Preview(_));
    (approvable, errors)
}

/// Positions, lengths and obligations of the ADI PDF of November 2026, B1 from
/// 2.29 on: everything before keeps the CAD layout, as do A, B2, C and D.
#[test]
fn adi_layout_follows_the_november_2026_source() {
    let schema = adi();
    let expected = [
        ("2.29", 160, 7),
        ("2.30", 167, 7),
        ("2.31", 174, 7),
        ("2.32", 181, 7),
        ("2.33", 188, 7),
        ("2.34", 195, 1),
        ("2.35", 196, 1),
        ("2.36", 197, 12),
        ("2.37", 209, 7),
        ("2.38", 216, 7),
    ];
    for (id, start, length) in expected {
        let physical = &adi_field(&schema, "B1", id)["physical"];
        assert_eq!(physical["start"], start, "{id}");
        assert_eq!(physical["length"], length, "{id}");
    }
    let traces = schema["traces"].as_array().unwrap().iter();
    let lengths: Vec<_> = traces.map(|t| t["record_length"].clone()).collect();
    assert_eq!(lengths, [218, 222, 41, 45, 39]);
    let old = declaration();
    for trace in old["traces"].as_array().unwrap() {
        let id = trace["id"].as_str().unwrap();
        for field in trace["fields"].as_array().unwrap() {
            let name = field["id"].as_str().unwrap();
            if !expected.iter().any(|(moved, ..)| *moved == name) {
                let now = adi_field(&schema, id, name);
                assert_eq!(now["physical"], field["physical"], "{name}");
            }
        }
    }
}

/// Expected outcomes come from the ADI source and the author's answers of 2026-12-22.
#[test]
fn adi_accepts_and_rejects_what_the_source_and_the_decisions_say() {
    type Change<'a> = &'a [(&'a str, &'a str)];
    type Refused<'a> = (Vec<(&'a str, &'a str)>, &'a str, &'a str);
    let ucpdom: Vec<(&str, &str)> = vec![
        ("2.22", T70_UCPDOM),
        ("2.5", "1"),
        ("2.27", "1"),
        ("2.28", "1"),
        ("2.29", "R52.200"),
        ("2.34", "1"),
        ("2.35", "1"),
    ];
    let with = |kind, extra: Change<'static>| {
        let mut all = ucpdom.clone();
        all.push(("2.3", kind));
        all.extend(extra);
        all
    };
    let closed = |reason| vec![("2.6", "31032026"), ("2.7", reason)];
    let valid: Vec<Vec<(&str, &str)>> = vec![
        vec![],
        vec![("2.2", "15")],
        closed("96"),
        // Concomitant pathology present in both codings.
        vec![("2.12", "K86"), ("2.38", "I10")],
        // Types 2 and 3 are both UCPDOM (ADI-01).
        with("2", &[]),
        with("3", &[]),
        // Stage I ulcer: workbook and PDF spelling (ADI-04).
        with("3", &[("2.29", "L89.09"), ("2.30", "L89.0")]),
    ];
    for b1 in valid {
        assert_eq!(adi_run([&b1, &[], &[]]), (true, vec![]), "{b1:?}");
    }
    // Health assistant access with its provision (ADI-03), in a service centre.
    let c: Change = &[("4.5", "72"), ("4.7", "7")];
    assert_eq!(adi_run([&[], c, &[("5.4", "72")]]), (true, vec![]));

    let reference = "E_REFERENCE_DATA";
    let forbidden = "E_FORBIDDEN_FIELD";
    let invalid: Vec<Refused> = vec![
        (vec![("2.37", "I509")], reference, "2.37"),
        (vec![("2.37", "I50.X")], reference, "2.37"),
        (vec![("2.37", "")], "E_REQUIRED_FIELD", "2.37"),
        (vec![("2.12", "K86"), ("2.38", "I10.X")], reference, "2.38"),
        (vec![("2.12", "K86")], "E_CONDITIONAL_REQUIRED", "2.38"),
        (vec![("2.38", "I10")], forbidden, "2.38"),
        (vec![("2.11", "K01")], reference, "2.11"),
        // 000 means "no concomitant pathology", so it is not a main one.
        (vec![("2.11", "000")], reference, "2.11"),
        (vec![("2.12", "K01"), ("2.38", "I10")], reference, "2.12"),
        (vec![("2.29", "R52.200")], forbidden, "2.29"),
        (with("3", &[("2.29", "")]), "E_CONDITIONAL_REQUIRED", "2.29"),
        // A pathology is not a sign, an ICD-9 code is not ICD-10.
        (with("3", &[("2.29", "I50.9")]), reference, "2.29"),
        (with("2", &[("2.30", "78079")]), reference, "2.30"),
        // Both UCPDOM types need position 60 of 2.22, an ordinary one a space.
        (
            with("2", &[("2.22", T70_ORDINARY)]),
            "E_CROSS_FIELD",
            "2.22",
        ),
        (
            with("3", &[("2.22", T70_ORDINARY)]),
            "E_CROSS_FIELD",
            "2.22",
        ),
        (vec![("2.22", T70_UCPDOM)], "E_CROSS_FIELD", "2.22"),
    ];
    for (b1, code, field) in invalid {
        let expected = vec![(code.into(), "B1".into(), field.into())];
        assert_eq!(adi_run([&b1, &[], &[]]), (false, expected), "{b1:?}");
    }
    // Conclusion 10 is not for UCPDOM, 13 not for ordinary home care.
    for (kind, reason, refused) in [
        ("2", "10", true),
        ("3", "10", true),
        ("3", "13", false),
        ("1", "13", true),
        ("1", "10", false),
    ] {
        let mut b1 = if kind == "1" { vec![] } else { with(kind, &[]) };
        b1.extend(closed(reason));
        let (_, errors) = adi_run([&b1, &[], &[]]);
        let found: Vec<_> = errors.iter().map(|e| e.0.as_str()).collect();
        let expected: &[&str] = if refused {
            &["E_CAD_CONCLUSION_CODE"]
        } else {
            &[]
        };
        assert_eq!(found, expected, "{kind} {reason}");
    }
}

/// A blank field that other fields depend on is one ordinary error on its
/// record: candidate 1 of 2024-06 stops the whole run instead (ADI-06).
#[test]
fn adi_reports_a_blank_controlling_field_without_stopping_the_run() {
    let required = |trace: &str, field: &str| {
        (
            "E_REQUIRED_FIELD".to_owned(),
            trace.to_owned(),
            field.to_owned(),
        )
    };
    let blank_kind = adi_run([&[("2.3", "0")], &[], &[]]);
    assert_eq!(blank_kind, (false, vec![required("B1", "2.3")]));
    let network = [
        ("2.3", "3"),
        ("2.22", T70_UCPDOM),
        ("2.5", "1"),
        ("2.27", "0"),
        ("2.29", "R05"),
        ("2.34", "1"),
        ("2.35", "1"),
    ];
    let (_, errors) = adi_run([&network, &[], &[]]);
    let missing = ("E_CONDITIONAL_REQUIRED".into(), "B1".into(), "2.27".into());
    assert_eq!(errors, [missing]);
    let (approvable, errors) = adi_run([&[], &[("4.5", "00")], &[]]);
    assert!(!approvable);
    assert!(errors.contains(&required("C", "4.5")), "{errors:?}");
}

/// Writes one field of a record in the layout of `schema`.
fn put(schema: &Value, trace: &str, record: &mut [u8], id: &str, value: &[u8]) {
    let physical = &adi_field(schema, trace, id)["physical"];
    let start = physical["start"].as_u64().unwrap() as usize - 1;
    let length = physical["length"].as_u64().unwrap() as usize;
    record[start..start + length].fill(b' ');
    record[start..start + value.len()].copy_from_slice(value);
}
/// Whatever field is blank, the run ends with an error on that field and never
/// stops: fields that other conditions read included (ADI-06).
#[test]
fn every_blank_field_is_reported_and_never_stops_the_run() {
    let ordinary: &[(&str, &str)] = &[];
    let closed: &[(&str, &str)] = &[("2.6", "31032026"), ("2.7", "96")];
    let ucpdom: &[(&str, &str)] = &[
        ("2.3", "2"),
        ("2.22", T70_UCPDOM),
        ("2.5", "1"),
        ("2.27", "1"),
        ("2.28", "1"),
        ("2.34", "1"),
        ("2.35", "1"),
    ];
    let mut wrong = Vec::new();
    for version in ["2024-06.runtime-candidate.2", ADI] {
        let path = profile_root().with_file_name(version).join("flow.json");
        let schema: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        let f = Fixture::with_data_of(version);
        for (case, changes) in [
            ("ordinary", ordinary),
            ("closed", closed),
            ("ucpdom", ucpdom),
        ] {
            let mut files = rows("501", 1);
            let suspension = [
                ("3.1", EVENT),
                ("3.2", "15012026"),
                ("3.3", "20012026"),
                ("3.4", "1"),
                ("3.5", "000000000001"),
            ];
            files.insert("B2".into(), vec![row("B2", &suspension)]);
            let mut b1 = changes.to_vec();
            if version == ADI {
                files = adi_rows(&files);
            }
            if case == "ucpdom" {
                b1.push(("2.29", if version == ADI { "R05" } else { "7862" }));
            }
            let record = &mut files.get_mut("B1").unwrap()[0];
            for (id, value) in b1 {
                put(&schema, "B1", record, id, value.as_bytes());
            }
            for trace in schema["traces"].as_array().unwrap() {
                let name = trace["id"].as_str().unwrap();
                if case != "ordinary" && name != "B1" {
                    continue; // the case changes B1 only
                }
                for field in trace["fields"].as_array().unwrap() {
                    let id = field["id"].as_str().unwrap();
                    let mut files = files.clone();
                    let Some(record) = files.get_mut(name).unwrap().first_mut() else {
                        continue;
                    };
                    let blank = field["missing_value"]["raw"].as_str().unwrap_or("");
                    put(&schema, name, record, id, blank.as_bytes());
                    let (_dir, repo) = archive();
                    let mut request = f.request("T1", "501", 1, &files);
                    request.validation.validation.schema_key.version =
                        SchemaVersion(version.into());
                    match execute(&f, &repo, request) {
                        Err(error) => wrong.push(format!("{version} {case} {id}: {error:?}")),
                        Ok((_, sink)) => {
                            let named = sink
                                .errors()
                                .iter()
                                .any(|e| e.field.as_ref().is_some_and(|f| f.id.0 == id));
                            if field["presence"]["base"] == "required" && !named {
                                wrong.push(format!("{version} {case} {id}: not reported"));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
