//! T-MIG-P7-05: races of the run lifecycle, cleanup and shutdown through the
//! real IPC entry point, `AppState::handle`, with real threads.
//!
//! The Python reference of LIFECYCLE.md checks the expected outcome of every
//! interleaving but "does not prove thread scheduling or the Tauri transport":
//! these tests run the rows of its «Race e conservazione» table against the
//! production dispatcher, worker, index and query threads:
//! - concurrent starts: one reservation, every other start refused;
//! - requests of a previous run against the current one: stale, no mutation,
//!   and no page of the old report once the new one is published;
//! - cancel against completion: one real terminal, never an invented cancel;
//! - close against a running job or a building query: new work refused,
//!   shutdown joins and removes every spool of the instance.
//!
//! Spools live under a private root (`Configuration::with_spool_root`), so
//! the counts belong to this instance alone. Schedules come from a fixed
//! xorshift seed; the oracles hold for every interleaving, so they do not
//! depend on which one the machine produced.
//!
//! `lifecycle_measurement_through_the_dispatcher` (`#[ignore]`) measures
//! resources over many cycles and the shutdown duration: see its comment.
use super::perf::{Bench, available_mib, length_stress, memory, ms, stats};
use super::*;
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::{
        Barrier,
        atomic::{AtomicBool, AtomicUsize},
    },
    thread,
    time::{Duration, Instant},
};

const THREADS: usize = 6;
/// Records of the always-on tests: one E_RECORD_LENGTH each.
const RECORDS: usize = 20_000;
const CANCEL_DISPOSITIONS: [&str; 4] = [
    "requested",
    "already_requested",
    "too_late",
    "already_terminal",
];

fn bench(root: &Path) -> Bench {
    Bench::new(
        Configuration::new(lintra::AnalysisBundle::builtin().unwrap())
            .unwrap()
            .with_spool_root(root.to_owned()),
    )
}

/// Run spools of the instance under its private root.
fn spools(root: &Path) -> usize {
    fs::read_dir(root)
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("lintra-desktop-run-")
        })
        .count()
}

fn code(frame: &Value) -> &str {
    assert_eq!(frame["kind"], "error", "expected an error: {frame}");
    frame["error"]["code"].as_str().unwrap()
}

fn run_payload(run: &Value) -> Value {
    json!({"schemaVersion":1,"run":run})
}

/// One request as the product serves it. The dispatcher takes one request at
/// a time and refuses an overlapping one with IPC_BUSY before decoding it
/// (CONTRACT.md: concurrency limit, no unbounded queue). In the product the
/// command is synchronous (Tauri `body_blocking`), so calls do not overlap;
/// here threads do: a refusal is checked (no request id, nothing decoded)
/// and the request is sent again.
fn serial(bench: &Bench, operation: &str, payload: &Value) -> Value {
    loop {
        let frame = bench.call(operation, payload.clone());
        if frame["kind"] != "error" || frame["error"]["code"] != "IPC_BUSY" {
            return frame;
        }
        assert!(frame["request_id"].is_null(), "{frame}");
        thread::yield_now();
    }
}

fn serial_ok(bench: &Bench, operation: &str, payload: &Value) -> Value {
    let frame = serial(bench, operation, payload);
    assert_eq!(frame["kind"], "result", "{operation}: {frame}");
    frame["payload"].clone()
}

/// `Bench::terminal` for a test where other threads call the dispatcher.
fn terminal(bench: &Bench, run: &Value) -> Value {
    let deadline = Instant::now() + Duration::from_secs(600);
    loop {
        let state = serial_ok(bench, "validation_state", &run_payload(run));
        if state["state"] == "terminal" {
            return state;
        }
        assert!(Instant::now() < deadline, "run did not finish");
        thread::sleep(Duration::from_millis(2));
    }
}

/// Stops the threads of a storm when dropped, also while the test thread
/// unwinds: a scope waits for its threads, so a panic before the stop would
/// otherwise wait forever.
struct Stop<'a>(&'a AtomicBool);
impl Drop for Stop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

/// Deterministic xorshift64 for the schedules.
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n.max(1)
    }
}

/// Wall time of one uncancelled run of `plan`, to spread schedules over it,
/// and that run, whose report it published.
fn run_duration(bench: &Bench, plan: &Value) -> (Duration, Value) {
    let started = Instant::now();
    let run = bench.start(plan, "local_only");
    bench.terminal(&run);
    let duration = started.elapsed();
    bench.ok("validation_acknowledge", run_payload(&run));
    (duration, run)
}

#[test]
fn concurrent_starts_reserve_one_run_and_every_other_start_is_refused() {
    let (root, inputs) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let bench = bench(root.path());
    let (plan, _) = bench.plan("local_only", &[length_stress(inputs.path(), RECORDS)]);
    let mut runs = BTreeSet::new();
    for round in 0..10 {
        let barrier = Barrier::new(THREADS);
        let replies: Vec<Value> = thread::scope(|scope| {
            let handles: Vec<_> = (0..THREADS)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        bench.call(
                            "validation_start",
                            json!({"schemaVersion":1,"plan_ref":plan,"mode":"local_only"}),
                        )
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let started: Vec<&Value> = replies.iter().filter(|f| f["kind"] == "result").collect();
        assert_eq!(
            started.len(),
            1,
            "round {round}: one reservation: {replies:?}"
        );
        // Busy while it runs; invalid_state once it is terminal and not yet
        // acknowledged (a fast run may already be): never a second worker.
        for frame in replies.iter().filter(|f| f["kind"] == "error") {
            assert!(
                ["IPC_BUSY", "IPC_INVALID_STATE"].contains(&code(frame)),
                "round {round}: {frame}"
            );
        }
        let run = started[0]["payload"].clone();
        assert!(
            runs.insert(run.to_string()),
            "round {round}: run id reused: {run}"
        );
        let terminal = bench.terminal(&run);
        assert_eq!(
            terminal["outcome"]["status"], "completed_invalid",
            "{terminal}"
        );
        let query = bench.query(&run, json!({"schemaVersion":1}));
        assert_eq!(query["total_matches"], RECORDS.to_string(), "{query}");
        bench.ok("validation_acknowledge", run_payload(&run));
        // Only the published report keeps a spool; superseded ones are gone.
        assert_eq!(spools(root.path()), 1, "round {round}");
    }
    bench.state.shutdown();
    assert_eq!(spools(root.path()), 0);
}

#[test]
fn requests_of_a_previous_run_are_stale_and_never_reach_the_current_one() {
    let (root, inputs) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let bench = bench(root.path());
    let (plan, _) = bench.plan("local_only", &[length_stress(inputs.path(), 5 * RECORDS)]);
    // The storm must overlap the publication to prove anything: reads of the
    // old report served before it and refused after it are counted.
    let (served_before, refused_after) = (AtomicUsize::new(0), AtomicUsize::new(0));
    for round in 0..3 {
        let old = bench.start(&plan, "local_only");
        bench.terminal(&old);
        let query = bench.query(&old, json!({"schemaVersion":1}))["query_ref"].clone();
        let page = json!({"schemaVersion":1,"query_ref":query,"offset":"0","limit":128});
        assert_eq!(bench.ok("results_page", page.clone())["run"], old);
        bench.ok("validation_acknowledge", run_payload(&old));

        let current = bench.start(&plan, "local_only");
        let done = AtomicBool::new(false);
        // Instant at which the publication of `current` had certainly happened:
        // the terminal snapshot is read after the dispatcher published it.
        let published = Mutex::new(None::<Instant>);
        let late_pages = thread::scope(|scope| {
            let storm = (0..THREADS).map(|t| {
                let (old, page, query, done, published) = (&old, &page, &query, &done, &published);
                let (served_before, refused_after) = (&served_before, &refused_after);
                let bench = &bench;
                scope.spawn(move || {
                    let mut late = Vec::new();
                    while !done.load(Ordering::Acquire) {
                        // Run requests naming the previous run: always stale,
                        // whatever the current run is doing.
                        for operation in [
                            "validation_state",
                            "validation_progress",
                            "validation_cancel",
                            "validation_acknowledge",
                            "validation_budget",
                        ] {
                            let frame = serial(bench, operation, &run_payload(old));
                            assert_eq!(code(&frame), "IPC_STALE_CONTEXT", "{operation}: {frame}");
                        }
                        // Reads of the previous report: valid until the new
                        // one is published, then refused. A page served after
                        // the publication would be a stale view.
                        let sent = Instant::now();
                        for (operation, payload) in [
                            ("results_page", page.clone()),
                            (
                                "results_query_state",
                                json!({"schemaVersion":1,"query_ref":query}),
                            ),
                            (
                                "results_query",
                                json!({"schemaVersion":1,"run":old,"filters":{"schemaVersion":1}}),
                            ),
                        ] {
                            let frame = serial(bench, operation, &payload);
                            let after = published.lock().unwrap().is_some_and(|at| sent > at);
                            if frame["kind"] == "result" {
                                if let Some(run) = frame["payload"].get("run") {
                                    assert_eq!(run, old, "{operation}: {frame}");
                                }
                                if after {
                                    late.push(format!("thread {t} {operation}: {frame}"));
                                } else {
                                    served_before.fetch_add(1, Ordering::Relaxed);
                                }
                            } else {
                                if after {
                                    refused_after.fetch_add(1, Ordering::Relaxed);
                                }
                                assert!(
                                    ["IPC_STALE_CONTEXT", "IPC_INVALID_STATE"]
                                        .contains(&code(&frame)),
                                    "{operation}: {frame}"
                                );
                            }
                        }
                        // A renderer polls; a tight loop would only starve the others.
                        thread::sleep(Duration::from_micros(100));
                    }
                    late
                })
            });
            let storm: Vec<_> = storm.collect();
            let stop = Stop(&done);
            let terminal = terminal(&bench, &current);
            *published.lock().unwrap() = Some(Instant::now());
            // Let the storm run past the publication before stopping it.
            thread::sleep(Duration::from_millis(50));
            drop(stop);
            assert_eq!(
                terminal["cancel_requested"], false,
                "round {round}: {terminal}"
            );
            assert_eq!(
                terminal["outcome"]["status"], "completed_invalid",
                "{terminal}"
            );
            storm
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect::<Vec<_>>()
        });
        assert!(
            late_pages.is_empty(),
            "round {round}: stale views {late_pages:?}"
        );
        // After the publication every handle of the previous run is refused.
        for (operation, payload) in [
            ("validation_state", run_payload(&old)),
            ("results_page", page.clone()),
            (
                "results_query_state",
                json!({"schemaVersion":1,"query_ref":query}),
            ),
            (
                "results_query",
                json!({"schemaVersion":1,"run":old,"filters":{"schemaVersion":1}}),
            ),
        ] {
            assert_eq!(
                code(&bench.call(operation, payload)),
                "IPC_STALE_CONTEXT",
                "{operation}"
            );
        }
        let query = bench.query(&current, json!({"schemaVersion":1}));
        assert_eq!(query["total_matches"], (5 * RECORDS).to_string(), "{query}");
        bench.ok("validation_acknowledge", run_payload(&current));
        assert_eq!(spools(root.path()), 1, "round {round}");
    }
    let (served, refused) = (served_before.into_inner(), refused_after.into_inner());
    println!("LINTRA_LIFECYCLE previous_run reads served_before {served} refused_after {refused}");
    assert!(
        served > 0 && refused > 0,
        "storm did not overlap the publication"
    );
    bench.state.shutdown();
    assert_eq!(spools(root.path()), 0);
}

#[test]
fn cancel_against_completion_has_one_real_terminal_and_keeps_the_previous_report() {
    let (root, inputs) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let bench = bench(root.path());
    let (plan, _) = bench.plan("local_only", &[length_stress(inputs.path(), RECORDS)]);
    let (duration, warmup) = run_duration(&bench, &plan);
    let span = duration.as_micros() as u64 * 3 / 2;
    let mut rng = Rng(0x7005_C0DE);
    // The warmup report is the previous one from the first round on: its
    // identity is checked even when every round is cancelled (review R1).
    let mut previous = warmup;
    let mut outcomes = std::collections::BTreeMap::<String, usize>::new();
    for round in 0..30 {
        let run = bench.start(&plan, "local_only");
        let delays: Vec<u64> = (0..THREADS).map(|_| rng.below(span)).collect();
        let dispositions: Vec<String> = thread::scope(|scope| {
            let handles: Vec<_> = delays
                .iter()
                .map(|delay| {
                    let (bench, run) = (&bench, &run);
                    scope.spawn(move || {
                        thread::sleep(Duration::from_micros(*delay));
                        (0..2)
                            .map(|_| {
                                serial_ok(bench, "validation_cancel", &run_payload(run))["disposition"]
                                    .as_str()
                                    .unwrap()
                                    .to_owned()
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        });
        let terminal = bench.terminal(&run);
        let requested = dispositions.iter().filter(|d| *d == "requested").count();
        assert!(
            dispositions
                .iter()
                .all(|d| CANCEL_DISPOSITIONS.contains(&d.as_str())),
            "{dispositions:?}"
        );
        assert!(
            requested <= 1,
            "round {round}: one token cancel: {dispositions:?}"
        );
        let outcome = &terminal["outcome"];
        let label = match (outcome["kind"].as_str(), outcome["status"].as_str()) {
            (Some("not_started"), _) => "not_started",
            (Some("validation"), Some("cancelled")) => "cancelled",
            (Some("validation"), Some("completed_invalid")) => "completed_invalid",
            _ => panic!("round {round}: unexpected outcome {terminal}"),
        };
        *outcomes.entry(label.to_owned()).or_default() += 1;
        if label == "completed_invalid" {
            // A request before the last checkpoint does not prove a cancel:
            // the real, complete result stands.
            assert_eq!(outcome["report_available"], true, "{terminal}");
            assert_eq!(outcome["truncated"], false, "{terminal}");
            let query = bench.query(&run, json!({"schemaVersion":1}));
            assert_eq!(query["total_matches"], RECORDS.to_string(), "{query}");
            previous = run.clone();
        } else {
            // Cancelled or not started only after an accepted request, and
            // never a published report: the previous one keeps its identity.
            assert_eq!(
                requested, 1,
                "round {round}: cancel invented: {terminal} {dispositions:?}"
            );
            assert_ne!(outcome["report_available"], true, "{terminal}");
            let frame = bench.call(
                "results_query",
                json!({"schemaVersion":1,"run":run,"filters":{"schemaVersion":1}}),
            );
            assert_eq!(code(&frame), "IPC_STALE_CONTEXT", "round {round}: {frame}");
            let query = bench.query(&previous, json!({"schemaVersion":1}));
            assert_eq!(query["run"], previous, "round {round}: {query}");
            assert_eq!(query["total_matches"], RECORDS.to_string(), "{query}");
        }
        bench.ok("validation_acknowledge", run_payload(&run));
        assert!(
            spools(root.path()) <= 1,
            "round {round}: {} spools",
            spools(root.path())
        );
    }
    println!("LINTRA_LIFECYCLE cancel_against_completion outcomes {outcomes:?} span_us {span}");
    bench.state.shutdown();
    assert_eq!(spools(root.path()), 0);
}

#[test]
fn close_against_running_work_refuses_new_requests_and_shutdown_cleans_every_spool() {
    let inputs = tempfile::tempdir().unwrap();
    let input = length_stress(inputs.path(), 5 * RECORDS);
    let mut rng = Rng(0xC105_E000);
    let mut span = None;
    // Even rounds close during a run, odd rounds while a filtered query of a
    // published report is being built on its own thread.
    for round in 0..8 {
        let root = tempfile::tempdir().unwrap();
        let bench = bench(root.path());
        let (plan, _) = bench.plan("local_only", std::slice::from_ref(&input));
        let span =
            *span.get_or_insert_with(|| run_duration(&bench, &plan).0.as_micros() as u64 * 3 / 2);
        let run = bench.start(&plan, "local_only");
        if round % 2 == 1 {
            bench.terminal(&run);
            bench.ok(
                "results_query",
                json!({"schemaVersion":1,"run":run,"filters":{"schemaVersion":1,"code":"E_RECORD_LENGTH"}}),
            );
        }
        let delay = Duration::from_micros(rng.below(span));
        thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(delay);
                bench.state.close();
            });
            // The renderer keeps polling: answers are this run's until the
            // close, then stale; no terminal is invented for it.
            loop {
                let frame = bench.call("validation_state", run_payload(&run));
                if frame["kind"] == "error" {
                    assert_eq!(code(&frame), "IPC_STALE_CONTEXT", "{frame}");
                    break;
                }
                assert_eq!(frame["payload"]["run"], run, "{frame}");
                thread::sleep(Duration::from_millis(1));
            }
        });
        for (operation, payload) in [
            (
                "validation_start",
                json!({"schemaVersion":1,"plan_ref":plan,"mode":"local_only"}),
            ),
            (
                "results_query",
                json!({"schemaVersion":1,"run":run,"filters":{"schemaVersion":1}}),
            ),
            ("plan_prepare", json!({"schemaVersion":1,"plan_ref":plan})),
        ] {
            assert_eq!(
                code(&bench.call(operation, payload)),
                "IPC_STALE_CONTEXT",
                "{operation}"
            );
        }
        let started = Instant::now();
        bench.state.shutdown();
        println!(
            "LINTRA_LIFECYCLE close round {round} delay_us {} shutdown_ms {:.3}",
            delay.as_micros(),
            ms(started)
        );
        assert_eq!(
            spools(root.path()),
            0,
            "round {round}: spool left after shutdown"
        );
    }
}

// ---------------------------------------------------------------------------
// Measurement (not a gate): resources over many cycles and shutdown duration.
// ---------------------------------------------------------------------------

/// Threads and open descriptors of this process (Linux).
fn handles() -> (usize, usize) {
    let count = |dir: &str| fs::read_dir(dir).map(|d| d.count()).unwrap_or(0);
    (count("/proc/self/task"), count("/proc/self/fd"))
}

/// Default number of cycles; `LINTRA_LIFECYCLE_CYCLES` overrides it.
const CYCLES: usize = 60;
const CYCLE_RECORDS: usize = 100_000;
const SHUTDOWN_RECORDS: usize = 1_000_000;
const SHUTDOWN_REPEATS: usize = 5;

/// One kind of cycle per index: complete and read (queries, pages, a filtered
/// query), cancel during the run, or leave a filtered query building when the
/// next run supersedes the report.
fn cycle(bench: &Bench, plan: &Value, index: usize, span: Duration) -> &'static str {
    let run = bench.start(plan, "local_only");
    let kind = match index % 3 {
        0 => {
            bench.terminal(&run);
            let query = bench.query(&run, json!({"schemaVersion":1}));
            for page in 0..20u64 {
                let offset = (page * 4_096 % CYCLE_RECORDS as u64).to_string();
                bench.ok(
                    "results_page",
                    json!({"schemaVersion":1,"query_ref":query["query_ref"],"offset":offset,"limit":128}),
                );
            }
            bench.query(&run, json!({"schemaVersion":1,"code":"E_RECORD_LENGTH"}));
            "complete_and_read"
        }
        1 => {
            thread::sleep(span / 3);
            bench.ok("validation_cancel", run_payload(&run));
            bench.terminal(&run);
            "cancel_during_run"
        }
        _ => {
            bench.terminal(&run);
            bench.ok(
                "results_query",
                json!({"schemaVersion":1,"run":run,"filters":{"schemaVersion":1,"code":"E_RECORD_LENGTH"}}),
            );
            "query_left_building"
        }
    };
    bench.ok("validation_acknowledge", run_payload(&run));
    kind
}

/// One cycle of the measurement (see `measure_cycles`).
struct Sample {
    kind: &'static str,
    ms: f64,
    threads: usize,
    fds: usize,
    spools: usize,
    rss_kib: u64,
}

fn measure_cycles(inputs: &Path) -> Value {
    let root = tempfile::tempdir().unwrap();
    let bench = bench(root.path());
    let (plan, _) = bench.plan("local_only", &[length_stress(inputs, CYCLE_RECORDS)]);
    let span = run_duration(&bench, &plan).0;
    let cycles = std::env::var("LINTRA_LIFECYCLE_CYCLES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(CYCLES)
        .max(3);
    let baseline = (handles(), memory());
    // Fixed-size samples, allocated up front: a growing JSON log would itself
    // add about 2 KB of heap per cycle and look like a leak of the product.
    let mut samples: Vec<Sample> = Vec::with_capacity(cycles);
    for index in 0..cycles {
        let started = Instant::now();
        let kind = cycle(&bench, &plan, index, span);
        let (threads, fds) = handles();
        let spools = spools(root.path());
        assert!(spools <= 1, "cycle {index}: {spools} spools");
        let memory = memory();
        samples.push(Sample {
            kind,
            ms: ms(started),
            threads,
            fds,
            spools,
            rss_kib: memory["rss_kib"].as_u64().unwrap_or(0),
        });
    }
    // Bounded, not merely small: the last third never exceeds the first.
    let max = |field: fn(&Sample) -> usize, range: std::ops::Range<usize>| {
        samples[range].iter().map(field).max().unwrap()
    };
    let third = cycles / 3;
    for (name, field) in [
        ("threads", (|s: &Sample| s.threads) as fn(&Sample) -> usize),
        ("fds", |s| s.fds),
    ] {
        assert!(
            max(field, cycles - third..cycles) <= max(field, 0..third),
            "{name} grows over the cycles"
        );
    }
    // RSS is reported, not judged: no ratified threshold, and the allocator
    // keeps freed memory (P7-04). A leak shows as a steady slope instead.
    let rss =
        |range: std::ops::Range<usize>| samples[range].iter().map(|s| s.rss_kib).max().unwrap();
    let rss_thirds = json!({"first_max_kib":rss(0..third),"middle_max_kib":rss(third..cycles - third),
        "last_max_kib":rss(cycles - third..cycles)});
    let samples: Vec<Value> = samples
        .iter()
        .enumerate()
        .map(|(cycle, s)| {
            json!({"cycle":cycle,"kind":s.kind,"ms":s.ms,"threads":s.threads,"fds":s.fds,
                "spools":s.spools,"rss_kib":s.rss_kib})
        })
        .collect();
    let before_shutdown = handles();
    let started = Instant::now();
    bench.state.close();
    bench.state.shutdown();
    let shutdown_ms = ms(started);
    let after = handles();
    assert_eq!(spools(root.path()), 0);
    json!({"records":CYCLE_RECORDS,"run_ms":span.as_secs_f64()*1000.0,
        "baseline":{"threads":baseline.0.0,"fds":baseline.0.1,"memory":baseline.1},
        "rss_thirds":rss_thirds,"samples":samples,"before_shutdown":{"threads":before_shutdown.0,"fds":before_shutdown.1},
        "shutdown_ms":shutdown_ms,"after_shutdown":{"threads":after.0,"fds":after.1,"memory":memory()}})
}

/// close() then shutdown(), as the window close and the Exit event call them.
fn measure_shutdown(input: &Path, scenario: &str, span: Duration) -> Value {
    let root = tempfile::tempdir().unwrap();
    let bench = bench(root.path());
    let (plan, _) = bench.plan("local_only", &[input.to_owned()]);
    let mut stage = Value::Null;
    match scenario {
        "configured_idle" => {}
        "running" => {
            let run = bench.start(&plan, "local_only");
            thread::sleep(span * 2 / 5);
            stage = bench.ok("validation_state", run_payload(&run))["state"].clone();
        }
        "published_idle" | "query_building" => {
            let run = bench.start(&plan, "local_only");
            bench.terminal(&run);
            if scenario == "query_building" {
                bench.ok(
                    "results_query",
                    json!({"schemaVersion":1,"run":run,"filters":{"schemaVersion":1,"code":"E_RECORD_LENGTH"}}),
                );
            }
        }
        other => panic!("unknown scenario {other}"),
    }
    let spools_before = spools(root.path());
    let started = Instant::now();
    bench.state.close();
    let close_ms = ms(started);
    bench.state.shutdown();
    let total_ms = ms(started);
    let left = spools(root.path());
    assert_eq!(left, 0, "{scenario}: spool left after shutdown");
    json!({"stage_at_close":stage,"spools_before":spools_before,"close_ms":close_ms,
        "close_to_shutdown_end_ms":total_ms,"spools_after":left})
}

fn measure_all(inputs: &Path) -> Value {
    let cycles = measure_cycles(inputs);
    let big = inputs.join("shutdown");
    fs::create_dir_all(&big).unwrap();
    let input = length_stress(&big, SHUTDOWN_RECORDS);
    let span = {
        let root = tempfile::tempdir().unwrap();
        let bench = bench(root.path());
        let (plan, _) = bench.plan("local_only", std::slice::from_ref(&input));
        let span = run_duration(&bench, &plan).0;
        bench.state.shutdown();
        span
    };
    let mut shutdown = serde_json::Map::new();
    for scenario in [
        "configured_idle",
        "running",
        "published_idle",
        "query_building",
    ] {
        let runs: Vec<Value> = (0..SHUTDOWN_REPEATS)
            .map(|_| measure_shutdown(&input, scenario, span))
            .collect();
        let total: Vec<f64> = runs
            .iter()
            .map(|r| r["close_to_shutdown_end_ms"].as_f64().unwrap())
            .collect();
        shutdown.insert(scenario.into(), json!({"stats":stats(&total),"runs":runs}));
    }
    json!({"cycles":cycles,"shutdown":{"records":SHUTDOWN_RECORDS,"run_ms":span.as_secs_f64()*1000.0,
        "scenarios":shutdown}})
}

#[test]
#[ignore = "explicit T-MIG-P7-05 measurement: LINTRA_LIFECYCLE_OUT=<file>"]
fn lifecycle_measurement_through_the_dispatcher() {
    let minimum = std::env::var("LINTRA_PERF_MIN_AVAILABLE_MIB")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1536u64);
    if let Some(free) = available_mib()
        && free < minimum
    {
        println!("LINTRA_LIFECYCLE SKIPPED_LOW_MEMORY {free} MiB");
        return;
    }
    let inputs = tempfile::tempdir().unwrap();
    let started = Instant::now();
    let result = measure_all(inputs.path());
    let line = json!({"result":result,"seconds":started.elapsed().as_secs_f64(),
        "temp_dir":std::env::temp_dir(),"available_mib_at_end":available_mib()});
    println!("LINTRA_LIFECYCLE_DONE");
    if let Ok(out) = std::env::var("LINTRA_LIFECYCLE_OUT") {
        fs::write(
            PathBuf::from(out),
            serde_json::to_vec_pretty(&line).unwrap(),
        )
        .unwrap();
    }
}
