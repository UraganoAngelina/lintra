//! T-MIG-P7-04: end-to-end measurements through the real IPC entry point,
//! `AppState::handle`, with the real worker, index and query threads (the path
//! the `lintra_ipc` command takes, without the WebView).
//!
//! Not a gate and not run by default: `#[ignore]`, one scenario per process so
//! the process peak (VmHWM) belongs to that scenario alone:
//!
//! ```text
//! LINTRA_PERF_SCENARIO=stress-300k LINTRA_PERF_INPUTS_DIR=<inputs> TMPDIR=<disk dir> \
//!   cargo test --release … perf -- --ignored --nocapture
//! ```
//!
//! Scenarios (synthetic only, MIGRATION_PERFORMANCE_BUDGET.md classes):
//! - `stress-300k`, `stress-1m`: LocalOnly on the embedded SYNTHETIC schema,
//!   N records of 4 bytes, one E_RECORD_LENGTH each (the P6-01 load): stress
//!   of index, paging and queries, not an operational volume;
//! - `cad-shape-0`, `cad-shape-1`, `cad-shape-100`: Full on a synthetic flow
//!   with the record counts and widths of the observed CAD submission
//!   (REPRESENTATIVE_WORKLOADS.json: A 2748×218, B1 2825×198, C 45104×45,
//!   D 137249×39, B2 not supplied), every B1/C/D record joined to its A
//!   event, and 0%, 1% or 100% of records with one known local defect. It has
//!   the shape of CAD, not its rules: the CAD83 profile runs only through the
//!   historical executor, which the desktop does not call.
//!
//! Every diagnostic count is checked against its oracle before any timing is
//! kept: a fast run that lost records is not a measurement. Before every
//! repetition MemAvailable must exceed `LINTRA_PERF_MIN_AVAILABLE_MIB`
//! (default 1536): otherwise the scenario stops and says so.
use super::*;
use serde_json::Value;
use std::{
    fs,
    io::{BufWriter, Write},
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};

const ORIGIN: &str = "tauri://localhost/";
/// Synthetic CAD-shaped traces: id, records, record bytes.
const CAD_SHAPE: [(&str, usize, usize); 4] = [
    ("A", 2748, 218),
    ("B1", 2825, 198),
    ("C", 45104, 45),
    ("D", 137_249, 39),
];
const REPEATS_RUN: usize = 5;
const PAGE_SAMPLES: usize = 200;
const SELECT_SAMPLES: usize = 50;
const QUERY_REPEATS: usize = 5;
const CANCEL_REPEATS: usize = 5;

/// MemAvailable in MiB (Linux); None where /proc is not available.
pub(super) fn available_mib() -> Option<u64> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    let line = text.lines().find(|l| l.starts_with("MemAvailable:"))?;
    Some(line.split_whitespace().nth(1)?.parse::<u64>().ok()? / 1024)
}

/// VmRSS and VmHWM of this process in KiB (Linux).
pub(super) fn memory() -> Value {
    let text = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        text.lines()
            .find(|l| l.starts_with(name))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
    };
    json!({"rss_kib":field("VmRSS:"),"hwm_kib":field("VmHWM:")})
}

/// Nearest-rank percentiles of a sample, in milliseconds.
pub(super) fn stats(samples: &[f64]) -> Value {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank =
        |p: f64| sorted[((sorted.len() as f64 * p).ceil() as usize).clamp(1, sorted.len()) - 1];
    json!({"n":sorted.len(),"min_ms":sorted[0],"p50_ms":rank(0.5),"p95_ms":rank(0.95),
        "max_ms":sorted[sorted.len()-1],"samples_ms":samples})
}

pub(super) fn ms(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

/// Deterministic xorshift64* for page and row choices.
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) % n
    }
}

pub(super) struct Bench {
    pub(super) state: AppState,
    /// The file the native picker returns on the next choose.
    pick: Mutex<PathBuf>,
    /// Request ids are unique: a start replaying an id is refused by design.
    calls: std::sync::atomic::AtomicU64,
}
impl Bench {
    pub(super) fn new(configuration: Configuration) -> Self {
        let state = AppState::new(false);
        // On Windows the dispatcher refuses every request until the WebView
        // resource guard reports ready; the bench has no WebView, so it sets
        // the flag the way the other dispatcher tests do (state.rs, fuzz.rs).
        #[cfg(target_os = "windows")]
        state
            .guards
            .resource_guard_ready
            .store(true, Ordering::Release);
        *state.gate.lock().unwrap() = Some(configuration);
        Self {
            state,
            pick: Mutex::new(PathBuf::new()),
            calls: std::sync::atomic::AtomicU64::new(0),
        }
    }
    /// One request through the dispatcher; returns the whole reply frame
    /// (result or typed error).
    pub(super) fn call(&self, operation: &str, payload: Value) -> Value {
        let id = format!("perf_{}", self.calls.fetch_add(1, Ordering::Relaxed));
        let raw = serde_json::to_vec(&json!({"schemaVersion":1,"request_id":id,"kind":"request","operation":operation,"payload":payload})).unwrap();
        let path = self.pick.lock().unwrap().clone();
        let picker = move || -> Result<Option<PathBuf>, ErrorCode> { Ok(Some(path.clone())) };
        let reply = self
            .state
            .handle("main", &Url::parse(ORIGIN).unwrap(), Some(&raw), &picker);
        serde_json::from_slice(&reply).unwrap()
    }
    pub(super) fn ok(&self, operation: &str, payload: Value) -> Value {
        let frame = self.call(operation, payload);
        assert_eq!(frame["kind"], "result", "{operation}: {frame}");
        frame["payload"].clone()
    }
    /// Plan for `inputs` (one path per trace, in trace order) in `mode`;
    /// returns the plan and the compiled schema hash Rust selected.
    pub(super) fn plan(&self, mode: &str, inputs: &[PathBuf]) -> (Value, Value) {
        self.ok("app_info", json!({"schemaVersion":1}));
        self.ok("client_ready", json!({"schemaVersion":1}));
        let catalog = self.ok("catalog_page", json!({"schemaVersion":1,"offset":"0"}));
        // The bench's external schema when it has one, else the embedded
        // SYNTHETIC/v1 of the test build (merged catalog, M-FLUSSI-02).
        let entries = catalog["entries"].as_array().unwrap();
        let schema_ref = entries
            .iter()
            .find(|e| e["provenance"]["bundle_source"] == "external")
            .or_else(|| entries.iter().find(|e| e["flow_id"] == "SYNTHETIC"))
            .map_or(Value::Null, |e| e["schema_ref"].clone());
        assert!(!schema_ref.is_null(), "{catalog}");
        let selected = self.ok(
            "configuration_select",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"encoding":"utf8"}),
        );
        let configuration_ref = selected["configuration_ref"].clone();
        let schema_hash = selected["schema_hash"].clone();
        assert!(schema_hash.is_string(), "{selected}");
        let page = self.ok(
            "configuration_page",
            json!({"schemaVersion":1,"configuration_ref":configuration_ref,"offset":"0"}),
        );
        let traces: Vec<Value> = page["descriptors"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["kind"] == "trace")
            .map(|d| d["trace_ref"].clone())
            .collect();
        assert_eq!(traces.len(), inputs.len(), "{page}");
        let local = mode == "local_only";
        let mut plan = self.ok(
            "plan_create",
            json!({"schemaVersion":1,"configuration_ref":configuration_ref,"mode":mode,
            "trace_ref": if local { traces[0].clone() } else { Value::Null }}),
        )["plan_ref"]
            .clone();
        for (trace_ref, input) in traces.iter().zip(inputs) {
            *self.pick.lock().unwrap() = input.clone();
            plan = self.ok(
                "plan_input_choose",
                json!({"schemaVersion":1,"plan_ref":plan,"trace_ref":trace_ref}),
            )["plan_ref"]
                .clone();
        }
        self.ok("plan_prepare", json!({"schemaVersion":1,"plan_ref":plan}));
        (plan, schema_hash)
    }
    pub(super) fn start(&self, plan: &Value, mode: &str) -> Value {
        self.ok(
            "validation_start",
            json!({"schemaVersion":1,"plan_ref":plan,"mode":mode}),
        )
    }
    /// Polls every 2 ms until terminal; returns the terminal snapshot.
    pub(super) fn terminal(&self, run: &Value) -> Value {
        let deadline = Instant::now() + Duration::from_secs(1800);
        loop {
            let state = self.ok("validation_state", json!({"schemaVersion":1,"run":run}));
            if state["state"] == "terminal" {
                return state;
            }
            assert!(Instant::now() < deadline, "run did not finish");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    /// Like `terminal`, also sampling the progress phase on every poll
    /// (T-MIG-P7-08, protocol P0-07 «per fase»): the phases in the order
    /// first seen, each with its ms from `started`, then `terminal`. The
    /// resolution is the 2 ms polling and the throttled progress samples: it
    /// says where the time goes, it is not a profiler. Each sample also holds
    /// this process's VmRSS/VmHWM when the phase was first seen (U-PERF-02:
    /// which phase the memory grows in).
    pub(super) fn terminal_phases(
        &self,
        run: &Value,
        started: Instant,
    ) -> (Value, Vec<(String, f64, Value)>) {
        let deadline = Instant::now() + Duration::from_secs(1800);
        let mut seen: Vec<(String, f64, Value)> = Vec::new();
        loop {
            let progress = self.call("validation_progress", json!({"schemaVersion":1,"run":run}));
            if let Some(phase) = progress["payload"]["phase"].as_str()
                && seen.last().map(|(last, _, _)| last.as_str()) != Some(phase)
            {
                seen.push((phase.to_owned(), ms(started), memory()));
            }
            let state = self.ok("validation_state", json!({"schemaVersion":1,"run":run}));
            if state["state"] == "terminal" {
                seen.push(("terminal".to_owned(), ms(started), memory()));
                return (state, seen);
            }
            assert!(Instant::now() < deadline, "run did not finish");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    /// Opens a query and polls every 1 ms until it settles.
    pub(super) fn query(&self, run: &Value, filters: Value) -> Value {
        let query = self.ok(
            "results_query",
            json!({"schemaVersion":1,"run":run,"filters":filters}),
        );
        loop {
            let state = self.ok(
                "results_query_state",
                json!({"schemaVersion":1,"query_ref":query["query_ref"]}),
            );
            if state["state"] != "building" {
                assert_eq!(state["state"], "ready", "{state}");
                return state;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

pub(super) fn length_stress(dir: &std::path::Path, count: usize) -> PathBuf {
    let path = dir.join("stress.txt");
    let mut file = BufWriter::new(fs::File::create(&path).unwrap());
    for _ in 0..count {
        file.write_all(b"001A\n").unwrap();
    }
    file.flush().unwrap();
    path
}

/// The CAD-shaped synthetic flow: per trace EV (event, 12 bytes), K (record
/// key, 12 bytes), Q (1 byte, allowed "1") and the rest unvalidated; B1, C
/// and D join A on EV. A defect is Q = "2": exactly one E_INVALID_DOMAIN.
fn write_cad_shape_bundle(dir: &std::path::Path) {
    let golden: Value = serde_json::from_str(include_str!(
        "../../../../../tests/golden/synthetic/v1/schema.json"
    ))
    .unwrap();
    let embedded: Value = serde_json::from_str(include_str!(
        "../../../../../bundles/synthetic/schemas/SYNTHETIC/v1/flow.json"
    ))
    .unwrap();
    let exact = golden["traces"][0]["fields"][0].clone();
    let field = |id: &str, start: usize, length: usize| {
        let mut f = exact.clone();
        f["id"] = json!(id);
        f["name"] = json!(format!("Synthetic {id}"));
        f["physical"]["start"] = json!(start);
        f["physical"]["length"] = json!(length);
        f
    };
    let mut quality = embedded["traces"][0]["fields"][1].clone();
    quality["id"] = json!("Q");
    quality["name"] = json!("Synthetic quality flag");
    quality["physical"]["start"] = json!(25);
    quality["physical"]["length"] = json!(1);
    quality["constraints"][0]["values"] = json!(["1"]);
    let policy = json!({"policy":"violation","error_code":"E_RELATED_RECORD_MISSING","diagnostic":{"code":"SYNTHETIC_MISSING","message_template":"Missing related record for {rule_id}"}});
    let mut raw = golden.clone();
    raw["flow_id"] = json!("CADSHAPE");
    raw["schema_version"] = json!("v1");
    raw["required_capabilities"] = json!(["local.v1", "expressions.v1", "joins.v1"]);
    raw["traces"] = json!(CAD_SHAPE
        .iter()
        .map(|(id, _, width)| {
            let mut t = golden["traces"][0].clone();
            t["id"] = json!(id);
            t["name"] = json!(format!("Synthetic CAD-shaped {id}"));
            t["record_length"] = json!(width);
            t["fields"] = json!([field("EV", 1, 12), field("K", 13, 12), quality.clone(), field("R", 26, width - 25)]);
            t["record_key"]["fields"] = json!(["K"]);
            if *id != "A" {
                t["joins"] = json!([{"id":format!("{id}_A"),"target_trace":"A","source_fields":["EV"],"target_fields":["EV"],
                    "cardinality":"zero_or_one","scope":"current_submission","namespace_parameters":[],
                    "on_missing_record":policy,"on_missing_trace":policy}]);
            }
            t
        })
        .collect::<Vec<_>>());
    let schemas = dir.join("schemas");
    let folder = schemas.join("CADSHAPE/v1");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("flow.json"), serde_json::to_vec(&raw).unwrap()).unwrap();
    fs::create_dir_all(dir.join("reference-data")).unwrap();
}

/// The external bundle under `dir` (`schemas/`, `reference-data/`), as the
/// desktop loads LINTRA_SCHEMA_DIR and LINTRA_REFERENCE_DATA_DIR.
fn external_bundle(dir: &std::path::Path) -> Configuration {
    let bundle = lintra::AnalysisBundle::from_selection(lintra::BundleSelection::External {
        schema_root: dir.join("schemas"),
        reference_data_root: dir.join("reference-data"),
    })
    .unwrap();
    Configuration::new(bundle).unwrap()
}

/// Defective records of the CAD-shaped inputs: every `every`-th record of
/// each trace, from index 0 (the oracle, independent of the files).
fn cad_shape_defects(every: Option<usize>) -> u64 {
    every.map_or(0, |n| {
        CAD_SHAPE
            .iter()
            .map(|(_, count, _)| count.div_ceil(n) as u64)
            .sum()
    })
}

/// Inputs of the CAD-shaped flow and the number of defective records: every
/// `every`-th record of each trace (None: no defect).
fn cad_shape_inputs(dir: &std::path::Path, every: Option<usize>) -> (Vec<PathBuf>, u64) {
    let events = CAD_SHAPE[0].1;
    let mut defects = 0;
    let paths = CAD_SHAPE
        .iter()
        .map(|(id, count, width)| {
            let path = dir.join(format!("{id}.txt"));
            let mut file = BufWriter::new(fs::File::create(&path).unwrap());
            for index in 0..*count {
                // A: one record per event; the others round-robin over events.
                let event = if *id == "A" { index } else { index % events };
                let bad = every.is_some_and(|n| index % n == 0);
                defects += u64::from(bad);
                let mut record =
                    format!("EV{event:010}K{index:011}{}", if bad { '2' } else { '1' })
                        .into_bytes();
                record.resize(*width, b'x');
                record.push(b'\n');
                file.write_all(&record).unwrap();
            }
            file.flush().unwrap();
            path
        })
        .collect();
    (paths, defects)
}

fn guard(min: u64, step: &str) -> Result<(), Value> {
    match available_mib() {
        Some(free) if free < min => Err(
            json!({"status":"SKIPPED_LOW_MEMORY","at":step,"available_mib":free,"min_available_mib":min}),
        ),
        _ => Ok(()),
    }
}

/// Reads the inputs written once by `perf_write_inputs_for_the_direct_call`
/// (`LINTRA_PERF_INPUTS_DIR`): the CLI and the native campaign read the same
/// files, whose SHA-256 manifest is checked outside this process before and
/// after the measurement (tests/perf_manifest.py).
fn measure(scenario: &str, min: u64, root: &std::path::Path) -> Result<Value, Value> {
    guard(min, "setup")?;
    let (bench, mode, paths, expected) = match scenario {
        "stress-300k" | "stress-1m" => {
            let count: u64 = if scenario == "stress-1m" {
                1_000_000
            } else {
                300_000
            };
            let path = root.join(format!("{scenario}.txt"));
            // One 4-byte record and its LF per expected diagnostic.
            assert_eq!(fs::metadata(&path).unwrap().len(), count * 5);
            let bench =
                Bench::new(Configuration::new(lintra::AnalysisBundle::builtin().unwrap()).unwrap());
            (bench, "local_only", vec![path], count)
        }
        _ => {
            let (name, every) = match scenario {
                "cad-shape-0" => ("cad-0", None),
                "cad-shape-1" => ("cad-1", Some(100)),
                "cad-shape-100" => ("cad-100", Some(1)),
                other => panic!("unknown scenario {other}"),
            };
            let paths = CAD_SHAPE
                .iter()
                .map(|(id, _, _)| root.join(name).join(format!("{id}.txt")))
                .collect();
            (
                Bench::new(external_bundle(root)),
                "full",
                paths,
                cad_shape_defects(every),
            )
        }
    };
    let input_bytes: u64 = paths.iter().map(|p| fs::metadata(p).unwrap().len()).sum();
    let before = memory();
    // Catalog, configuration, input choice and plan_prepare (preflight and
    // hashes of the inputs): once per scenario, n = 1.
    let planned = Instant::now();
    let (plan, schema_hash) = bench.plan(mode, &paths);
    let plan_ms = ms(planned);
    let files: Vec<String> = paths
        .iter()
        .map(|p| p.strip_prefix(root).unwrap().display().to_string())
        .collect();

    // Run: start → terminal, repeated; every terminal checked against the oracle.
    let mut runs = Vec::new();
    let mut publication = Vec::new();
    let mut run = Value::Null;
    let mut outcome = Value::Null;
    // Per phase: its duration in each run (from its first sample to the next
    // phase's, or to the terminal state); a phase seen twice is summed.
    let mut phase_ms: std::collections::BTreeMap<String, Vec<f64>> = Default::default();
    let mut phase_sequences = Vec::new();
    for repeat in 0..REPEATS_RUN {
        guard(min, &format!("run {repeat}"))?;
        let started = Instant::now();
        run = bench.start(&plan, mode);
        let (terminal, phases) = bench.terminal_phases(&run, started);
        runs.push(ms(started));
        let mut durations: std::collections::BTreeMap<String, f64> = Default::default();
        durations.insert("start_to_first_sample".to_owned(), phases[0].1);
        for pair in phases.windows(2) {
            *durations.entry(pair[0].0.clone()).or_default() += pair[1].1 - pair[0].1;
        }
        for (phase, duration) in durations {
            phase_ms.entry(phase).or_default().push(duration);
        }
        phase_sequences.push(json!(phases));
        let expected_status = if expected == 0 {
            "completed_valid"
        } else {
            "completed_invalid"
        };
        assert_eq!(terminal["outcome"]["status"], expected_status, "{terminal}");
        assert_eq!(terminal["outcome"]["report_available"], true, "{terminal}");
        assert_eq!(terminal["outcome"]["truncated"], false, "{terminal}");
        // The published index answers at once: the first unfiltered query.
        let opened = Instant::now();
        let query = bench.query(&run, json!({"schemaVersion":1}));
        publication.push(ms(opened));
        assert_eq!(query["total_matches"], expected.to_string(), "{query}");
        bench.ok(
            "validation_acknowledge",
            json!({"schemaVersion":1,"run":run}),
        );
        outcome = terminal["outcome"].clone();
    }
    let after_runs = memory();
    let phases: serde_json::Map<String, Value> = phase_ms
        .iter()
        .map(|(phase, samples)| (phase.clone(), stats(samples)))
        .collect();
    if expected == 0 {
        return Ok(
            json!({"scenario":scenario,"status":"MEASURED","mode":mode,"input_bytes":input_bytes,"input_files":files,"schema_hash":schema_hash,
            "expected_diagnostics":0,"outcome":outcome,"run":stats(&runs),"plan_ms":plan_ms,"phases":phases,"phase_sequences":phase_sequences,
            "first_query":stats(&publication),"memory":{"before":before,"after_runs":after_runs}}),
        );
    }

    // Browsing the last published report.
    guard(min, "browse")?;
    let overview = Instant::now();
    bench.ok("results_overview", json!({"schemaVersion":1,"run":run}));
    let overview_ms = ms(overview);
    let all = bench.query(&run, json!({"schemaVersion":1}));
    let query_ref = all["query_ref"].clone();
    let total: u64 = all["total_matches"].as_str().unwrap().parse().unwrap();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut pages = Vec::new();
    for _ in 0..PAGE_SAMPLES {
        let offset = rng.below(total.div_ceil(128)) * 128;
        let t = Instant::now();
        bench.ok("results_page", json!({"schemaVersion":1,"query_ref":query_ref,"offset":offset.to_string(),"limit":128}));
        pages.push(ms(t));
    }
    // Detail: a row of the page just read (a page the registry still holds).
    let mut selects = Vec::new();
    for _ in 0..SELECT_SAMPLES {
        let offset = rng.below(total.div_ceil(128)) * 128;
        let page = bench.ok("results_page", json!({"schemaVersion":1,"query_ref":query_ref,"offset":offset.to_string(),"limit":128}));
        let rows = page["rows"].as_array().unwrap();
        let row = &rows[rng.below(rows.len() as u64) as usize];
        let t = Instant::now();
        bench.ok(
            "results_select",
            json!({"schemaVersion":1,"query_ref":query_ref,"diagnostic_ref":row["diagnostic_ref"]}),
        );
        selects.push(ms(t));
    }
    let mut filtered = Vec::new();
    let mut single = Vec::new();
    let code = if mode == "full" {
        "E_INVALID_DOMAIN"
    } else {
        "E_RECORD_LENGTH"
    };
    for _ in 0..QUERY_REPEATS {
        let t = Instant::now();
        let q = bench.query(&run, json!({"schemaVersion":1,"code":code}));
        filtered.push(ms(t));
        assert_eq!(q["total_matches"], expected.to_string());
        let t = Instant::now();
        let q = bench.query(&run, json!({"schemaVersion":1,"line":"1"}));
        single.push(ms(t));
        assert_ne!(q["total_matches"], "0");
    }
    let after_browse = memory();

    // Cancel: from a running run to its terminal.
    let mut cancels = Vec::new();
    let mut cancel_outcomes = Vec::new();
    for repeat in 0..CANCEL_REPEATS {
        guard(min, &format!("cancel {repeat}"))?;
        let run = bench.start(&plan, mode);
        // Cancel once the worker is past preparation, or at most after 50 ms.
        let deadline = Instant::now() + Duration::from_millis(50);
        while bench.ok("validation_state", json!({"schemaVersion":1,"run":run}))["state"]
            != "running"
            && Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(1));
        }
        let t = Instant::now();
        bench.ok("validation_cancel", json!({"schemaVersion":1,"run":run}));
        let terminal = bench.terminal(&run);
        cancels.push(ms(t));
        cancel_outcomes.push(terminal["outcome"].clone());
        bench.ok(
            "validation_acknowledge",
            json!({"schemaVersion":1,"run":run}),
        );
    }
    let after_cancel = memory();
    let spools_before_drop = run_spools();
    drop(bench);
    let after_drop = memory();
    Ok(
        json!({"scenario":scenario,"status":"MEASURED","mode":mode,"input_bytes":input_bytes,"input_files":files,"schema_hash":schema_hash,
        "expected_diagnostics":expected,"outcome":outcome,"run":stats(&runs),"first_query":stats(&publication),
        "plan_ms":plan_ms,"phases":phases,"phase_sequences":phase_sequences,
        "overview_ms":overview_ms,"page_128":stats(&pages),"select":stats(&selects),
        "filtered_code_query":stats(&filtered),"filtered_line_query":stats(&single),
        "cancel_to_terminal":stats(&cancels),"cancel_outcomes":cancel_outcomes,
        "spools_before_drop":spools_before_drop,"spools_after_drop":run_spools(),
        "memory":{"before":before,"after_runs":after_runs,"after_browse":after_browse,
            "after_cancel":after_cancel,"after_drop":after_drop}}),
    )
}

/// Run spools in the temporary directory (count, total bytes).
fn run_spools() -> Value {
    let mut count = 0;
    let mut bytes = 0;
    for entry in fs::read_dir(std::env::temp_dir()).unwrap().flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with("lintra-desktop-run-")
        {
            count += 1;
            for file in fs::read_dir(entry.path()).into_iter().flatten().flatten() {
                bytes += file.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    json!({"count":count,"bytes":bytes})
}

#[test]
#[ignore = "explicit T-MIG-P7-04 measurement: LINTRA_PERF_SCENARIO=<scenario>"]
fn perf_end_to_end_through_the_dispatcher() {
    let scenario = std::env::var("LINTRA_PERF_SCENARIO").expect("LINTRA_PERF_SCENARIO");
    let min = std::env::var("LINTRA_PERF_MIN_AVAILABLE_MIB")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1536);
    let started = Instant::now();
    let root =
        PathBuf::from(std::env::var("LINTRA_PERF_INPUTS_DIR").expect("LINTRA_PERF_INPUTS_DIR"));
    let result = measure(&scenario, min, &root).unwrap_or_else(|skipped| skipped);
    let line = json!({"result":result,"seconds":started.elapsed().as_secs_f64(),"inputs_dir":root,
        "temp_dir":std::env::temp_dir(),"available_mib_at_end":available_mib()});
    println!("LINTRA_PERF {line}");
    if let Ok(out) = std::env::var("LINTRA_PERF_OUT") {
        fs::write(out, serde_json::to_vec_pretty(&line).unwrap()).unwrap();
    }
}

/// Writes the same bundle and inputs to `LINTRA_PERF_INPUTS_DIR` so the CLI
/// (direct call, `tests/perf_direct.py`) reads the very bytes the bridge
/// read: `schemas/`, `reference-data/`, `cad-<pct>/{A,B1,C,D}.txt` and
/// `stress-{300k,1m}.txt`.
#[test]
#[ignore = "explicit T-MIG-P7-04 input writer: LINTRA_PERF_INPUTS_DIR=<dir>"]
fn perf_write_inputs_for_the_direct_call() {
    let root =
        PathBuf::from(std::env::var("LINTRA_PERF_INPUTS_DIR").expect("LINTRA_PERF_INPUTS_DIR"));
    fs::create_dir_all(&root).unwrap();
    write_cad_shape_bundle(&root);
    for (name, every) in [("cad-0", None), ("cad-1", Some(100)), ("cad-100", Some(1))] {
        let dir = root.join(name);
        fs::create_dir_all(&dir).unwrap();
        cad_shape_inputs(&dir, every);
    }
    for (name, count) in [("stress-300k", 300_000), ("stress-1m", 1_000_000)] {
        fs::rename(
            length_stress(&root, count),
            root.join(format!("{name}.txt")),
        )
        .unwrap();
    }
}

/// The CAD-shaped generator itself: exact counts, widths, defect oracle and
/// every non-A record pointing at an existing A event.
#[test]
fn cad_shape_inputs_have_the_observed_counts_widths_and_defect_oracle() {
    let dir = tempfile::tempdir().unwrap();
    for (every, expected) in [(None, 0u64), (Some(100), 1882), (Some(1), 187_926)] {
        let (paths, defects) = cad_shape_inputs(dir.path(), every);
        assert_eq!(defects, expected);
        assert_eq!(cad_shape_defects(every), expected);
        for (path, (_, count, width)) in paths.iter().zip(CAD_SHAPE) {
            let data = fs::read(path).unwrap();
            assert_eq!(data.len(), count * (width + 1));
            let events = data
                .chunks(width + 1)
                .map(|r| {
                    std::str::from_utf8(&r[2..12])
                        .unwrap()
                        .parse::<usize>()
                        .unwrap()
                })
                .max()
                .unwrap();
            assert!(events < CAD_SHAPE[0].1);
        }
    }
    // The flow compiles and exposes the four traces in order.
    write_cad_shape_bundle(dir.path());
    let bench = Bench::new(external_bundle(dir.path()));
    let (paths, _) = cad_shape_inputs(dir.path(), None);
    bench.plan("full", &paths);
}
