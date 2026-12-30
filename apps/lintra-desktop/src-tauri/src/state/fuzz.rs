//! T-MIG-P7-01: negative IPC tests and payload fuzz through the real entry
//! point, `AppState::handle` (the one the `lintra_ipc` command calls).
//!
//! Every response must be a typed IPC frame and no input may panic:
//! - the call is wrapped in `catch_unwind`; a panic fails the test with the
//!   offending input;
//! - the reply is at most 1 MiB, valid JSON with `schemaVersion = 1`, either a
//!   result or an error whose code and category are the closed IPC v1 set;
//! - an error echoes the request id only when the envelope was decoded;
//! - structural mutations of a payload (missing or unknown field, wrong JSON
//!   type, other schemaVersion) are protocol errors, rejected before any state
//!   is touched;
//! - after the campaign the session still answers (the dispatcher's gate is
//!   not poisoned).
//!
//! Seeds are real: a session goes from the catalogue to a published report,
//! a selected diagnostic, a domain read and an export attempt, so the mutated
//! payloads carry live handles and reach the handlers, not only the decoders.
//! Inputs come from a fixed xorshift seed: the campaign is reproducible.
use super::*;
use serde_json::{Map, Value};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    time::{Duration, Instant},
};

const ORIGIN: &str = "tauri://localhost/";
const CODES: [(&str, &str); 9] = [
    ("IPC_UNSUPPORTED_VERSION", "protocol"),
    ("IPC_INVALID_MESSAGE", "protocol"),
    ("IPC_PAYLOAD_TOO_LARGE", "protocol"),
    ("IPC_UNKNOWN_OPERATION", "protocol"),
    ("IPC_UNAUTHORIZED", "technical"),
    ("IPC_STALE_CONTEXT", "technical"),
    ("IPC_BUSY", "technical"),
    ("IPC_INVALID_STATE", "technical"),
    ("IPC_TECHNICAL_FAILURE", "technical"),
];

fn state() -> AppState {
    let state = AppState::new(false);
    #[cfg(target_os = "windows")]
    state
        .guards
        .resource_guard_ready
        .store(true, Ordering::Release);
    state
}

/// Deterministic xorshift64*: no dependency, same inputs on every run.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// A live session and the file the native picker returns.
struct Session {
    state: AppState,
    input: PathBuf,
    _inputs: tempfile::TempDir,
}
impl Session {
    /// One call, checked: no panic, a typed frame. Returns the frame.
    fn call(&self, raw: &[u8]) -> Value {
        let input = self.input.clone();
        let picker = move || -> Result<Option<PathBuf>, ErrorCode> { Ok(Some(input.clone())) };
        let reply = catch_unwind(AssertUnwindSafe(|| {
            self.state
                .handle("main", &Url::parse(ORIGIN).unwrap(), Some(raw), &picker)
        }))
        .unwrap_or_else(|_| {
            panic!(
                "panic on input {}",
                String::from_utf8_lossy(&raw[..raw.len().min(400)])
            )
        });
        typed(raw, &reply)
    }
    fn op(&self, operation: &str, payload: &Value) -> Value {
        self.call(&frame(operation, payload))
    }
    /// A step of the seed session: it must succeed.
    fn ok(&self, operation: &str, payload: &Value) -> Value {
        let frame = self.op(operation, payload);
        assert_eq!(frame["kind"], "result", "{operation} {payload}: {frame}");
        frame["payload"].clone()
    }
}

fn frame(operation: &str, payload: &Value) -> Vec<u8> {
    serde_json::to_vec(&json!({"schemaVersion":1,"request_id":"fuzz_1","kind":"request","operation":operation,"payload":payload}))
        .unwrap()
}

/// Sorted keys of a JSON object (empty for any other value).
fn keys(value: &Value) -> Vec<&str> {
    let mut keys: Vec<&str> = value
        .as_object()
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default();
    keys.sort_unstable();
    keys
}

/// CONTRACT.md, «Versione dei DTO»: the operations whose reply payload is in
/// its second form, the same as `REPLY_V2` in `ipc.ts`.
fn reply_version(raw: &[u8]) -> u64 {
    let request: Value = serde_json::from_slice(raw).unwrap_or_default();
    match request["operation"].as_str().unwrap_or_default() {
        "xlsx_state"
        | "export_state"
        | "history_archive_backup"
        | "history_archive_restore"
        | "history_archive_default"
        | "history_archive_create_default"
        | "history_archive_select"
        | "history_archive_import"
        | "analysis_history_start"
        | "history_run_start"
        | "history_namespace_check"
        | "history_read_snapshots"
        | "history_read_diff"
        | "history_read_record" => 2,
        _ => 1,
    }
}

/// The closed reply contract of IPC v1; returns the parsed frame.
fn typed(raw: &[u8], reply: &[u8]) -> Value {
    let shown = || String::from_utf8_lossy(&raw[..raw.len().min(400)]).into_owned();
    assert!(
        reply.len() <= ipc::MAX_BYTES,
        "oversized reply to {}",
        shown()
    );
    let frame: Value =
        serde_json::from_slice(reply).unwrap_or_else(|_| panic!("non-JSON reply to {}", shown()));
    assert_eq!(frame["schemaVersion"], 1, "{}", shown());
    // The id is echoed only when the envelope was decoded: it is then a
    // well-formed id taken from this request (a mutation may still leave a
    // valid one); otherwise it is null.
    let echoed = |id: &str| {
        !id.is_empty()
            && id.len() <= 64
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
            && String::from_utf8_lossy(raw).contains(&format!("\"{id}\""))
    };
    // CONTRACT.md: the envelope and the error DTO have exactly these keys
    // (R1 of the Codex review: no extra field, the inner schemaVersion too).
    match frame["kind"].as_str() {
        Some("result") => {
            assert_eq!(
                keys(&frame),
                ["kind", "payload", "request_id", "schemaVersion"],
                "{frame}"
            );
            assert!(frame["request_id"].as_str().is_some_and(echoed), "{frame}");
            assert_eq!(frame["payload"]["schemaVersion"], reply_version(raw));
        }
        Some("error") => {
            let code = frame["error"]["code"].as_str().unwrap_or_default();
            let category = CODES
                .iter()
                .find(|(wire, _)| *wire == code)
                .unwrap_or_else(|| panic!("untyped error {frame} for {}", shown()))
                .1;
            assert_eq!(frame["error"]["category"], category, "{}", shown());
            assert_eq!(
                keys(&frame),
                ["error", "kind", "request_id", "schemaVersion"],
                "{frame}"
            );
            assert_eq!(
                keys(&frame["error"]),
                ["category", "code", "schemaVersion"],
                "{frame}"
            );
            assert_eq!(frame["error"]["schemaVersion"], 1, "{frame}");
            assert!(
                frame["request_id"].is_null() || frame["request_id"].as_str().is_some_and(echoed),
                "{frame}"
            );
        }
        _ => panic!("reply is neither result nor error: {frame} for {}", shown()),
    }
    frame
}

fn find<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => map
            .get(key)
            .filter(|v| !v.is_null())
            .or_else(|| map.values().find_map(|v| find(v, key))),
        Value::Array(items) => items.iter().find_map(|v| find(v, key)),
        _ => None,
    }
}

/// A session on the embedded SYNTHETIC bundle with a published report of
/// field diagnostics, and one valid payload per IPC operation, live handles
/// included. Handles that the flow does not produce (budget confirmation,
/// an export the native dialog never allowed) are well-formed but unknown.
fn session() -> (Session, Vec<(&'static str, Value)>) {
    let inputs = tempfile::tempdir().unwrap();
    let input = inputs.path().join("fields.txt");
    std::fs::write(&input, b"002B  \n00XA  \n").unwrap();
    let state = state();
    *state.gate.lock().unwrap() =
        Some(Configuration::new(lintra::AnalysisBundle::builtin().unwrap()).unwrap());
    let s = Session {
        state,
        input,
        _inputs: inputs,
    };
    let v = |value: Value| value;
    s.ok("app_info", &json!({"schemaVersion":1}));
    s.ok("client_ready", &json!({"schemaVersion":1}));
    let catalog = s.ok("catalog_page", &json!({"schemaVersion":1,"offset":"0"}));
    let schema_ref = catalog["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["flow_id"] == "SYNTHETIC")
        .unwrap()["schema_ref"]
        .clone();
    let selected = s.ok(
        "configuration_select",
        &json!({"schemaVersion":1,"schema_ref":schema_ref,"encoding":"utf8"}),
    );
    let configuration_ref = selected["configuration_ref"].clone();
    let page = s.ok(
        "configuration_page",
        &json!({"schemaVersion":1,"configuration_ref":configuration_ref,"offset":"0"}),
    );
    let trace_ref = find(&page, "trace_ref").unwrap().clone();
    let draft = s.ok("plan_create", &json!({"schemaVersion":1,"configuration_ref":configuration_ref,"mode":"local_only","trace_ref":trace_ref}));
    let picked = s.ok(
        "plan_input_choose",
        &json!({"schemaVersion":1,"plan_ref":draft["plan_ref"],"trace_ref":trace_ref}),
    );
    let plan_ref = picked["plan_ref"].clone();
    s.ok(
        "plan_prepare",
        &json!({"schemaVersion":1,"plan_ref":plan_ref}),
    );
    let started = s.ok(
        "validation_start",
        &json!({"schemaVersion":1,"plan_ref":plan_ref,"mode":"local_only"}),
    );
    // validation_start answers with the RunRef itself.
    let run = started;
    let deadline = Instant::now() + Duration::from_secs(30);
    while s.ok("validation_state", &json!({"schemaVersion":1,"run":run}))["state"] != "terminal" {
        assert!(Instant::now() < deadline, "run did not finish");
        std::thread::sleep(Duration::from_millis(5));
    }
    let query = s.ok(
        "results_query",
        &json!({"schemaVersion":1,"run":run,"filters":{"schemaVersion":1}}),
    );
    let query_ref = query["query_ref"].clone();
    while s.ok(
        "results_query_state",
        &json!({"schemaVersion":1,"query_ref":query_ref}),
    )["state"]
        == "building"
    {
        assert!(Instant::now() < deadline, "query did not settle");
        std::thread::sleep(Duration::from_millis(5));
    }
    let rows = s.ok(
        "results_page",
        &json!({"schemaVersion":1,"query_ref":query_ref,"offset":"0","limit":128}),
    );
    let diagnostic_ref = rows["rows"][0]["diagnostic_ref"].clone();
    let selection = s.ok(
        "results_select",
        &json!({"schemaVersion":1,"query_ref":query_ref,"diagnostic_ref":diagnostic_ref}),
    );
    let selection_ref = selection["selection_ref"].clone();
    let component_ref = selection["components"][0]["component_ref"].clone();
    let sources = s.ok(
        "results_sources",
        &json!({"schemaVersion":1,"selection_ref":selection_ref,"offset":"0","limit":64}),
    );
    let source_ref = find(&sources, "source_ref").unwrap().clone();
    let domain = s.ok("results_domain", &json!({"schemaVersion":1,"selection_ref":selection_ref,"source_ref":source_ref,"cursor_ref":null}));
    let read_ref = domain
        .get("read_ref")
        .filter(|r| !r.is_null())
        .cloned()
        .unwrap_or(v(json!(format!("r_{}", "7".repeat(32)))));
    let about = s.ok("report_about", &json!({"schemaVersion":1,"run":run}));
    let report_ref = about["report_ref"].clone();
    let unknown = |prefix: &str| json!(format!("{prefix}_{}", "5".repeat(32)));
    let candidate =
        json!({"schemaVersion":1,"instance_id":"5".repeat(32),"candidate_id":"5".repeat(32)});
    let seeds = vec![
        ("app_info", json!({"schemaVersion":1})),
        ("client_ready", json!({"schemaVersion":1})),
        ("catalog_page", json!({"schemaVersion":1,"offset":"0"})),
        (
            "configuration_select",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"encoding":"utf8"}),
        ),
        (
            "configuration_page",
            json!({"schemaVersion":1,"configuration_ref":configuration_ref,"offset":"0"}),
        ),
        (
            "plan_create",
            json!({"schemaVersion":1,"configuration_ref":configuration_ref,"mode":"local_only","trace_ref":trace_ref}),
        ),
        (
            "plan_input_choose",
            json!({"schemaVersion":1,"plan_ref":plan_ref,"trace_ref":trace_ref}),
        ),
        (
            "plan_parameter_set",
            json!({"schemaVersion":1,"plan_ref":plan_ref,"parameter_ref":unknown("parameter"),"value":{"schemaVersion":1,"kind":"text","text":"a"}}),
        ),
        (
            "plan_prepare",
            json!({"schemaVersion":1,"plan_ref":plan_ref}),
        ),
        (
            "validation_start",
            json!({"schemaVersion":1,"plan_ref":plan_ref,"mode":"local_only"}),
        ),
        ("validation_state", json!({"schemaVersion":1,"run":run})),
        (
            "validation_acknowledge",
            json!({"schemaVersion":1,"run":run}),
        ),
        ("validation_cancel", json!({"schemaVersion":1,"run":run})),
        ("validation_progress", json!({"schemaVersion":1,"run":run})),
        ("resource_budget_state", json!({"schemaVersion":1})),
        ("validation_budget", json!({"schemaVersion":1,"run":run})),
        (
            "validation_budget_decide",
            json!({"schemaVersion":1,"run":run,"confirmation_ref":unknown("budget"),"decision":"proceed"}),
        ),
        (
            "results_query",
            json!({"schemaVersion":1,"run":run,"filters":{"schemaVersion":1,"code":"E_INVALID_DOMAIN","line":"1"}}),
        ),
        (
            "results_query_state",
            json!({"schemaVersion":1,"query_ref":query_ref}),
        ),
        (
            "results_page",
            json!({"schemaVersion":1,"query_ref":query_ref,"offset":"0","limit":128}),
        ),
        ("results_overview", json!({"schemaVersion":1,"run":run})),
        (
            "results_select",
            json!({"schemaVersion":1,"query_ref":query_ref,"diagnostic_ref":diagnostic_ref}),
        ),
        (
            "results_text",
            json!({"schemaVersion":1,"selection_ref":selection_ref,"component_ref":component_ref,"offset":"0","limit":64}),
        ),
        (
            "results_context",
            json!({"schemaVersion":1,"selection_ref":selection_ref,"offset":"0","limit":64}),
        ),
        (
            "results_sources",
            json!({"schemaVersion":1,"selection_ref":selection_ref,"offset":"0","limit":64}),
        ),
        (
            "results_domain",
            json!({"schemaVersion":1,"selection_ref":selection_ref,"source_ref":source_ref,"cursor_ref":null}),
        ),
        (
            "results_domain_state",
            json!({"schemaVersion":1,"selection_ref":selection_ref,"read_ref":read_ref}),
        ),
        ("report_about", json!({"schemaVersion":1,"run":run})),
        (
            "report_controls",
            json!({"schemaVersion":1,"report_ref":report_ref,"offset":"0","limit":64}),
        ),
        (
            "export_prepare",
            json!({"schemaVersion":1,"report_ref":report_ref,"format":"jsonl"}),
        ),
        (
            "export_execute",
            json!({"schemaVersion":1,"export_ref":unknown("export")}),
        ),
        (
            "export_state",
            json!({"schemaVersion":1,"export_ref":unknown("export")}),
        ),
        (
            "export_cancel",
            json!({"schemaVersion":1,"export_ref":unknown("export")}),
        ),
        // U-CAD-02: no candidate is ever published here, so a well-formed
        // reference is stale; mutations must still be typed protocol errors.
        (
            "history_candidate_state",
            json!({"schemaVersion":1,"candidate":candidate}),
        ),
        (
            "history_candidate_decide",
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":"APPROVE 1 00","decision":"abandon"}),
        ),
        // U-CAD-06: a stale reference is refused before any native dialog.
        (
            "history_candidate_approve",
            json!({"schemaVersion":1,"candidate":candidate,"confirmation":"APPROVE 1 00","format":"jsonl"}),
        ),
        // U-CAD-03: the picker answers the input file, which is no key; no
        // archive is ever verified here and the synthetic schema has no
        // historical profile. Every answer stays typed.
        ("history_archive_state", json!({"schemaVersion":1})),
        (
            "history_key_choose",
            json!({"schemaVersion":1,"key_id":"synthetic-key"}),
        ),
        ("history_archive_choose", json!({"schemaVersion":1})),
        // U-OPS-03: no account folder in this instance, so a well-formed
        // creation is refused as a state error; nothing is created.
        (
            "history_archive_create",
            json!({"schemaVersion":1,"name":"cad"}),
        ),
        // U-OPS-06: no verified archive, so a backup is a state error.
        (
            "history_archive_backup",
            json!({"schemaVersion":2,"archive_ref":"5".repeat(32)}),
        ),
        // U-OPS-08: no key, so a restore is a state error; no dialog opens.
        ("history_archive_restore", json!({"schemaVersion":1})),
        (
            "history_namespace_parameters",
            json!({"schemaVersion":1,"schema_ref":schema_ref}),
        ),
        (
            "history_namespace_check",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"archive_ref":"5".repeat(32),
                "submission_id":"T1","values":[{"schemaVersion":1,"parameter_id":"year",
                "value":{"schemaVersion":1,"kind":"integer","text":"2026"}}]}),
        ),
        // U-CAD-07: no archive is verified here, so a well-formed read is
        // stale; the key dialog is never reached. Every answer stays typed.
        (
            "history_read_snapshots",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"archive_ref":"5".repeat(32),
                "values":[{"schemaVersion":1,"parameter_id":"sending_ulss",
                "value":{"schemaVersion":1,"kind":"text","text":"501"}}],"after":null}),
        ),
        (
            "history_read_diff",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"archive_ref":"5".repeat(32),
                "values":[{"schemaVersion":1,"parameter_id":"sending_ulss",
                "value":{"schemaVersion":1,"kind":"text","text":"501"}}],"revision":"1"}),
        ),
        ("history_read_diff_state", json!({"schemaVersion":1})),
        ("history_read_diff_cancel", json!({"schemaVersion":1})),
        (
            "history_read_diff_export",
            json!({"schemaVersion":1,"archive_ref":"5".repeat(32),"revision":"1"}),
        ),
        (
            "history_read_record",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"archive_ref":"5".repeat(32),
                "values":[{"schemaVersion":1,"parameter_id":"sending_ulss",
                "value":{"schemaVersion":1,"kind":"text","text":"501"}}],"trace_id":"T"}),
        ),
        // U-CAD-04: no archive is verified and no run publishes here, so a
        // well-formed reference is stale; every answer stays typed.
        (
            "history_origins_page",
            json!({"schemaVersion":1,"archive_ref":"5".repeat(32),"offset":"0"}),
        ),
        (
            "history_origin_attest",
            json!({"schemaVersion":1,"archive_ref":"5".repeat(32),"origin_ref":"6".repeat(32),
                "year":2026,"quarter":1,"reference":"r","responsible":"p",
                "evidence_sha256":"7".repeat(64)}),
        ),
        (
            "history_origin_withdraw",
            json!({"schemaVersion":1,"archive_ref":"5".repeat(32),"origin_ref":"6".repeat(32)}),
        ),
        (
            "history_omissions_state",
            json!({"schemaVersion":1,"archive_ref":"5".repeat(32)}),
        ),
        (
            "history_omissions_consent",
            json!({"schemaVersion":1,"archive_ref":"5".repeat(32),"omission_ref":"6".repeat(32),
                "confirmation":"PROCEED"}),
        ),
        // U-CAD-05: the synthetic schema has no historical profile and no
        // archive is verified, so traces are `not_historical` and a start is
        // stale; the picker answers the input file. Every answer stays typed.
        (
            "history_run_traces",
            json!({"schemaVersion":1,"schema_ref":schema_ref}),
        ),
        (
            "history_input_choose",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"trace_id":"T"}),
        ),
        (
            "history_run_start",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"archive_ref":"5".repeat(32),
                "submission_id":"T1","values":[{"schemaVersion":1,"parameter_id":"year",
                "value":{"schemaVersion":1,"kind":"integer","text":"2026"}}],
                "reference_policy":"strict"}),
        ),
        ("history_run_state", json!({"schemaVersion":1})),
        // No archive per flow here (no account folder) and no key: state errors.
        (
            "history_archive_default",
            json!({"schemaVersion":1,"schema_ref":schema_ref}),
        ),
        (
            "history_archive_create_default",
            json!({"schemaVersion":1,"schema_ref":schema_ref}),
        ),
        (
            "history_archive_select",
            json!({"schemaVersion":1,"schema_ref":schema_ref}),
        ),
        (
            "history_archive_import",
            json!({"schemaVersion":1,"schema_ref":schema_ref}),
        ),
        (
            "analysis_history_start",
            json!({"schemaVersion":1,"plan_ref":plan_ref}),
        ),
        ("catalog_refresh", json!({"schemaVersion":1})),
        // The picker answers a text file, which is no workbook, and no import
        // is ever current: well-formed references are stale.
        ("xlsx_choose", json!({"schemaVersion":1})),
        (
            "xlsx_state",
            json!({"schemaVersion":2,"import_ref":unknown("import"),"missing_offset":"0"}),
        ),
        (
            "xlsx_prepare",
            json!({"schemaVersion":1,"import_ref":unknown("import"),"flow":"ZZTEST","date":"2026-12-01",
                "types":[{"schemaVersion":1,"row":"3","kind":"AN"}]}),
        ),
        (
            "xlsx_save",
            json!({"schemaVersion":1,"import_ref":unknown("import"),"confirm_existing":false}),
        ),
        (
            "xlsx_cancel",
            json!({"schemaVersion":1,"import_ref":unknown("import")}),
        ),
    ];
    (s, seeds)
}

/// Values of every JSON type and the edges the decoders must reject or bound.
fn hostile(rng: &mut Rng) -> Vec<Value> {
    let mut deep = json!(0);
    for _ in 0..31 {
        deep = json!([deep]);
    }
    let mut values = vec![
        Value::Null,
        json!(true),
        json!(0),
        json!(-1),
        json!(1.5),
        json!(9_007_199_254_740_992u64),
        json!(u64::MAX),
        json!(""),
        json!("0"),
        json!("00"),
        json!("-1"),
        json!("+1"),
        json!(" 1"),
        json!("18446744073709551616"),
        json!("\u{0}"),
        json!("é"),
        json!("\u{202e}x"),
        json!("x".repeat(70)),
        json!("r".repeat(2_000)),
        json!([]),
        json!({}),
        json!({"schemaVersion":1}),
        deep,
    ];
    values.push(json!(format!(
        "q_{}",
        (0..32)
            .map(|_| char::from(b"0123456789abcdef"[rng.below(16)]))
            .collect::<String>()
    )));
    values
}

fn json_type(value: &Value) -> u8 {
    match value {
        Value::Null => 0,
        Value::Bool(_) => 1,
        Value::Number(_) => 2,
        Value::String(_) => 3,
        Value::Array(_) => 4,
        Value::Object(_) => 5,
    }
}

/// Nullable fields in IPC v1 (a null there is a valid request).
const NULLABLE: [(&str, &str); 4] = [
    ("validation_state", "run"),
    ("history_candidate_state", "candidate"),
    ("results_domain", "cursor_ref"),
    ("plan_create", "trace_ref"),
];

/// Structural and value mutations of one seed payload; `strict` marks those
/// that must be protocol errors.
fn mutations(operation: &str, seed: &Map<String, Value>, rng: &mut Rng) -> Vec<(Value, bool)> {
    let mut out = Vec::new();
    let with = |change: &dyn Fn(&mut Map<String, Value>)| {
        let mut payload = seed.clone();
        change(&mut payload);
        Value::Object(payload)
    };
    for version in [
        Value::Null,
        json!(0),
        // The other version: 1 where the seed has 2, and the reverse.
        json!(3 - seed["schemaVersion"].as_u64().unwrap()),
        json!("1"),
        json!(1.0),
        json!(-1),
    ] {
        out.push((
            with(&|p| {
                p.insert("schemaVersion".into(), version.clone());
            }),
            true,
        ));
    }
    out.push((
        with(&|p| {
            p.remove("schemaVersion");
        }),
        true,
    ));
    out.push((
        with(&|p| {
            p.insert("unexpected".into(), json!(1));
        }),
        true,
    ));
    out.push((
        with(&|p| {
            p.insert("__proto__".into(), json!({}));
        }),
        true,
    ));
    for key in seed.keys().filter(|key| *key != "schemaVersion") {
        out.push((
            with(&|p| {
                p.remove(key.as_str());
            }),
            true,
        ));
        for value in hostile(rng) {
            let nullable = value.is_null() && NULLABLE.contains(&(operation, key.as_str()));
            // A value of another JSON type must be rejected by the decoder.
            // (A null seed has no type to compare: its non-null form is a handle.)
            let strict =
                !seed[key].is_null() && json_type(&value) != json_type(&seed[key]) && !nullable;
            out.push((
                with(&|p| {
                    p.insert(key.clone(), value.clone());
                }),
                strict,
            ));
        }
        // Nested DTOs (run, value, filters): the same treatment one level down.
        if let Some(inner) = seed[key].as_object() {
            for (inner_key, value) in inner
                .iter()
                .flat_map(|(k, _)| hostile(rng).into_iter().map(move |v| (k.clone(), v)))
            {
                let mut nested = inner.clone();
                nested.insert(inner_key, value);
                out.push((
                    with(&|p| {
                        p.insert(key.clone(), Value::Object(nested.clone()));
                    }),
                    false,
                ));
            }
            let mut extra = inner.clone();
            extra.insert("unexpected".into(), json!(1));
            out.push((
                with(&|p| {
                    p.insert(key.clone(), Value::Object(extra.clone()));
                }),
                true,
            ));
        }
    }
    // Random combinations: several fields replaced at once.
    let keys: Vec<&String> = seed.keys().collect();
    for _ in 0..120 {
        let mut payload = seed.clone();
        for _ in 0..=rng.below(3) {
            let pool = hostile(rng);
            payload.insert(
                keys[rng.below(keys.len())].clone(),
                pool[rng.below(pool.len())].clone(),
            );
        }
        out.push((Value::Object(payload), false));
    }
    out
}

#[test]
fn every_operation_rejects_mutated_payloads_with_typed_errors_and_never_panics() {
    let mut rng = Rng(0x5EED_1A7A_2026_1127);
    let operations = session().1.len();
    let (mut calls, mut strict) = (0usize, 0usize);
    for index in 0..operations {
        // A fresh live session per operation, so its handles are current.
        let (s, seeds) = session();
        let (operation, seed) = &seeds[index];
        for (payload, must_fail) in mutations(operation, seed.as_object().unwrap(), &mut rng) {
            let frame = s.op(operation, &payload);
            calls += 1;
            if must_fail {
                strict += 1;
                assert_eq!(frame["kind"], "error", "{operation} accepted {payload}");
                assert_eq!(
                    frame["error"]["category"], "protocol",
                    "{operation} {payload}: {frame}"
                );
            }
        }
        // The dispatcher is still usable: the gate was never poisoned.
        assert_eq!(
            s.op("resource_budget_state", &json!({"schemaVersion":1}))["kind"],
            "result"
        );
    }
    println!("IPC_PAYLOAD_FUZZ calls={calls} strict={strict}");
    assert!(calls > 5_000 && strict > 1_000, "{calls} {strict}");
}

#[test]
fn malformed_envelopes_and_raw_bytes_are_typed_errors_without_a_request_id() {
    let mut rng = Rng(0xF00D_2026_1127_0001);
    let (s, seeds) = session();
    let mut calls = 0usize;
    let mut reject = |raw: &[u8]| {
        let frame = s.call(raw);
        calls += 1;
        frame
    };
    // Random bytes, including invalid UTF-8 and control characters.
    for _ in 0..2_000 {
        let raw: Vec<u8> = (0..rng.below(300)).map(|_| rng.next() as u8).collect();
        let frame = reject(&raw);
        assert_eq!(frame["kind"], "error");
        assert!(frame["request_id"].is_null());
    }
    // Every prefix of a valid frame, then byte flips and insertions.
    let valid = frame("results_page", &seeds[19].1);
    for end in 0..valid.len() {
        assert_eq!(reject(&valid[..end])["kind"], "error");
    }
    for _ in 0..3_000 {
        let mut raw = valid.clone();
        for _ in 0..=rng.below(4) {
            let at = rng.below(raw.len());
            match rng.below(3) {
                0 => raw[at] = rng.next() as u8,
                1 => raw.insert(at, b"{[\"\\,:0e\x00"[rng.below(9)]),
                _ => {
                    raw.remove(at);
                }
            }
        }
        reject(&raw);
    }
    // Envelope fields of the wrong type or value; depth and size limits.
    let envelope = |change: &dyn Fn(&mut Map<String, Value>)| {
        let mut object: Map<String, Value> = serde_json::from_slice(&valid).unwrap();
        change(&mut object);
        serde_json::to_vec(&object).unwrap()
    };
    for key in [
        "schemaVersion",
        "request_id",
        "kind",
        "operation",
        "payload",
    ] {
        for value in hostile(&mut rng) {
            let raw = envelope(&|o| {
                o.insert(key.into(), value.clone());
            });
            let frame = reject(&raw);
            if frame["kind"] == "error" {
                assert!(frame["request_id"].is_null() || frame["request_id"] == "fuzz_1");
            }
        }
        let frame = reject(&envelope(&|o| {
            o.remove(key);
        }));
        assert_eq!(
            (frame["kind"].as_str(), frame["request_id"].is_null()),
            (Some("error"), true),
            "{key}"
        );
    }
    for operation in [
        "",
        "A",
        "results-page",
        "results_page ",
        "x".repeat(65).as_str(),
        "execute_sql",
        "__proto__",
    ] {
        let frame = reject(&envelope(&|o| {
            o.insert("operation".into(), json!(operation));
        }));
        assert!(
            matches!(
                frame["error"]["code"].as_str(),
                Some("IPC_INVALID_MESSAGE" | "IPC_UNKNOWN_OPERATION")
            ),
            "{frame}"
        );
    }
    let mut deep = String::from(
        "{\"schemaVersion\":1,\"request_id\":\"fuzz_1\",\"kind\":\"request\",\"operation\":\"app_info\",\"payload\":{\"schemaVersion\":1,\"x\":",
    );
    deep.push_str(&"[".repeat(40));
    deep.push_str(&"]".repeat(40));
    deep.push_str("}}");
    assert_eq!(
        reject(deep.as_bytes())["error"]["code"],
        "IPC_INVALID_MESSAGE"
    );
    let oversized = vec![b' '; ipc::MAX_BYTES + 1];
    assert_eq!(reject(&oversized)["error"]["code"], "IPC_PAYLOAD_TOO_LARGE");
    // A missing body (JSON instead of raw bytes in the Tauri invoke) is typed too.
    let none = || -> Result<Option<PathBuf>, ErrorCode> { Ok(None) };
    let reply = s
        .state
        .handle("main", &Url::parse(ORIGIN).unwrap(), None, &none);
    assert_eq!(typed(b"", &reply)["error"]["code"], "IPC_INVALID_MESSAGE");
    // Wrong window or origin: unauthorized before any parsing.
    for (label, origin) in [
        ("other", ORIGIN),
        ("main", "https://example.com/"),
        ("main", "http://tauri.localhost.evil/"),
    ] {
        let reply = s
            .state
            .handle(label, &Url::parse(origin).unwrap(), Some(&valid), &none);
        assert_eq!(typed(&valid, &reply)["error"]["code"], "IPC_UNAUTHORIZED");
    }
    // Still usable afterwards.
    assert_eq!(s.op("results_overview", &seeds[20].1)["kind"], "result");
    println!("IPC_ENVELOPE_FUZZ calls={calls}");
    assert!(calls > 5_000, "{calls}");
}

/// The oracle itself (R1): frames outside the IPC v1 reply contract are
/// refused, so a producer regression on them would fail the campaigns.
#[test]
fn the_reply_oracle_refuses_frames_outside_the_contract() {
    let error =
        |error: Value| json!({"schemaVersion":1,"request_id":null,"kind":"error","error":error});
    let good = error(json!({"schemaVersion":1,"category":"protocol","code":"IPC_INVALID_MESSAGE"}));
    typed(b"{}", &serde_json::to_vec(&good).unwrap());
    let result = json!({"schemaVersion":1,"request_id":"fuzz_1","kind":"result","payload":{"schemaVersion":1}});
    typed(b"\"fuzz_1\"", &serde_json::to_vec(&result).unwrap());
    let mut extra_envelope = good.clone();
    extra_envelope["extra"] = json!(1);
    let mut extra_result = result.clone();
    extra_result["extra"] = json!(1);
    for bad in [
        // Inner schemaVersion 2; missing and replaced by an extra key.
        error(json!({"schemaVersion":2,"category":"protocol","code":"IPC_INVALID_MESSAGE"})),
        error(json!({"extra":1,"category":"protocol","code":"IPC_INVALID_MESSAGE"})),
        // An unknown envelope key, on an error and on a result.
        extra_envelope,
        extra_result,
        // Wrong category for the code; unknown code; wrong outer version.
        error(json!({"schemaVersion":1,"category":"technical","code":"IPC_INVALID_MESSAGE"})),
        error(json!({"schemaVersion":1,"category":"protocol","code":"IPC_OTHER"})),
        json!({"schemaVersion":2,"request_id":null,"kind":"error","error":{"schemaVersion":1,"category":"protocol","code":"IPC_INVALID_MESSAGE"}}),
    ] {
        let bytes = serde_json::to_vec(&bad).unwrap();
        assert!(
            catch_unwind(|| typed(b"\"fuzz_1\"", &bytes)).is_err(),
            "accepted {bad}"
        );
    }
}

/// The names of the dispatcher's operation groups (`AppState::answer`), in
/// alphabetical order. A name in two groups stays twice.
fn dispatched() -> Vec<&'static str> {
    let (_, answer) = include_str!("../state.rs")
        .split_once("    fn answer(")
        .unwrap();
    let (answer, _) = answer.split_once("\n    }").unwrap(); // A Windows checkout has CRLF.
    let mut names: Vec<&str> = answer
        .split("matches!(")
        .skip(1)
        .filter_map(|group| {
            group
                .trim_start()
                .strip_prefix("request.operation.as_str(),")
        })
        .flat_map(|group| group.split_once(')').unwrap().0.split('|'))
        .map(|name| name.trim().trim_matches('"'))
        .collect();
    names.sort_unstable();
    names
}

/// T-UR-098, T-UR-165: the operations fuzzed are, name by name, the ones the
/// client can send and the ones the dispatcher answers. An operation left out,
/// seeded twice or removed fails here, whatever the total is.
#[test]
fn every_registered_operation_has_one_seed_the_dispatcher_knows() {
    let client = include_str!("../../../src/ipc.ts");
    let (_, list) = client.split_once("|| ![\"app_info\"").unwrap();
    let (list, _) = list.split_once("].includes(operation)").unwrap();
    let mut registered: Vec<&str> = list
        .split(',')
        .map(|name| name.trim().trim_matches('"'))
        .filter(|name| !name.is_empty())
        .chain(["app_info"])
        .collect();
    registered.sort_unstable();
    let (s, seeds) = session();
    let mut seeded: Vec<&str> = seeds.iter().map(|(operation, _)| *operation).collect();
    seeded.sort_unstable();
    assert_eq!(seeded, registered, "the client's registry");
    assert_eq!(seeded, dispatched(), "the dispatcher");
    for (operation, payload) in &seeds {
        let code = s.op(operation, payload)["error"]["code"].clone();
        assert!(
            code != "IPC_UNKNOWN_OPERATION" && code != "IPC_INVALID_MESSAGE",
            "{operation}: {code}"
        );
    }
}
