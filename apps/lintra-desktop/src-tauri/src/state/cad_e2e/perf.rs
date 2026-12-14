//! U-PERF-02: cost of the operational CAD83 profile (its real rules, through
//! the historical executor) on the observed CAD shape of
//! REPRESENTATIVE_WORKLOADS.json, the volume T-MIG-P7-04 could only give a
//! rule-less synthetic flow. The same files are measured twice:
//!
//! - **direct**: `HistoricalValidationService::validate_snapshot` and
//!   `approve_reviewed` called in this process, as the CLI and the worker do;
//! - **bridge**: the same run through `AppState::handle` with the frames of
//!   `cad_e2e` (native dialogs scripted), so the difference is the cost of
//!   the bridge: jobs, spools, report publication and index, the four files
//!   the approval writes.
//!
//! T1 is the first quarter on an empty archive; T2 the second quarter on the
//! approved T1 baseline, where the history lookups (C1 origins, progressive
//! invariants) read SQLite. Every repetition starts from a fresh archive.
//! Each run must be `completed_valid`, without diagnostics, with the
//! records of every trace equal to `counts.json`, before any time is kept
//! (`check_direct`, `check_bridge`; also the untimed T1 of a T2).
//!
//! Two shapes of the same files:
//!
//! - **canonical** (`cad83-canonical-t1-*`): the observed submission, B2
//!   absent (REPRESENTATIVE_WORKLOADS: `not_supplied`). The run needs the
//!   PROCEED consent and ends `completed_valid` but `partial`, a validation
//!   only, never approvable: the validation is measured, there is no
//!   approval to measure;
//! - **approvable variant** (`cad83-t1-*`, `cad83-t2-*`): B2 present and
//!   empty, synthetic, so the run is complete and its approval and the T2
//!   on the approved T1 can be measured. Not the canonical workload.
//!
//! Not a gate and not run by default: `#[ignore]`, one scenario per process
//! so VmHWM belongs to it; the inputs are written once by
//! `perf_write_cad83_inputs` and checked by `tests/perf_manifest.py`:
//!
//! ```text
//! LINTRA_PERF_INPUTS_DIR=<dir> cargo test --release … perf_write_cad83_inputs -- --ignored
//! LINTRA_PERF_SCENARIO=cad83-t1-direct LINTRA_PERF_INPUTS_DIR=<dir> \
//!   cargo test --release … perf_cad83 -- --ignored --nocapture
//! ```
//!
//! The data are synthetic and public (the `cad83_records` templates, no
//! PHI).
use super::*;
use crate::state::perf::{available_mib, memory, ms, stats};
use lintra::{
    CancellationToken, DatasetPreparationPolicy, FilePersistenceKeyProvider,
    FileSystemReferenceDataPreparer, FileSystemSchemaRepository, FlowId, FlowValidationInput,
    HistoricalAuditSink, HistoricalAuditSummary, HistoricalDiff,
    HistoricalSnapshotValidationRequest, HistoricalValidationOutcome, HistoricalValidationRequest,
    HistoricalValidationService, InputSource, MissingTraceProceedConsent, NamespaceValue,
    NewlinePolicy, ProgressEvent, RawResolvedEncoding, RecordLengthPolicy, ReportError, RunStatus,
    SQLitePersistenceAdapter, SchemaCompiler, SchemaKey, SchemaRegistry, SchemaVersion, TraceId,
    TraceValidationInput, ValidationCompleteness, ValidationMode, ValidationOptions,
    ValidationPhase, ValidationRequest, ValidationScope, ValidationService, VecSink,
};
use std::{io::BufWriter, io::Write, sync::Arc};

const UNIT: &str = "501";
/// Default repetitions; `LINTRA_PERF_REPEATS` overrides (a T2 repetition
/// also approves T1 first, minutes at the observed shape).
const REPEATS: usize = 5;
/// Observed counts (REPRESENTATIVE_WORKLOADS.json): A, B1, C, D.
const OBSERVED: [usize; 4] = [2748, 2825, 45_104, 137_249];
/// File order of a submission, as `history_run_traces` lists them.
const TRACES: [&str; 5] = ["A", "B1", "B2", "C", "D"];

/// Byte span (0-based start, width) of a field of a trace.
fn span(declaration: &Value, trace: &str, id: &str) -> (usize, usize) {
    let fields = declaration["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == trace)
        .unwrap()["fields"]
        .as_array()
        .unwrap();
    let field = fields.iter().find(|f| f["id"] == id).unwrap();
    (
        field["physical"]["start"].as_u64().unwrap() as usize - 1,
        field["physical"]["length"].as_u64().unwrap() as usize,
    )
}

/// Overwrites a field of a template record, left-aligned and space padded.
fn put(record: &mut [u8], (start, width): (usize, usize), value: &str) {
    assert!(value.len() <= width);
    record[start..start + width].fill(b' ');
    record[start..start + value.len()].copy_from_slice(value.as_bytes());
}

/// Day `j` of quarter `q` (DDMMYYYY, days 02–28 so every month has them).
fn date(quarter: u8, j: usize) -> String {
    let month = 3 * (usize::from(quarter) - 1) + 1 + (j / 27) % 3;
    format!("{:02}{month:02}2026", 2 + j % 27)
}

/// `n` split over `events`: the first `n % events` events get one more.
fn share(n: usize, events: usize, event: usize) -> usize {
    n / events + usize::from(event < n % events)
}

/// The records of quarter `quarter` with `counts` = [A, B1, C, D] (A is the
/// number of events): per event one demographic and one initial evaluation
/// (dated 01012026, the same in every quarter as in `cad83_records::rows`),
/// the remaining B1 as reevaluations dated in the quarter, C accesses and
/// D provisions spread over the events, each provision on an access of its
/// event. Progressives are unique per event across both quarters.
fn submission(quarter: u8, counts: [usize; 4]) -> BTreeMap<&'static str, Vec<Vec<u8>>> {
    let d = cad83::declaration();
    let [events, evaluations, accesses, provisions] = counts;
    assert!(evaluations >= events && evaluations - events <= events);
    let q = usize::from(quarter);
    let (a_event, b_event, b_seq, b_kind, b_date) = (
        span(&d, "A", "1.23"),
        span(&d, "B1", "2.1"),
        span(&d, "B1", "2.36"),
        span(&d, "B1", "2.8"),
        span(&d, "B1", "2.9"),
    );
    let (c_event, c_date, c_seq) = (
        span(&d, "C", "4.1"),
        span(&d, "C", "4.2"),
        span(&d, "C", "4.11"),
    );
    let (d_event, d_date, d_seq) = (
        span(&d, "D", "5.1"),
        span(&d, "D", "5.2"),
        span(&d, "D", "5.7"),
    );
    let a_template = cad83::demographic(UNIT);
    let b_template = cad83::evaluation("1", "01012026", 1);
    let c_template = cad83::access("01012026");
    let d_template = cad83::provision("01012026");
    let mut out: BTreeMap<&str, Vec<Vec<u8>>> = TRACES.iter().map(|t| (*t, Vec::new())).collect();
    let (mut c_index, mut d_index) = (0, 0);
    for event in 0..events {
        let id = format!("{:012}", event + 1);
        let mut a = a_template.clone();
        put(&mut a, a_event, &id);
        out.get_mut("A").unwrap().push(a);
        let mut b = b_template.clone();
        put(&mut b, b_event, &id);
        put(&mut b, b_seq, &format!("{:012}", event + 1));
        out.get_mut("B1").unwrap().push(b);
        if event < evaluations - events {
            let mut b = b_template.clone();
            put(&mut b, b_event, &id);
            put(&mut b, b_kind, "2");
            put(&mut b, b_date, &date(quarter, 26));
            put(&mut b, b_seq, &format!("{:012}", q * 100_000 + event));
            out.get_mut("B1").unwrap().push(b);
        }
        let own = share(accesses, events, event);
        let mut dates = Vec::with_capacity(own);
        for _ in 0..own {
            let day = date(quarter, c_index % 81);
            let mut c = c_template.clone();
            put(&mut c, c_event, &id);
            put(&mut c, c_date, &day);
            put(&mut c, c_seq, &format!("{:012}", q * 1_000_000 + c_index));
            out.get_mut("C").unwrap().push(c);
            dates.push(day);
            c_index += 1;
        }
        for i in 0..share(provisions, events, event) {
            let mut r = d_template.clone();
            put(&mut r, d_event, &id);
            put(&mut r, d_date, &dates[i % own]);
            put(
                &mut r,
                d_seq,
                &format!("{:012}", (q + 2) * 1_000_000 + d_index),
            );
            out.get_mut("D").unwrap().push(r);
            d_index += 1;
        }
    }
    out
}

/// Writes `t<q>/<trace>.dat` (LF) under `root` for quarters 1 and 2, and
/// `counts.json`, the oracle the measurement checks the run against.
fn write_inputs(root: &Path, counts: [usize; 4]) {
    fs::create_dir_all(root).unwrap();
    fs::write(
        root.join("counts.json"),
        serde_json::to_vec(&counts).unwrap(),
    )
    .unwrap();
    for quarter in [1, 2] {
        let dir = root.join(format!("t{quarter}"));
        fs::create_dir_all(&dir).unwrap();
        for (trace, records) in submission(quarter, counts) {
            let mut file =
                BufWriter::new(fs::File::create(dir.join(format!("{trace}.dat"))).unwrap());
            for record in records {
                file.write_all(&record).unwrap();
                file.write_all(b"\n").unwrap();
            }
            file.flush().unwrap();
        }
    }
}

/// Records each trace must have processed: `None` is an absent trace (the
/// canonical B2), `Some(0)` the present-empty B2 of the approvable variant.
type Expected = Vec<(&'static str, Option<u64>)>;

fn expected(counts: [usize; 4], canonical: bool) -> Expected {
    let [a, b1, c, d] = counts.map(|n| Some(n as u64));
    let b2 = if canonical { None } else { Some(0) };
    TRACES.into_iter().zip([a, b1, b2, c, d]).collect()
}

/// The files of the traces `expected` has present, in `TRACES` order.
fn inputs(root: &Path, quarter: u8, expected: &Expected) -> Vec<(&'static str, PathBuf)> {
    expected
        .iter()
        .filter(|(_, records)| records.is_some())
        .map(|(t, _)| (*t, root.join(format!("t{quarter}/{t}.dat"))))
        .collect()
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

/// The direct call on one archive: the services the worker builds
/// (`history/run.rs`), over the operator's bundle.
struct Direct {
    service: ValidationService,
    repository: SQLitePersistenceAdapter,
}
impl Direct {
    fn new(files: &Files) -> Self {
        let root = files.private_dir("bundle");
        bundle(&root);
        let registry = Arc::new(SchemaRegistry::new(
            Arc::new(FileSystemSchemaRepository::new(root.join("schemas")).unwrap()),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        ));
        let service = ValidationService::new(registry).with_reference_data(
            Arc::new(FileSystemReferenceDataPreparer::new(root.join("reference-data")).unwrap()),
            DatasetPreparationPolicy::Strict,
        );
        let provider = FilePersistenceKeyProvider::load(KEY_ID, &files.key).unwrap();
        let repository =
            SQLitePersistenceAdapter::open(&files.archive, Some(KEY_ID), &provider).unwrap();
        Self {
            service,
            repository,
        }
    }
    /// Validates quarter `quarter` and, unless canonical, approves it;
    /// returns the phase samples (name, ms from the start, memory), the
    /// validation and the approval times (`None`: canonical, not
    /// approvable). Panics if the oracle fails, before any time is kept.
    fn run(
        &self,
        root: &Path,
        quarter: u8,
        id: &str,
        expected: &Expected,
    ) -> (Vec<(String, f64, Value)>, f64, Option<f64>) {
        let absent: Vec<TraceId> = expected
            .iter()
            .filter(|(_, records)| records.is_none())
            .map(|(t, _)| TraceId((*t).into()))
            .collect();
        let request = HistoricalSnapshotValidationRequest {
            validation: HistoricalValidationRequest {
                validation: ValidationRequest {
                    schema_key: SchemaKey {
                        flow_id: FlowId("CAD".into()),
                        version: SchemaVersion(VERSION.into()),
                    },
                    scope: ValidationScope::Flow(FlowValidationInput {
                        traces: inputs(root, quarter, expected)
                            .into_iter()
                            .map(|(t, path)| TraceValidationInput {
                                trace_id: TraceId(t.into()),
                                source: InputSource::Path(path),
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
                    ("sending_ulss".into(), NamespaceValue::String(UNIT.into())),
                    ("year".into(), NamespaceValue::Integer(2026)),
                    (
                        "quarter".into(),
                        NamespaceValue::Integer(i64::from(quarter)),
                    ),
                ]),
                submission_id: id.into(),
            },
            // The operator's PROCEED for exactly the absent traces.
            proceed_consent: (!absent.is_empty()).then(|| {
                MissingTraceProceedConsent::new(absent, std::time::SystemTime::now().into())
                    .unwrap()
            }),
            origins: Vec::new(),
        };
        let started = Instant::now();
        let mut phases: Vec<(String, f64, Value)> = Vec::new();
        let mut progress = |event| {
            if let ProgressEvent::PhaseStarted(phase) = event {
                let name = match phase {
                    ValidationPhase::Preflight => "preflight",
                    ValidationPhase::LocalValidation => "local_validation",
                    ValidationPhase::CrossRecordValidation => "cross_record_validation",
                    ValidationPhase::FinalizingReport => "finalizing_report",
                };
                phases.push((name.to_owned(), ms(started), memory()));
            }
        };
        let mut sink = VecSink::default();
        let outcome = HistoricalValidationService::new(
            &self.service,
            &self.repository,
            self.repository.protector(),
        )
        .validate_snapshot(
            request,
            &mut sink,
            &mut Audit,
            &mut progress,
            &CancellationToken::default(),
        )
        .unwrap();
        let validated = ms(started);
        phases.push(("preview".to_owned(), validated, memory()));
        if let Err(failure) = check_direct(&outcome, expected) {
            panic!("{id}: {failure}");
        }
        let HistoricalValidationOutcome::Preview(mut preview) = outcome else {
            return (phases, validated, None);
        };
        let approving = Instant::now();
        let review = preview.review();
        preview
            .approve_reviewed(&review, &CancellationToken::default(), |_, _, _| Ok(()))
            .unwrap();
        (phases, validated, Some(ms(approving)))
    }
}

/// The oracle of the direct call: valid, no diagnostic, not truncated, each
/// trace with exactly its expected records; complete and approvable, or,
/// with an absent trace, partial and a validation only.
fn check_direct(
    outcome: &HistoricalValidationOutcome<'_>,
    expected: &Expected,
) -> Result<(), String> {
    let canonical = expected.iter().any(|(_, records)| records.is_none());
    let (run, approvable) = match outcome {
        HistoricalValidationOutcome::Preview(preview) => (preview.outcome(), true),
        HistoricalValidationOutcome::ValidationOnly(run) => (&**run, false),
    };
    let summary = &run.summary;
    let completeness = if canonical {
        ValidationCompleteness::Partial
    } else {
        ValidationCompleteness::Complete
    };
    let full = summary.full_validation.as_ref().ok_or("no Full summary")?;
    // Present means read as an input; Full lists every trace, an absent one
    // with no records.
    let mut traces: Expected = TRACES
        .iter()
        .map(|id| {
            let present = summary.inputs.iter().any(|i| i.trace_id.0 == *id);
            let records = full
                .traces
                .iter()
                .find(|t| t.trace_id.0 == *id)
                .map(|t| t.records_processed);
            (*id, if present { records } else { None })
        })
        .collect();
    traces.sort();
    let mut want = expected.clone();
    want.sort();
    let total: u64 = expected.iter().filter_map(|(_, n)| *n).sum();
    let seen = (
        summary.run_status,
        summary.total_errors,
        summary.truncated,
        summary.completeness(),
        approvable,
        summary.records_processed,
        &traces,
    );
    let wanted = (
        RunStatus::CompletedValid,
        0,
        false,
        completeness,
        !canonical,
        total,
        &want,
    );
    (seen == wanted)
        .then_some(())
        .ok_or_else(|| format!("oracle failed: got {seen:?}, expected {wanted:?}"))
}

/// The oracle of the bridge, on the run state the renderer reads: the same
/// facts as `check_direct`, per trace from `outcome.traces`.
fn check_bridge(state: &Value, expected: &Expected) -> Result<(), String> {
    let canonical = expected.iter().any(|(_, records)| records.is_none());
    let outcome = &state["outcome"];
    let traces: Vec<Value> = expected
        .iter()
        .map(|(id, records)| {
            json!({"schemaVersion":1,"trace_id":id,
                "presence":if records.is_some() {"present"} else {"absent"},
                "records":records.map(|n| n.to_string())})
        })
        .collect();
    let mut traces_seen = outcome["traces"].as_array().cloned().unwrap_or_default();
    traces_seen.sort_by_key(|t| t["trace_id"].as_str().map(str::to_owned));
    let mut traces_want = traces;
    traces_want.sort_by_key(|t| t["trace_id"].as_str().map(str::to_owned));
    let seen = json!({"phase":state["phase"],"status":outcome["status"],
        "truncated":outcome["truncated"],"completeness":outcome["completeness"],
        "approvable":outcome["approvable"],"traces":traces_seen});
    let wanted = json!({"phase":if canonical {"finished"} else {"awaiting_decision"},
        "status":"completed_valid","truncated":false,
        "completeness":if canonical {"partial"} else {"complete"},
        "approvable":!canonical,"traces":traces_want});
    (seen == wanted)
        .then_some(())
        .ok_or_else(|| format!("oracle failed: got {seen}, expected {wanted}"))
}

impl App<'_> {
    /// `submit` with files already on disk, polling every 2 ms and sampling
    /// the job's phase and this process's memory; returns the state that
    /// awaits the decision and the phase samples (the last is `preview`).
    fn submit_measured(
        &mut self,
        submission: &str,
        quarter: u8,
        paths: &[(&str, PathBuf)],
        started: Instant,
    ) -> (Value, Vec<(String, f64, Value)>) {
        for (trace, path) in paths {
            self.operator.expect([Dialog::Input(path.clone())]);
            let chosen = self.ok(
                "history_input_choose",
                json!({"schemaVersion":1,"schema_ref":self.schema_ref,"trace_id":trace}),
            );
            assert_eq!(chosen["rejection"], Value::Null, "{chosen}");
        }
        let values = self.values(UNIT, quarter);
        let check = self.ok(
            "history_namespace_check",
            json!({"schemaVersion":1,"schema_ref":self.schema_ref,"archive_ref":self.archive_ref,
                "submission_id":submission,"values":values}),
        );
        assert_eq!(check["rejection"], Value::Null, "{check}");
        let start = json!({"schemaVersion":1,"schema_ref":self.schema_ref,
            "archive_ref":self.archive_ref,"submission_id":submission,"values":values,
            "reference_policy":"strict"});
        let begun = ms(started);
        let mut reply = self.ok("history_run_start", start.clone());
        if reply["rejection"] == "consent_required" {
            // An absent trace: the operator types PROCEED and starts again.
            let archive = json!({"schemaVersion":1,"archive_ref":self.archive_ref});
            let omission = self.ok("history_omissions_state", archive)["omission"].clone();
            let given = self.ok(
                "history_omissions_consent",
                json!({"schemaVersion":1,"archive_ref":self.archive_ref,
                    "omission_ref":omission["omission_ref"],"confirmation":"PROCEED"}),
            );
            assert_eq!(given["omission"]["consent"], true, "{given}");
            reply = self.ok("history_run_start", start);
        }
        assert_eq!(reply["rejection"], Value::Null, "{reply}");
        let mut seen = vec![("start".to_owned(), begun, memory())];
        let deadline = Instant::now() + Duration::from_secs(1800);
        loop {
            let mark = self.transcript.borrow().len();
            let job = self.ok("validation_state", json!({"schemaVersion":1,"run":null}));
            if !job["run"].is_null() {
                let progress = self.frame(
                    "validation_progress",
                    json!({"schemaVersion":1,"run":job["run"]}),
                );
                if let Some(phase) = progress["payload"]["phase"].as_str()
                    && seen.last().map(|(last, _, _)| last.as_str()) != Some(phase)
                {
                    seen.push((phase.to_owned(), ms(started), memory()));
                }
            }
            let state = self.ok("history_run_state", json!({"schemaVersion":1}));
            self.transcript.borrow_mut().truncate(mark);
            if state["phase"] == "awaiting_decision" || state["phase"] == "finished" {
                seen.push(("preview".to_owned(), ms(started), memory()));
                return (state, seen);
            }
            assert!(Instant::now() < deadline, "run did not finish");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

/// Phase durations of one run: each phase until the next sample.
fn durations(samples: &[(String, f64, Value)]) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    for pair in samples.windows(2) {
        *out.entry(pair[0].0.clone()).or_default() += pair[1].1 - pair[0].1;
    }
    out
}

impl App<'_> {
    /// Submits quarter `quarter`, checks the oracle and approves (unless
    /// canonical: acknowledged, nothing to approve); as `Direct::run`.
    fn run(
        &mut self,
        root: &Path,
        quarter: u8,
        expected: &Expected,
        report: &Path,
    ) -> (Vec<(String, f64, Value)>, f64, Option<f64>) {
        let started = Instant::now();
        let submission = format!("t{quarter}");
        let (state, samples) = self.submit_measured(
            &submission,
            quarter,
            &inputs(root, quarter, expected),
            started,
        );
        let validated = ms(started);
        if let Err(failure) = check_bridge(&state, expected) {
            panic!("{submission}: {failure}");
        }
        if state["outcome"]["approvable"] != true {
            self.not_approvable(&state);
            return (samples, validated, None);
        }
        let approving = Instant::now();
        self.approve(&state, report);
        (samples, validated, Some(ms(approving)))
    }
}

/// Scenario `cad83-[canonical-]t<q>-<direct|bridge>`: quarter, canonical, bridge.
fn scenario(name: &str) -> (u8, bool, bool) {
    let rest = name.strip_prefix("cad83-").expect("cad83-…");
    let (canonical, rest) = match rest.strip_prefix("canonical-") {
        Some(rest) => (true, rest),
        None => (false, rest),
    };
    let (quarter, bridge) = match rest {
        "t1-direct" => (1, false),
        "t2-direct" => (2, false),
        "t1-bridge" => (1, true),
        "t2-bridge" => (2, true),
        other => panic!("unknown scenario {other}"),
    };
    (quarter, canonical, bridge)
}

fn measure(name: &str, min: u64, root: &Path, repeats: usize) -> Result<Value, Value> {
    let (quarter, canonical, bridge) = scenario(name);
    let counts: [usize; 4] =
        serde_json::from_slice(&fs::read(root.join("counts.json")).unwrap()).unwrap();
    let expected = expected(counts, canonical);
    // T2 runs on the approved T1 of the variant, in both shapes.
    let baseline = self::expected(counts, false);
    let records: u64 = expected.iter().filter_map(|(_, n)| *n).sum();
    let paths = inputs(root, quarter, &expected);
    let input_bytes: u64 = paths
        .iter()
        .map(|(_, p)| fs::metadata(p).unwrap().len())
        .sum();
    let before = memory();
    let (mut validation, mut approval) = (Vec::new(), Vec::new());
    let mut per_phase: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut sequences = Vec::new();
    for repeat in 0..repeats {
        if let Some(free) = available_mib().filter(|free| *free < min) {
            return Err(json!({"scenario":name,"status":"SKIPPED_LOW_MEMORY",
                "at":format!("run {repeat}"),"available_mib":free,"min_available_mib":min}));
        }
        let files = files();
        let (samples, validated, approved) = if bridge {
            let transcript = RefCell::new(Vec::new());
            let mut app = App::start(&files, &transcript);
            let report = |name: &str| files.dir.path().join(format!("{name}-report.jsonl"));
            if quarter == 2 {
                app.run(root, 1, &baseline, &report("t1"));
            }
            let measured = app.run(root, quarter, &expected, &report(&format!("t{quarter}")));
            app.close();
            measured
        } else {
            let direct = Direct::new(&files);
            if quarter == 2 {
                direct.run(root, 1, "t1", &baseline);
            }
            direct.run(root, quarter, &format!("t{quarter}"), &expected)
        };
        for (phase, duration) in durations(&samples) {
            per_phase.entry(phase).or_default().push(duration);
        }
        sequences.push(json!(samples));
        validation.push(validated);
        approval.extend(approved);
    }
    let phases: serde_json::Map<String, Value> = per_phase
        .iter()
        .map(|(phase, samples)| (phase.clone(), stats(samples)))
        .collect();
    let approval = if approval.is_empty() {
        Value::Null
    } else {
        stats(&approval)
    };
    Ok(
        json!({"scenario":name,"status":"MEASURED","path":if bridge {"bridge"} else {"direct"},
        "quarter":quarter,"shape":if canonical {"canonical_b2_absent"} else {"variant_b2_empty"},
        "input_bytes":input_bytes,"records":records,"counts":counts,
        "oracle":"per-trace records, completed_valid, no diagnostic, not truncated",
        "validation":stats(&validation),"approval":approval,"phases":phases,
        "phase_sequences":sequences,"memory":{"before":before,"after":memory()}}),
    )
}

#[test]
#[ignore = "explicit U-PERF-02 measurement: LINTRA_PERF_SCENARIO=cad83-[canonical-]<t1|t2>-<direct|bridge>"]
fn perf_cad83() {
    let scenario = std::env::var("LINTRA_PERF_SCENARIO").expect("LINTRA_PERF_SCENARIO");
    let min = std::env::var("LINTRA_PERF_MIN_AVAILABLE_MIB")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1536);
    let root =
        PathBuf::from(std::env::var("LINTRA_PERF_INPUTS_DIR").expect("LINTRA_PERF_INPUTS_DIR"));
    let repeats = std::env::var("LINTRA_PERF_REPEATS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(REPEATS);
    let started = Instant::now();
    let result = measure(&scenario, min, &root, repeats).unwrap_or_else(|skipped| skipped);
    let line = json!({"result":result,"seconds":started.elapsed().as_secs_f64(),
        "inputs_dir":root,"available_mib_at_end":available_mib()});
    println!("LINTRA_PERF {line}");
    if let Ok(out) = std::env::var("LINTRA_PERF_OUT") {
        fs::write(out, serde_json::to_vec_pretty(&line).unwrap()).unwrap();
    }
}

/// Writes the observed-shape T1 and T2 files once, for the direct and the
/// bridge scenarios and the manifest. `LINTRA_PERF_CAD83_DIVISOR=<n>` writes
/// every count divided by n instead, to see how the cost grows with N.
#[test]
#[ignore = "explicit U-PERF-02 input writer: LINTRA_PERF_INPUTS_DIR=<dir>"]
fn perf_write_cad83_inputs() {
    let root =
        PathBuf::from(std::env::var("LINTRA_PERF_INPUTS_DIR").expect("LINTRA_PERF_INPUTS_DIR"));
    let divisor: usize = std::env::var("LINTRA_PERF_CAD83_DIVISOR")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    write_inputs(&root, OBSERVED.map(|n| n / divisor));
}

/// The generator at the observed counts and widths, and at a small scale
/// through both paths: the real CAD83 rules accept T1 on an empty archive
/// and T2 on the approved T1, and the canonical T1 without B2 ends valid,
/// partial and not approvable, so the measurement's oracle holds for what
/// the generator writes. A count that differs from the files fails the
/// oracle of both paths (Codex U-PERF-02 R3: the bridge measured 938
/// records as 1,876).
#[test]
fn cad83_shape_generator_matches_the_counts_and_the_profile_accepts_it() {
    let d = cad83::declaration();
    for quarter in [1, 2] {
        let records = submission(quarter, OBSERVED);
        for (trace, count) in ["A", "B1", "C", "D"].iter().zip(OBSERVED) {
            assert_eq!(records[trace].len(), count, "{trace}");
            let width = d["traces"]
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["id"] == *trace)
                .unwrap()["record_length"]
                .as_u64()
                .unwrap() as usize;
            assert!(records[trace].iter().all(|r| r.len() == width), "{trace}");
        }
        assert!(records["B2"].is_empty());
    }
    let small = [12, 15, 40, 130];
    let doubled = small.map(|n| 2 * n);
    let direct_files = files();
    let root = direct_files.dir.path().join("inputs");
    write_inputs(&root, small);
    let direct = Direct::new(&direct_files);
    let (_, _, approved) = direct.run(&root, 1, "canonical", &expected(small, true));
    assert_eq!(approved, None);
    let wrong = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        direct.run(&root, 1, "t1", &expected(doubled, false))
    }));
    assert!(
        wrong.is_err(),
        "the direct oracle must refuse a count the files do not have"
    );
    for quarter in [1, 2] {
        let id = format!("t{quarter}");
        let (_, _, approved) = direct.run(&root, quarter, &id, &expected(small, false));
        assert!(approved.is_some());
    }
    // The canonical run on its own archive: its PROCEED for B2 stays bound
    // to the scope, and a later complete run there fails `invalid_binding`
    // (reported to the author, outside U-PERF-02).
    let canonical_files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::start(&canonical_files, &transcript);
    let (state, _) = app.submit_measured(
        "canonical",
        1,
        &inputs(&root, 1, &expected(small, true)),
        Instant::now(),
    );
    assert_eq!(check_bridge(&state, &expected(small, true)), Ok(()));
    assert!(check_bridge(&state, &expected(small, false)).is_err());
    app.not_approvable(&state);
    app.close();
    let bridge_files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::start(&bridge_files, &transcript);
    let report = |name: &str| bridge_files.dir.path().join(format!("{name}-report.jsonl"));
    for quarter in [1u8, 2] {
        let (state, _) = app.submit_measured(
            &format!("t{quarter}"),
            quarter,
            &inputs(&root, quarter, &expected(small, false)),
            Instant::now(),
        );
        assert!(check_bridge(&state, &expected(doubled, false)).is_err());
        assert_eq!(check_bridge(&state, &expected(small, false)), Ok(()));
        app.approve(&state, &report(&format!("t{quarter}")));
    }
    app.close();
}
