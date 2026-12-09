//! Historical run through the real `Configuration` (U-CAD-05): synthetic
//! history schema (owner O, target T, C1-like join) and the operational CAD
//! profile, on an archive the core created with the public synthetic key.
use super::*;
use crate::configuration::{Configuration, ConfigurationRequest};
use crate::history::{
    HistoryRequest,
    origins::OriginsRequest,
    preflight::{
        PreflightRequest,
        fixture::{Files, KEY_ID, Picks, files},
    },
};
use crate::jobs::JobRequest;
use std::{cell::RefCell, fs, path::Path};

mod history_schema {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../tests/support/history_schema.rs"
    ));
}

/// One instance with a one-schema external bundle, key and archive loaded.
struct Harness {
    _bundle: tempfile::TempDir,
    files: Files,
    config: Configuration,
    schema_ref: String,
    archive_ref: String,
    /// What the native input picker answers next.
    pick: RefCell<Option<PathBuf>>,
    /// Request IDs are unique, as the renderer's: a start never repeats one.
    calls: u32,
}

impl Harness {
    fn new(raw: &Value, flow: &str, version: &str) -> Self {
        let bundle = tempfile::tempdir().unwrap();
        let folder = bundle.path().join("schemas").join(flow).join(version);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("flow.json"), serde_json::to_vec(raw).unwrap()).unwrap();
        let references = bundle.path().join("reference-data");
        fs::create_dir(&references).unwrap();
        let mut config = Configuration::new(
            AnalysisBundle::from_selection(BundleSelection::External {
                schema_root: bundle.path().join("schemas"),
                reference_data_root: references,
            })
            .unwrap(),
        )
        .unwrap();
        let page: Value = serde_json::from_slice(
            &config
                .dispatch(ConfigurationRequest::Catalog { offset: 0 }, "c", &|| {
                    Ok(None)
                })
                .unwrap(),
        )
        .unwrap();
        let schema_ref = page["payload"]["entries"][0]["schema_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let files = files();
        let picks = Picks {
            key: Some(files.key.clone()),
            archive: Some(files.archive.clone()),
        };
        config
            .history_preflight(
                PreflightRequest::ChooseKey {
                    key_id: KEY_ID.into(),
                },
                "k",
                &picks,
            )
            .unwrap();
        let archive: Value = serde_json::from_slice(
            &config
                .history_preflight(PreflightRequest::ChooseArchive, "a", &picks)
                .unwrap(),
        )
        .unwrap();
        let archive_ref = archive["payload"]["archive"]["archive_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        Self {
            _bundle: bundle,
            files,
            config,
            schema_ref,
            archive_ref,
            pick: RefCell::new(None),
            calls: 0,
        }
    }
    fn synthetic() -> Self {
        Self::new(&history_schema::raw(), "HISTORY-SYNTHETIC", "v1")
    }

    fn run(&mut self, operation: &str, payload: Value) -> Result<Value, ErrorCode> {
        let request = RunRequest::decode(operation, payload.as_object().unwrap())?;
        let pick = self.pick.borrow().clone();
        self.calls += 1;
        let id = format!("r{}", self.calls);
        let bytes = self
            .config
            .history_run(request, &id, &|| Ok(pick.clone()))?;
        Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
    }
    fn traces(&mut self) -> Value {
        let schema_ref = self.schema_ref.clone();
        self.run(
            "history_run_traces",
            json!({"schemaVersion":1,"schema_ref":schema_ref}),
        )
        .unwrap()
    }
    /// Writes `data` and picks it for `trace` through the native picker.
    fn choose(&mut self, trace: &str, data: &[u8]) -> Result<Value, ErrorCode> {
        let path = self.files.dir.path().join(format!("{trace}.dat"));
        fs::write(&path, data).unwrap();
        self.choose_path(trace, Some(path))
    }
    fn choose_path(&mut self, trace: &str, path: Option<PathBuf>) -> Result<Value, ErrorCode> {
        *self.pick.borrow_mut() = path;
        let schema_ref = self.schema_ref.clone();
        self.run(
            "history_input_choose",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"trace_id":trace}),
        )
    }
    fn start_with(&mut self, unit: &str, policy: &str) -> Result<Value, ErrorCode> {
        let (schema_ref, archive_ref) = (self.schema_ref.clone(), self.archive_ref.clone());
        let value = |id: &str, kind: &str, text: &str| {
            json!({"schemaVersion":1,"parameter_id":id,
                "value":{"schemaVersion":1,"kind":kind,"text":text}})
        };
        self.run(
            "history_run_start",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"archive_ref":archive_ref,
                "submission_id":"T1","reference_policy":policy,
                "values":[value("sending_ulss","text",unit),value("year","integer","2026"),
                    value("quarter","integer","1")]}),
        )
    }
    fn start(&mut self) -> Result<Value, ErrorCode> {
        self.start_with("501", "continue_with_available_evidence")
    }
    fn state(&mut self) -> Value {
        self.run("history_run_state", json!({"schemaVersion":1}))
            .unwrap()
    }
    /// Polls until the run reaches `phase` (the worker is a real thread).
    fn wait(&mut self, phase: &str) -> Value {
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            let state = self.state();
            if state["phase"] == phase {
                return state;
            }
            assert!(std::time::Instant::now() < deadline, "{state}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    /// The job of the run once terminal, then acknowledged for the next.
    fn terminal(&mut self) -> Value {
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            let bytes = self
                .config
                .job(JobRequest::State { run: None }, "j")
                .unwrap();
            let state = serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone();
            if state["state"] == "terminal" {
                let run = jobs::RunRef::decode(&state["run"]).unwrap();
                self.config
                    .job(JobRequest::Acknowledge { run }, "ack")
                    .unwrap();
                return state;
            }
            assert!(std::time::Instant::now() < deadline, "{state}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    fn candidate(&mut self, request: HistoryRequest) -> Result<Value, ErrorCode> {
        let bytes = self.config.history(request, "h")?;
        Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
    }
    fn origins(&mut self, request: OriginsRequest) -> Value {
        let bytes = self
            .config
            .history_origins(request, "o", &|| Ok(None))
            .unwrap();
        serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone()
    }
    fn omissions(&mut self) -> Value {
        let archive_ref = self.archive_ref.clone();
        self.origins(OriginsRequest::Omissions { archive_ref })
    }
    /// The archive's generation as the core preflight reads it now.
    fn base_generation(&mut self) -> Value {
        let picks = Picks {
            key: None,
            archive: None,
        };
        let value = |kind: &str, text: &str| json!({"schemaVersion":1,"kind":kind,"text":text});
        let values = BTreeMap::from([
            (
                "sending_ulss".into(),
                parameter_value(&value("text", "501")).unwrap(),
            ),
            (
                "year".into(),
                parameter_value(&value("integer", "2026")).unwrap(),
            ),
            (
                "quarter".into(),
                parameter_value(&value("integer", "1")).unwrap(),
            ),
        ]);
        let bytes = self
            .config
            .history_preflight(
                PreflightRequest::Namespace {
                    schema_ref: self.schema_ref.clone(),
                    archive_ref: self.archive_ref.clone(),
                    submission_id: "T1".into(),
                    values,
                },
                "n",
                &picks,
            )
            .unwrap();
        serde_json::from_slice::<Value>(&bytes).unwrap()["payload"]["preflight"]["base_generation"]
            .clone()
    }
    /// No path of the fixture folder in a reply.
    fn no_path(&self, reply: &Value) {
        assert!(
            !reply
                .to_string()
                .contains(self.files.dir.path().to_str().unwrap()),
            "{reply}"
        );
    }
}

/// An initial for E01 in T: the owner's C1 join is satisfied.
const INITIAL: &[u8] = b"E01011A\n";

#[test]
fn decode_accepts_only_exact_versioned_dtos() {
    let decode = |operation: &str, payload: Value| {
        RunRequest::decode(operation, payload.as_object().unwrap()).err()
    };
    let start = |policy: Value, values: Value| {
        json!({"schemaVersion":1,"schema_ref":"s_schema_0","archive_ref":"5".repeat(32),
            "submission_id":"T1","values":values,"reference_policy":policy})
    };
    let year = json!({"schemaVersion":1,"parameter_id":"year",
        "value":{"schemaVersion":1,"kind":"integer","text":"2026"}});
    assert_eq!(
        decode("history_run_start", start(json!("strict"), json!([year]))),
        None
    );
    for (policy, values) in [
        (json!("Strict"), json!([year])),
        (json!(null), json!([year])),
        (json!("strict"), json!([year, year])),
        (json!("strict"), json!("year")),
        (json!("strict"), json!(vec![year.clone(); 33])),
    ] {
        assert_eq!(
            decode("history_run_start", start(policy, values)),
            Some(ErrorCode::InvalidMessage)
        );
    }
    let mut extra = start(json!("strict"), json!([]));
    extra["path"] = json!("/tmp/x");
    assert_eq!(
        decode("history_run_start", extra),
        Some(ErrorCode::InvalidMessage)
    );
    for (operation, payload) in [
        ("history_run_state", json!({"schemaVersion":1,"run":null})),
        ("history_run_traces", json!({"schemaVersion":1})),
        (
            "history_input_choose",
            json!({"schemaVersion":1,"schema_ref":"s_schema_0","trace_id":""}),
        ),
        (
            "history_input_choose",
            json!({"schemaVersion":1,"schema_ref":"s_schema_0","trace_id":"T","path":"/x"}),
        ),
    ] {
        assert_eq!(decode(operation, payload), Some(ErrorCode::InvalidMessage));
    }
    assert_eq!(
        decode("history_run_state", json!({"schemaVersion":2})),
        Some(ErrorCode::UnsupportedVersion)
    );
    assert_eq!(
        decode("history_approve", json!({"schemaVersion":1})),
        Some(ErrorCode::UnknownOperation)
    );
}

#[test]
fn traces_and_inputs_come_from_the_profile_and_the_native_picker() {
    let mut h = Harness::synthetic();
    let schema_ref = h.schema_ref.clone();
    assert_eq!(
        h.traces(),
        json!({"schemaVersion":1,"schema_ref":schema_ref,"rejection":null,"traces":[
            {"schemaVersion":1,"trace_id":"O","input":null},
            {"schemaVersion":1,"trace_id":"T","input":null}]})
    );
    let chosen = h.choose("O", b"E01\n").unwrap();
    assert_eq!(chosen["disposition"], "selected");
    assert_eq!(chosen["input"]["file_size"], "4");
    assert_eq!(chosen["input"]["lf"], "1");
    h.no_path(&chosen);
    assert_eq!(h.traces()["traces"][0]["input"]["file_size"], "4");
    // Annulla keeps the earlier choice.
    let cancelled = h.choose_path("O", None).unwrap();
    assert_eq!(cancelled["disposition"], "cancelled");
    assert_eq!(cancelled["input"], Value::Null);
    assert_eq!(h.traces()["traces"][0]["input"]["file_size"], "4");
    // A trace the profile does not declare, an unknown schema.
    assert_eq!(h.choose("X", b"E01\n").err(), Some(ErrorCode::StaleContext));
    assert_eq!(
        h.run(
            "history_run_traces",
            json!({"schemaVersion":1,"schema_ref":"other_schema_0"})
        )
        .err(),
        Some(ErrorCode::StaleContext)
    );
    // U-CAD-03: the loaded key is never an input, through no alias.
    let key = h.files.key.clone();
    assert_eq!(
        h.choose_path("T", Some(key.clone())).err(),
        Some(ErrorCode::InvalidState)
    );
    #[cfg(unix)]
    {
        let link = h.files.dir.path().join("key-link");
        std::os::unix::fs::symlink(&key, &link).unwrap();
        assert_eq!(
            h.choose_path("T", Some(link)).err(),
            Some(ErrorCode::InvalidState)
        );
    }
    assert_eq!(h.traces()["traces"][1]["input"], Value::Null);
}

#[test]
fn an_ordinary_schema_has_no_historical_run() {
    mod full_schema {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../tests/support/full_schema.rs"
        ));
    }
    let mut raw = full_schema::raw();
    raw["schema_version"] = json!("v1");
    let flow = raw["flow_id"].as_str().unwrap().to_owned();
    let mut h = Harness::new(&raw, &flow, "v1");
    let schema_ref = h.schema_ref.clone();
    assert_eq!(
        h.traces(),
        json!({"schemaVersion":1,"schema_ref":schema_ref,"traces":null,"rejection":"not_historical"})
    );
    assert_eq!(h.choose("T", b"x\n").err(), Some(ErrorCode::InvalidState));
    assert_eq!(h.start().err(), Some(ErrorCode::InvalidState));
}

#[test]
fn absent_traces_ask_proceed_first_and_the_consented_run_stays_partial() {
    let mut h = Harness::synthetic();
    // Nothing chosen: no run at all.
    assert_eq!(h.start().err(), Some(ErrorCode::InvalidState));
    h.choose("O", b"E01\n").unwrap();
    assert_eq!(
        h.start().unwrap(),
        json!({"schemaVersion":1,"run":null,"rejection":"consent_required"})
    );
    // The absent traces Rust computed are open for PROCEED; no job ran.
    let omissions = h.omissions();
    assert_eq!(omissions["omission"]["traces"], json!(["T"]));
    assert_eq!(h.state()["run"], Value::Null);
    let omission_ref = omissions["omission"]["omission_ref"]
        .as_str()
        .unwrap()
        .to_owned();
    let archive_ref = h.archive_ref.clone();
    h.origins(OriginsRequest::Consent {
        archive_ref,
        omission_ref,
        confirmation: "PROCEED".into(),
    });
    let started = h.start().unwrap();
    assert_eq!(started["rejection"], Value::Null);
    let state = h.wait("finished");
    assert_eq!(state["run"], started["run"]);
    let outcome = &state["outcome"];
    // PROCEED never makes Complete, never a candidate.
    assert_eq!(outcome["approvable"], false);
    assert_eq!(outcome["completeness"], "partial");
    assert_eq!(outcome["candidate"], Value::Null);
    assert_eq!(
        outcome["traces"],
        json!([{"schemaVersion":1,"trace_id":"O","presence":"present","records":"1"},
            {"schemaVersion":1,"trace_id":"T","presence":"absent","records":null}])
    );
    assert_eq!(state["decision"], Value::Null);
    h.no_path(&state);
    assert_eq!(
        h.candidate(HistoryRequest::State { candidate: None })
            .unwrap()["candidate"],
        Value::Null
    );
    let job = h.terminal();
    assert_eq!(job["outcome"]["kind"], "validation");
    assert_eq!(job["outcome"]["report_available"], true);
    // The consent survives the run of the same scope.
    assert_eq!(h.omissions()["omission"]["consent"], true);
    assert_eq!(h.base_generation(), Value::Null);
}

#[test]
fn a_missing_origin_is_listed_by_the_run_and_never_approvable() {
    let mut h = Harness::synthetic();
    h.choose("O", b"E01\n").unwrap();
    // T holds E01 but no initial (kind 2): C1 is Unknown.
    h.choose("T", b"E01012A\n").unwrap();
    h.start().unwrap();
    let state = h.wait("finished");
    let outcome = &state["outcome"];
    assert_eq!(outcome["approvable"], false);
    assert_eq!(outcome["missing_origins"], "1");
    assert_eq!(outcome["candidate"], Value::Null);
    h.terminal();
    let archive_ref = h.archive_ref.clone();
    let page = h.origins(OriginsRequest::Page {
        archive_ref,
        offset: 0,
    });
    assert_eq!(
        page["period"],
        json!({"schemaVersion":1,"year":2026,"quarter":1})
    );
    assert_eq!(page["entries"].as_array().unwrap().len(), 1);
    assert_eq!(page["entries"][0]["trace_id"], "O");
    assert!(!page.to_string().contains("E01"), "{page}");
}

#[test]
fn an_admissible_candidate_is_shown_exactly_and_abandon_writes_nothing() {
    let mut h = Harness::synthetic();
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    let started = h.start().unwrap();
    let state = h.wait("awaiting_decision");
    let outcome = &state["outcome"];
    assert_eq!(outcome["approvable"], true, "{state}");
    assert_eq!(outcome["status"], "completed_valid");
    assert_eq!(outcome["completeness"], "complete");
    assert_eq!(outcome["non_definitive"], false);
    assert_eq!(outcome["candidate"]["state"], "validated");
    assert_eq!(outcome["candidate"]["audit"]["inserted"], "2");
    h.no_path(&state);
    // The candidate the slot shows is the worker's own review.
    let slot = h
        .candidate(HistoryRequest::State { candidate: None })
        .unwrap();
    assert_eq!(slot["state"], "awaiting_decision");
    assert_eq!(slot["review"]["base_generation"], Value::Null);
    assert_eq!(slot["review"]["candidate_revision"], "1");
    let confirmation = slot["review"]["confirmation"].as_str().unwrap().to_owned();
    assert!(confirmation.starts_with("APPROVE 1 "));
    // While the preview borrows the archive, key and archive stay.
    let picks = Picks {
        key: Some(h.files.key.clone()),
        archive: Some(h.files.archive.clone()),
    };
    for request in [
        PreflightRequest::ChooseKey {
            key_id: KEY_ID.into(),
        },
        PreflightRequest::ChooseArchive,
    ] {
        assert_eq!(
            h.config.history_preflight(request, "p", &picks).err(),
            Some(ErrorCode::Busy)
        );
    }
    assert_eq!(h.start().err(), Some(ErrorCode::Busy));
    // A wrong confirmation is refused; abandon ends the run.
    let candidate = crate::history::CandidateRef::decode(&slot["candidate"]).unwrap();
    assert_eq!(
        h.candidate(HistoryRequest::Decide {
            candidate: candidate.clone(),
            confirmation: "APPROVE 1 00".into(),
            decision: Decision::Abandon,
        })
        .err(),
        Some(ErrorCode::StaleContext)
    );
    h.candidate(HistoryRequest::Decide {
        candidate,
        confirmation,
        decision: Decision::Abandon,
    })
    .unwrap();
    let state = h.wait("finished");
    assert_eq!(state["run"], started["run"]);
    assert_eq!(state["decision"], "abandoned");
    let job = h.terminal();
    assert_eq!(job["outcome"]["status"], "completed_valid");
    assert_eq!(job["outcome"]["report_available"], true);
    // Nothing was written: the namespace is still new.
    assert_eq!(h.base_generation(), Value::Null);
}

#[test]
fn no_approval_before_u_cad_06_and_close_cancels_the_preview() {
    let mut h = Harness::synthetic();
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    h.start().unwrap();
    h.wait("awaiting_decision");
    let slot = h
        .candidate(HistoryRequest::State { candidate: None })
        .unwrap();
    h.candidate(HistoryRequest::Decide {
        candidate: crate::history::CandidateRef::decode(&slot["candidate"]).unwrap(),
        confirmation: slot["review"]["confirmation"].as_str().unwrap().into(),
        decision: Decision::Approve,
    })
    .unwrap();
    assert_eq!(h.wait("finished")["decision"], "approval_unavailable");
    h.terminal();
    assert_eq!(h.base_generation(), Value::Null);

    // App close while the candidate waits: the preview is cancelled.
    h.start().unwrap();
    h.wait("awaiting_decision");
    h.config.cancel_on_close();
    assert_eq!(h.wait("finished")["decision"], "cancelled");
    h.terminal();
    assert_eq!(h.base_generation(), Value::Null);
}

#[test]
fn start_binds_like_the_preflight_and_refuses_other_archives() {
    let mut h = Harness::synthetic();
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    assert_eq!(
        h.start_with("599", "strict").unwrap(),
        json!({"schemaVersion":1,"run":null,"rejection":"invalid_binding"})
    );
    assert_eq!(h.state()["run"], Value::Null);
    h.archive_ref = "f".repeat(32);
    assert_eq!(h.start().err(), Some(ErrorCode::StaleContext));
}

/// The operator's reference policy reaches the core: the CAD profile's
/// datasets are absent from this bundle. Strict stops the run; the other
/// policy evaluates with partial evidence, never a candidate.
#[test]
fn the_reference_policy_is_the_operators_choice() {
    let raw: Value = serde_json::from_slice(
        &fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../../schemas/operational/CAD/2024-06.runtime-candidate.1/flow.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let mut h = Harness::new(&raw, "CAD", "2024-06.runtime-candidate.1");
    let traces: Vec<String> = h.traces()["traces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["trace_id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(traces, ["A", "B1", "B2", "C", "D"]);
    for trace in &traces {
        h.choose(trace, b"X\n").unwrap();
    }
    h.start_with("501", "strict").unwrap();
    h.wait("finished");
    assert_eq!(h.terminal()["outcome"]["kind"], "technical_failure");
    h.start_with("501", "continue_with_available_evidence")
        .unwrap();
    let state = h.wait("finished");
    assert_eq!(state["outcome"]["approvable"], false, "{state}");
    assert_eq!(state["outcome"]["reference_completeness"], "partial");
    assert_eq!(h.terminal()["outcome"]["kind"], "validation");
}

#[test]
fn a_historical_input_is_never_loaded_as_key() {
    let mut h = Harness::synthetic();
    h.choose("T", INITIAL).unwrap();
    let input = h.files.dir.path().join("T.dat");
    // U-CAD-03 in the other direction: a file the run may read as data is
    // refused as key, and the key and archive already loaded are dropped.
    let picks = Picks {
        key: Some(input),
        archive: None,
    };
    let answer: Value = serde_json::from_slice(
        &h.config
            .history_preflight(
                PreflightRequest::ChooseKey {
                    key_id: KEY_ID.into(),
                },
                "k2",
                &picks,
            )
            .unwrap(),
    )
    .unwrap();
    assert_eq!(answer["payload"]["rejection"], "key_is_input");
    assert_eq!(answer["payload"]["key"], Value::Null);
    assert_eq!(answer["payload"]["archive"], Value::Null);
}
