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
use std::{cell::RefCell, collections::VecDeque, fs, path::Path, rc::Rc};

mod history_schema {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../tests/support/history_schema.rs"
    ));
}

/// One instance with a one-schema external bundle, key and archive loaded.
struct Harness {
    _bundle: tempfile::TempDir,
    /// Key and archive, shared by instances of the same test (`sharing`).
    files: Rc<Files>,
    /// Submission ID of the starts of this instance.
    submission: &'static str,
    /// Quarter of the starts: one approved submission per period (U-CAD-07).
    quarter: &'static str,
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
        Self::on(raw, flow, version, Rc::new(files()))
    }
    /// A second instance on the same key and archive, with its own
    /// submission ID: both see the namespace at the same generation.
    fn sharing(other: &Self, submission: &'static str) -> Self {
        Self {
            submission,
            ..Self::on(
                &history_schema::raw(),
                "HISTORY-SYNTHETIC",
                "v1",
                other.files.clone(),
            )
        }
    }
    fn on(raw: &Value, flow: &str, version: &str, files: Rc<Files>) -> Self {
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
        // The merged catalog also lists the embedded flows (M-FLUSSI-02).
        let schema_ref = page["payload"]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["flow_id"] == flow && e["schema_version"] == version)
            .unwrap()["schema_ref"]
            .as_str()
            .unwrap()
            .to_owned();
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
            submission: "T1",
            quarter: "1",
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
    /// The same instance with a D09 budget file of `bytes` per measure.
    fn with_budget(self, bytes: u64) -> (Self, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(crate::budget::FILE_NAME),
            format!(
                r#"{{"version":1,"measurement_source":"synthetic test oracle","input_bytes":{bytes},"reference_bytes":{bytes}}}"#
            ),
        )
        .unwrap();
        let config = self
            .config
            .with_budget_directory(Some(dir.path().to_owned()));
        (Self { config, ..self }, dir)
    }
    fn job(&mut self, request: JobRequest) -> Result<Value, ErrorCode> {
        let bytes = self.config.job(request, "j")?;
        Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
    }
    /// Starts and returns the run reference.
    fn start_run(&mut self) -> jobs::RunRef {
        jobs::RunRef::decode(&self.start().unwrap()["run"]).unwrap()
    }
    /// The D09 warning of `run`; the worker waits there, before `Work`.
    fn warned(&mut self, run: &jobs::RunRef) -> Value {
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            let gate = self.job(JobRequest::Budget { run: run.clone() }).unwrap();
            if gate["state"] == "confirmation_required" {
                return gate;
            }
            assert!(std::time::Instant::now() < deadline, "{gate}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    fn decide_budget(&mut self, run: &jobs::RunRef, warned: &Value, proceed: bool) {
        let handle = warned["confirmation_ref"].as_str().unwrap().to_owned();
        self.job(JobRequest::Decide {
            run: run.clone(),
            handle,
            proceed,
        })
        .unwrap();
    }
    /// Abandons the candidate the slot shows.
    fn abandon(&mut self) {
        let slot = self
            .candidate(HistoryRequest::State { candidate: None })
            .unwrap();
        let candidate = crate::history::CandidateRef::decode(&slot["candidate"]).unwrap();
        let confirmation = slot["review"]["confirmation"].as_str().unwrap().to_owned();
        self.candidate(HistoryRequest::Decide {
            candidate,
            confirmation,
            decision: Decision::Abandon,
        })
        .unwrap();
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
        let (submission, quarter) = (self.submission, self.quarter);
        let value = |id: &str, kind: &str, text: &str| {
            json!({"schemaVersion":1,"parameter_id":id,
                "value":{"schemaVersion":1,"kind":kind,"text":text}})
        };
        self.run(
            "history_run_start",
            json!({"schemaVersion":1,"schema_ref":schema_ref,"archive_ref":archive_ref,
                "submission_id":submission,"reference_policy":policy,
                "values":[value("sending_ulss","text",unit),value("year","integer","2026"),
                    value("quarter","integer",quarter)]}),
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
        let bytes = self.config.history(request, "h", &|| Ok(None))?;
        Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
    }
    /// `history_candidate_approve` on the candidate the slot shows, with
    /// these native answers.
    fn approve(&mut self, answers: &Answers) -> Result<Value, ErrorCode> {
        let slot = self.candidate(HistoryRequest::State { candidate: None })?;
        let request = HistoryRequest::Approve {
            candidate: crate::history::CandidateRef::decode(&slot["candidate"]).unwrap(),
            confirmation: slot["review"]["confirmation"].as_str().unwrap().into(),
            format: ExportFormat::Jsonl,
        };
        let bytes = self.config.history(request, "a", answers)?;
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

/// Native answers of an approval: confirmations in the order asked, the
/// save dialog's path, and an action run when the overwrite question comes.
#[derive(Default)]
struct Answers {
    confirms: RefCell<VecDeque<bool>>,
    asked: RefCell<Vec<String>>,
    save: Option<PathBuf>,
    at_overwrite: RefCell<Option<Box<dyn FnOnce()>>>,
}
impl Answers {
    fn new(confirms: &[bool], save: Option<PathBuf>) -> Self {
        Self {
            confirms: RefCell::new(confirms.iter().copied().collect()),
            save,
            ..Self::default()
        }
    }
}
impl crate::exports::ExportDialogs for Answers {
    fn save(&self, extension: &str) -> Result<Option<PathBuf>, ErrorCode> {
        assert_eq!(extension, "jsonl");
        Ok(self.save.clone())
    }
    fn confirm(&self, title: &str, _: &str) -> Result<bool, ErrorCode> {
        self.asked.borrow_mut().push(title.to_owned());
        if title.starts_with("Sostituire")
            && let Some(action) = self.at_overwrite.borrow_mut().take()
        {
            action();
        }
        Ok(self.confirms.borrow_mut().pop_front().unwrap_or(false))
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
    // No run: every field of the state is null, `approval` included, as
    // the contract and the renderer's decoder require (U-CAD-08: without
    // it the Storico section failed to load on a fresh start).
    assert_eq!(
        h.state(),
        json!({"schemaVersion":1,"run":null,"archive_ref":null,"phase":null,"rejection":null,
            "outcome":null,"decision":null,"approval":null,"terminal":null})
    );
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
fn an_approval_without_its_native_plan_and_app_close_write_nothing() {
    let mut h = Harness::synthetic();
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    h.start().unwrap();
    h.wait("awaiting_decision");
    let slot = h
        .candidate(HistoryRequest::State { candidate: None })
        .unwrap();
    // The IPC never decodes an approval through `decide`; an `Approve` that
    // reaches the worker without the plan of `history_candidate_approve`
    // fails closed.
    h.candidate(HistoryRequest::Decide {
        candidate: crate::history::CandidateRef::decode(&slot["candidate"]).unwrap(),
        confirmation: slot["review"]["confirmation"].as_str().unwrap().into(),
        decision: Decision::Approve,
    })
    .unwrap();
    assert_eq!(h.wait("finished")["terminal"]["kind"], "technical_failure");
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
    h.start_with("501", "continue_with_available_evidence")
        .unwrap();
    let state = h.wait("finished");
    assert_eq!(state["outcome"]["approvable"], false, "{state}");
    assert_eq!(state["outcome"]["reference_completeness"], "partial");
    assert_eq!(state["terminal"]["kind"], "validation");
    let job = h.terminal();
    assert_eq!(job["outcome"]["kind"], "validation");
    let previous = h.config.published_run().unwrap();
    // R1-03: Strict without the evidence is a technical failure the run
    // state carries (no outcome, no candidate), and the earlier report stays.
    h.start_with("501", "strict").unwrap();
    let state = h.wait("finished");
    assert_eq!(state["terminal"]["kind"], "technical_failure", "{state}");
    assert_eq!(state["terminal"]["error"]["code"], "IPC_TECHNICAL_FAILURE");
    assert_eq!(state["outcome"], Value::Null);
    assert_eq!(state["decision"], Value::Null);
    assert_eq!(h.terminal()["outcome"]["kind"], "technical_failure");
    assert_eq!(h.config.published_run(), Some(previous));
    // Acknowledged and replaced, the terminal the state showed is kept.
    assert_eq!(h.state()["terminal"]["kind"], "technical_failure");
}

#[test]
fn a_cancel_before_the_historical_body_ends_the_run() {
    // R1-01: the D09 warning holds the worker before `Work`, so a cancel in
    // that window is deterministic; the job ends without the historical body.
    let (mut h, _budget) = Harness::synthetic().with_budget(1);
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    let run = h.start_run();
    h.warned(&run);
    assert_eq!(h.state()["phase"], "running");
    h.job(JobRequest::Cancel { run: run.clone() }).unwrap();
    let state = h.wait("finished");
    assert_eq!(state["terminal"]["kind"], "not_started", "{state}");
    assert_eq!(state["outcome"], Value::Null);
    assert_eq!(state["decision"], Value::Null);
    // The job is closed: the archive can change again, and after the
    // acknowledgement a new run starts.
    let picks = Picks {
        key: None,
        archive: Some(h.files.archive.clone()),
    };
    let archive: Value = serde_json::from_slice(
        &h.config
            .history_preflight(PreflightRequest::ChooseArchive, "a2", &picks)
            .unwrap(),
    )
    .unwrap();
    h.archive_ref = archive["payload"]["archive"]["archive_ref"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(h.terminal()["outcome"]["kind"], "not_started");
    let again = h.start_run();
    assert_ne!(again, run);
    let state = h.state();
    assert_eq!(state["phase"], "running");
    assert_eq!(state["terminal"], Value::Null);
}

/// T-UR-100: a cancel accepted after the evaluation, while the audit of the
/// candidate is written, ends as a cancelled validation and never as a run
/// that did not start.
#[test]
fn a_cancel_after_the_evaluation_is_not_a_run_never_started() {
    use lintra::{ProgressEvent, ValidationPhase};
    let mut h = Harness::synthetic();
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    let (reached, wait) = std::sync::mpsc::channel();
    let (release, held) = std::sync::mpsc::channel::<()>();
    let ends = std::sync::Mutex::new(Some((reached, held)));
    // The last event comes from the worker's thread, which writes the audit.
    h.config
        .jobs_mut()
        .set_probe(std::sync::Arc::new(move |event| {
            if *event == ProgressEvent::PhaseStarted(ValidationPhase::FinalizingReport)
                && let Some((reached, held)) = ends.lock().unwrap().take()
            {
                crate::history::approval::AT_DIFF.set(Some(Box::new(move || {
                    reached.send(()).unwrap();
                    let _ = held.recv();
                })));
            }
        }));
    let run = h.start_run();
    wait.recv_timeout(Duration::from_secs(30)).unwrap();
    let progress = h.job(JobRequest::Progress { run: run.clone() }).unwrap();
    assert_eq!(progress["phase"], "finalizing_report");
    let cancel = h.job(JobRequest::Cancel { run }).unwrap();
    assert_eq!(cancel["disposition"], "requested");
    release.send(()).unwrap();
    let state = h.wait("finished");
    assert_eq!(
        state["terminal"],
        json!({"schemaVersion":1,"kind":"validation","status":"cancelled",
            "completeness":"partial","truncated":false,"report_available":false})
    );
    // The core returned no summary: no outcome is made up, no candidate.
    assert_eq!(state["outcome"], Value::Null);
    assert_eq!(state["decision"], Value::Null);
    assert_eq!(h.terminal()["outcome"], state["terminal"]);
    assert_eq!(h.config.published_run(), None);
    // The archive was not written: the same submission starts again.
    h.start_run();
    let state = h.wait("awaiting_decision");
    assert_eq!(state["outcome"]["approvable"], true, "{state}");
    h.abandon();
    h.wait("finished");
}

#[test]
fn the_soft_budget_gates_the_historical_run() {
    // R1-02: D09 on the historical path, with the inputs of the request.
    let (mut h, budget) = Harness::synthetic().with_budget(1);
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    // Over budget: warned before any evaluation; it runs only on the choice.
    let run = h.start_run();
    let warned = h.warned(&run);
    assert_eq!(warned["audit"]["input_bytes"], "12");
    assert_eq!(warned["audit"]["input_budget_exceeded"], true);
    assert_eq!(h.state()["outcome"], Value::Null);
    h.decide_budget(&run, &warned, true);
    let state = h.wait("awaiting_decision");
    assert_eq!(state["outcome"]["approvable"], true, "{state}");
    assert_eq!(
        h.job(JobRequest::Budget { run: run.clone() }).unwrap()["state"],
        "proceeded"
    );
    h.abandon();
    h.wait("finished");
    h.terminal();
    // Declined: nothing is evaluated and the run ends not started.
    let run = h.start_run();
    let warned = h.warned(&run);
    h.decide_budget(&run, &warned, false);
    let state = h.wait("finished");
    assert_eq!(state["terminal"]["kind"], "not_started", "{state}");
    assert_eq!(state["outcome"], Value::Null);
    h.terminal();
    // An input replaced after the confirmation is refused before reading.
    let run = h.start_run();
    let warned = h.warned(&run);
    fs::write(h.files.dir.path().join("T.dat"), b"E01011B\n").unwrap();
    h.decide_budget(&run, &warned, true);
    let state = h.wait("finished");
    assert_eq!(state["terminal"]["kind"], "technical_failure", "{state}");
    assert_eq!(state["outcome"], Value::Null);
    h.terminal();
    // An invalid budget file blocks the start: no run, no silent skip.
    fs::write(budget.path().join(crate::budget::FILE_NAME), b"{").unwrap();
    assert_eq!(h.start().err(), Some(ErrorCode::InvalidState));
    assert_eq!(
        h.job(JobRequest::State { run: None }).unwrap()["state"],
        "terminal"
    );
    // Nothing was written by any of these runs.
    assert_eq!(h.base_generation(), Value::Null);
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

/// A folder for approval files beside the archive, never inside it.
fn out(h: &Harness, name: &str) -> PathBuf {
    let dir = h.files.dir.path().join(name);
    fs::create_dir(&dir).unwrap();
    dir
}

/// U-CAD-06 acceptance: a verified candidate is approved. The four files
/// are published before the commit, the commit is the reviewed candidate,
/// and a repeat of the same submission is a replay, not a new commit.
#[test]
fn an_approval_publishes_the_four_files_then_commits_the_reviewed_candidate() {
    let mut h = Harness::synthetic();
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    h.start().unwrap();
    let awaiting = h.wait("awaiting_decision");
    let inserted = awaiting["outcome"]["candidate"]["audit"]["inserted"].clone();
    let dir = out(&h, "out");
    let report = dir.join("report.jsonl");
    let answers = Answers::new(&[true], Some(report.clone()));
    let reply = h.approve(&answers).unwrap();
    assert_eq!(reply["disposition"], "requested");
    assert_eq!(reply["candidate"]["state"], "approve_requested");
    // Local destination: only the approval itself is asked.
    assert_eq!(*answers.asked.borrow(), ["Approvare il candidato?"]);
    let state = h.wait("finished");
    assert_eq!(state["decision"], "approved", "{state}");
    assert_eq!(state["terminal"]["kind"], "validation");
    let approval = &state["approval"];
    assert_eq!(approval["outcome"], "committed");
    assert_eq!(approval["revision"], "1");
    assert_eq!(approval["resolution"], Value::Null);
    assert_eq!(
        approval["files"]["published_roles"],
        json!(["report", "summary", "audit", "audit_summary"])
    );
    assert_eq!(approval["files"]["destination"]["local_files"], "4");
    h.no_path(&state);
    // The files are the run's report and the core's audit.
    let lines = |path: &Path| -> Vec<Value> {
        fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    };
    let with = |suffix: &str| PathBuf::from(format!("{}{suffix}", report.display()));
    assert!(report.is_file());
    let summary: Value = serde_json::from_slice(&fs::read(with(".summary.json")).unwrap()).unwrap();
    assert_eq!(summary["result"], "VALID", "{summary}");
    assert_eq!(
        lines(&with(".audit.jsonl")).len().to_string(),
        inserted.as_str().unwrap()
    );
    let audit = &lines(&with(".audit-summary.json"))[0];
    assert_eq!(audit["phase"], "historical_preview");
    assert_eq!(
        audit["audit"]["counts"]["inserted"].to_string(),
        inserted.as_str().unwrap()
    );
    assert_eq!(h.terminal()["outcome"]["status"], "completed_valid");
    assert_eq!(h.base_generation(), "1");
    // The same submission ID again is a new source (its creation time
    // differs): the core's approved-immutable rejection, no new commit.
    h.start().unwrap();
    let again = h.wait("finished");
    assert_eq!(again["rejection"], "submission_already_approved", "{again}");
    assert_eq!(again["outcome"], Value::Null);
    assert_eq!(again["approval"], Value::Null);
    h.terminal();
    assert_eq!(h.base_generation(), "1");
}

/// Nothing is requested, written or committed unless the operator confirms,
/// picks a destination and that destination is allowed for all four files.
#[test]
fn an_approval_needs_both_native_choices_and_an_allowed_destination() {
    let mut h = Harness::synthetic();
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    h.start().unwrap();
    h.wait("awaiting_decision");
    let dir = out(&h, "out");
    let report = dir.join("report.jsonl");
    let declined = Answers::new(&[false], Some(report.clone()));
    assert_eq!(
        h.approve(&declined).unwrap()["disposition"],
        "native_confirmation_declined"
    );
    assert_eq!(*declined.asked.borrow(), ["Approvare il candidato?"]);
    let cancelled = Answers::new(&[true], None);
    assert_eq!(
        h.approve(&cancelled).unwrap()["disposition"],
        "native_selection_cancelled"
    );
    // Inside the archive folder, a wrong extension, or an audit file that
    // is not a regular file: refused before any consent.
    fs::create_dir(PathBuf::from(format!("{}.audit.jsonl", report.display()))).unwrap();
    for path in [
        h.files.archive.join("report.jsonl"),
        dir.join("report.txt"),
        report.clone(),
    ] {
        let answers = Answers::new(&[true, true, true], Some(path));
        let reply = h.approve(&answers).unwrap();
        assert_eq!(reply["disposition"], "destination_not_allowed");
        assert_eq!(reply["candidate"]["state"], "awaiting_decision");
        assert_eq!(*answers.asked.borrow(), ["Approvare il candidato?"]);
    }
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    assert_eq!(h.state()["phase"], "awaiting_decision");
    h.abandon();
    assert_eq!(h.wait("finished")["decision"], "abandoned");
    h.terminal();
    assert_eq!(h.base_generation(), Value::Null);
}

/// The callback publishes before the transaction: a failed publication
/// opens none. Overwrite is a separate native choice.
#[test]
fn a_failed_publication_opens_no_transaction() {
    let mut h = Harness::synthetic();
    h.choose("O", b"E01\n").unwrap();
    h.choose("T", INITIAL).unwrap();
    h.start().unwrap();
    h.wait("awaiting_decision");
    let dir = out(&h, "out");
    let report = dir.join("report.jsonl");
    fs::write(&report, b"older").unwrap();
    // The folder disappears after the choices, before the worker writes.
    let answers = Answers::new(&[true, true], Some(report));
    let gone = dir.clone();
    *answers.at_overwrite.borrow_mut() = Some(Box::new(move || fs::remove_dir_all(gone).unwrap()));
    assert_eq!(h.approve(&answers).unwrap()["disposition"], "requested");
    assert_eq!(
        *answers.asked.borrow(),
        ["Approvare il candidato?", "Sostituire i file esistenti?"]
    );
    let state = h.wait("finished");
    assert_eq!(state["decision"], "not_approved", "{state}");
    // As the CLI: no commit after an approval is a technical end (R1-03).
    assert_eq!(state["terminal"]["kind"], "technical_failure");
    assert_eq!(state["approval"]["outcome"], "publication_failed");
    assert_eq!(state["approval"]["files"]["published_roles"], json!([]));
    assert_eq!(state["approval"]["revision"], Value::Null);
    h.terminal();
    assert_eq!(h.base_generation(), Value::Null);
}

/// CAS: two instances review the same namespace at the same generation;
/// the second approval is a generation conflict and writes nothing. The
/// files its callback may have published are reported, never hidden.
#[test]
fn a_concurrent_commit_is_a_generation_conflict_and_the_archive_keeps_it() {
    let mut a = Harness::synthetic();
    let mut b = Harness::sharing(&a, "T2");
    for h in [&mut a, &mut b] {
        h.choose("O", b"E01\n").unwrap();
        h.choose("T", INITIAL).unwrap();
        h.start().unwrap();
        assert_eq!(h.wait("awaiting_decision")["outcome"]["approvable"], true);
    }
    let first = out(&b, "first").join("report.jsonl");
    b.approve(&Answers::new(&[true], Some(first))).unwrap();
    assert_eq!(b.wait("finished")["approval"]["outcome"], "committed");
    b.terminal();
    let second = out(&a, "second").join("report.jsonl");
    a.approve(&Answers::new(&[true], Some(second))).unwrap();
    let state = a.wait("finished");
    assert_eq!(state["decision"], "not_approved", "{state}");
    assert_eq!(state["terminal"]["kind"], "technical_failure");
    // The facts of the evaluation stay next to the technical end.
    assert_eq!(state["outcome"]["approvable"], true);
    assert_eq!(state["approval"]["outcome"], "generation_conflict");
    assert_eq!(state["approval"]["revision"], Value::Null);
    assert!(state["approval"]["files"]["published_roles"].is_array());
    a.terminal();
    // The archive holds the first approval only.
    assert_eq!(a.base_generation(), "1");
}

/// Every CAS outcome is reported as the core gives it. Only a read-only
/// reconciliation that finds the candidate not written reopens the
/// decision; nothing is retried here.
#[test]
fn settle_reports_cas_outcomes_without_retry_or_invented_rollback() {
    let unknown = || {
        Err(SessionApprovalError::Persistence(
            PersistenceError::CommitOutcomeUnknown {
                revision: SnapshotRevision::new(1),
            },
        ))
    };
    let never = || -> Result<CommitResolution, SessionApprovalError> {
        panic!("no reconciliation outside an ambiguous commit")
    };
    assert_eq!(
        settle(Err(SessionApprovalError::Cancelled), never),
        ("cancelled", None, None, Next::End("cancelled"))
    );
    assert_eq!(
        settle(
            Err(SessionApprovalError::Report(ReportError::PreviousFailure)),
            never
        ),
        ("publication_failed", None, None, Next::End("not_approved"))
    );
    assert_eq!(
        settle(Err(SessionApprovalError::InvalidBinding), never).0,
        "technical_failure"
    );
    assert_eq!(
        settle(unknown(), || Ok(CommitResolution::NotPublished)),
        (
            "commit_outcome_unknown",
            None,
            Some("not_published"),
            Next::Again
        )
    );
    assert_eq!(
        settle(unknown(), || Ok(CommitResolution::ConflictingSubmission)),
        (
            "commit_outcome_unknown",
            None,
            Some("conflicting_submission"),
            Next::End("outcome_unknown")
        )
    );
    assert_eq!(
        settle(unknown(), || Err(SessionApprovalError::InvalidState)),
        (
            "commit_outcome_unknown",
            None,
            Some("unavailable"),
            Next::End("outcome_unknown")
        )
    );
}

/// Codex U-CAD-06 R1-03: every settled approval ends its job as U-CAD-01 D-3
/// and the CLI say: technical unless committed (or cancelled), an uncertain
/// commit included, whatever the reconciliation found; only `not_published`
/// keeps the preview open for a new decision.
#[test]
fn an_uncertain_or_failed_approval_ends_the_job_technically() {
    for decision in ["not_approved", "outcome_unknown"] {
        assert_eq!(terminal(decision), Err(ErrorCode::TechnicalFailure));
    }
    for decision in ["approved", "abandoned", "cancelled"] {
        assert_eq!(terminal(decision), Ok(()));
    }
    let unknown = || {
        Err(SessionApprovalError::Persistence(
            PersistenceError::CommitOutcomeUnknown {
                revision: SnapshotRevision::new(1),
            },
        ))
    };
    for resolution in [
        Ok(CommitResolution::ConflictingSubmission),
        Err(SessionApprovalError::InvalidState),
    ] {
        let Next::End(decision) = settle(unknown(), || resolution).3 else {
            panic!("an unresolved commit never reopens the decision")
        };
        assert_eq!(terminal(decision), Err(ErrorCode::TechnicalFailure));
    }
}

/// Answers of the evidence picker and of the native origin confirmation,
/// with an action run while the confirmation is open.
struct Evidence(PathBuf, Box<dyn Fn()>);
impl crate::history::origins::EvidenceDialogs for Evidence {
    fn evidence_document(&self) -> Result<Option<PathBuf>, ErrorCode> {
        Ok(Some(self.0.clone()))
    }
    fn confirm_origin(&self, _: &str, _: &str) -> Result<bool, ErrorCode> {
        (self.1)();
        Ok(true)
    }
}

const EVIDENCE: &[u8] = b"Public synthetic origin evidence, no patient data.";

/// A run leaves an origin to attest; `document` (holding EVIDENCE) attests
/// it, `during` runs while the native confirmation is open; then a run with
/// the initial awaits a decision on its candidate.
fn attested_candidate(h: &mut Harness, document: &Path, during: Box<dyn Fn()>) {
    const DIGEST: &str = "0c5dc3d5700f4a8c7df921d75e45f5a68a4313553fd4f5925afc6e3fd9176f51";
    h.choose("O", b"E01\n").unwrap();
    // T holds E01 but no initial: the run leaves the origin to attest.
    h.choose("T", b"E01012A\n").unwrap();
    h.start().unwrap();
    assert_eq!(h.wait("finished")["outcome"]["missing_origins"], "1");
    h.terminal();
    let archive_ref = h.archive_ref.clone();
    let page = h.origins(OriginsRequest::Page {
        archive_ref: archive_ref.clone(),
        offset: 0,
    });
    fs::write(document, EVIDENCE).unwrap();
    let mut digest = [0u8; 32];
    for (i, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&DIGEST[2 * i..2 * i + 2], 16).unwrap();
    }
    let bytes = h
        .config
        .history_origins(
            OriginsRequest::Attest {
                archive_ref,
                origin_ref: page["entries"][0]["origin_ref"].as_str().unwrap().into(),
                year: 2025,
                quarter: 4,
                reference: "protocol-1".into(),
                responsible: "synthetic-reviewer".into(),
                evidence: lintra::Sha256Digest(digest),
            },
            "o",
            &Evidence(document.to_owned(), during),
        )
        .unwrap();
    let attested = serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone();
    assert_eq!(attested["outcome"], "attested", "{attested}");
    h.choose("T", INITIAL).unwrap();
    h.start().unwrap();
    h.wait("awaiting_decision");
}

/// Each path is refused as approval destination before any consent; the
/// attested bytes stay and, once abandoned, nothing was committed.
fn refused_then_abandoned(h: &mut Harness, paths: &[PathBuf], kept: &Path) {
    for path in paths {
        let answers = Answers::new(&[true, true, true], Some(path.clone()));
        let reply = h.approve(&answers).unwrap();
        assert_eq!(reply["disposition"], "destination_not_allowed", "{reply}");
        assert_eq!(*answers.asked.borrow(), ["Approvare il candidato?"]);
    }
    assert_eq!(fs::read(kept).unwrap(), EVIDENCE);
    h.abandon();
    assert_eq!(h.wait("finished")["decision"], "abandoned");
    h.terminal();
    assert_eq!(h.base_generation(), Value::Null);
}

/// Codex U-CAD-06 R1-01: a document read to attest an origin is never an
/// approval destination, by any name; refused before any consent, its bytes
/// stay and nothing is committed.
#[test]
fn an_attested_document_is_never_an_approval_destination() {
    let mut h = Harness::synthetic();
    let dir = out(&h, "out");
    let document = dir.join("attestation-evidence.jsonl");
    attested_candidate(&mut h, &document, Box::new(|| {}));
    // The document itself and an alias through a hard link.
    let alias = dir.join("alias.jsonl");
    fs::hard_link(&document, &alias).unwrap();
    refused_then_abandoned(&mut h, &[document.clone(), alias], &document);
}

/// Codex U-CAD-06 R2-01: the document is renamed and its path given to
/// another file while the native confirmation is open. The protection
/// follows the file that was read, not what the path names afterwards.
#[test]
fn the_protection_follows_the_read_document_not_its_later_path() {
    let mut h = Harness::synthetic();
    let dir = out(&h, "out");
    let document = dir.join("attestation-evidence.jsonl");
    let moved = dir.join("moved-evidence.jsonl");
    let (from, to) = (document.clone(), moved.clone());
    attested_candidate(
        &mut h,
        &document,
        Box::new(move || {
            fs::rename(&from, &to).unwrap();
            fs::write(&from, b"another file").unwrap();
        }),
    );
    let alias = dir.join("alias.jsonl");
    fs::hard_link(&moved, &alias).unwrap();
    refused_then_abandoned(&mut h, &[moved.clone(), alias], &moved);
}

// U-CAD-07: read-only consultation of the committed history, through the
// real `Configuration` on the archive the approvals above wrote.

/// Native answers of a read: the save dialog's path, every confirmation
/// accepted, and the key components typed in the key dialog.
#[derive(Default)]
struct Reader {
    save: Option<PathBuf>,
    key: Option<Vec<String>>,
    asked: RefCell<Vec<String>>,
}
impl crate::exports::ExportDialogs for Reader {
    fn save(&self, extension: &str) -> Result<Option<PathBuf>, ErrorCode> {
        assert_eq!(extension, "jsonl");
        Ok(self.save.clone())
    }
    fn confirm(&self, title: &str, _: &str) -> Result<bool, ErrorCode> {
        self.asked.borrow_mut().push(title.to_owned());
        Ok(true)
    }
}
impl crate::history::read::KeyDialog for Reader {
    fn record_key(
        &self,
        _: &str,
        fields: &[(String, usize)],
    ) -> Result<Option<Vec<String>>, ErrorCode> {
        self.asked.borrow_mut().extend(
            fields
                .iter()
                .map(|(label, width)| format!("{label}|{width}")),
        );
        Ok(self.key.clone())
    }
}

impl Harness {
    fn read(
        &mut self,
        operation: &str,
        payload: Value,
        dialogs: &Reader,
    ) -> Result<Value, ErrorCode> {
        let request =
            crate::history::read::ReadRequest::decode(operation, payload.as_object().unwrap())?;
        self.calls += 1;
        let id = format!("q{}", self.calls);
        let bytes = self.config.history_read(request, &id, dialogs)?;
        Ok(serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
    }
    /// The line of `unit`, with its namespace parameter only.
    fn line(&self, unit: &str) -> Value {
        json!({"schemaVersion":1,"schema_ref":self.schema_ref,"archive_ref":self.archive_ref,
            "values":[{"schemaVersion":1,"parameter_id":"sending_ulss",
                "value":{"schemaVersion":1,"kind":"text","text":unit}}]})
    }
    fn line_with(&self, unit: &str, extra: &[(&str, Value)]) -> Value {
        let mut line = self.line(unit);
        for (name, value) in extra {
            line[*name] = value.clone();
        }
        line
    }
    /// Polls the diff until it leaves `running`.
    fn diff_done(&mut self) -> Value {
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        loop {
            let state = self
                .read(
                    "history_read_diff_state",
                    json!({"schemaVersion":1}),
                    &Reader::default(),
                )
                .unwrap();
            if state["diff"]["phase"] != "running" {
                return state["diff"].clone();
            }
            assert!(std::time::Instant::now() < deadline, "{state}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    /// Runs and approves one submission with these inputs; returns the
    /// candidate's audit counts and the approval's audit rows file.
    fn commit(
        &mut self,
        (submission, quarter): (&'static str, &'static str),
        owner: &[u8],
        target: &[u8],
    ) -> (Value, PathBuf) {
        (self.submission, self.quarter) = (submission, quarter);
        self.choose("O", owner).unwrap();
        self.choose("T", target).unwrap();
        self.start().unwrap();
        let awaiting = self.wait("awaiting_decision");
        let dir = out(self, submission);
        let report = dir.join("report.jsonl");
        self.approve(&Answers::new(&[true], Some(report.clone())))
            .unwrap();
        let state = self.wait("finished");
        assert_eq!(state["approval"]["outcome"], "committed", "{state}");
        self.terminal();
        (
            awaiting["outcome"]["candidate"]["audit"].clone(),
            PathBuf::from(format!("{}.audit.jsonl", report.display())),
        )
    }
}

/// Two approvals T1 and T2 of the synthetic schema in namespace 501.
fn committed_history() -> (Harness, Value, PathBuf) {
    let mut h = Harness::synthetic();
    h.commit(("T1", "1"), b"E01\n", INITIAL);
    let (audit, rows) = h.commit(("T2", "2"), b"E01\nE02\n", b"E01011A\nE02011A\n");
    (h, audit, rows)
}

/// U-CAD-07 acceptance: provenance and the diff of a committed revision are
/// read through the verified archive; only metadata and counts reach the
/// renderer, the rows leave through the native export, and they are the
/// very rows the approval of that revision published.
#[test]
fn the_committed_history_is_listed_diffed_and_exported_without_bulk_data() {
    let (mut h, audit, approved_rows) = committed_history();
    let none = Reader::default();
    let line = h.line_with("501", &[("after", Value::Null)]);
    let page = h.read("history_read_snapshots", line, &none).unwrap();
    assert_eq!(page["rejection"], Value::Null, "{page}");
    assert_eq!(page["generation"], "2");
    assert_eq!(page["next"], Value::Null);
    let snapshots = page["snapshots"].as_array().unwrap();
    assert_eq!(snapshots.len(), 2);
    for (entry, (revision, id)) in snapshots.iter().zip([("1", "T1"), ("2", "T2")]) {
        assert_eq!(entry["revision"], revision);
        assert_eq!(entry["submission_id"], id);
        assert_eq!(entry["state"], "approved_immutable", "{entry}");
        assert_eq!(entry["traces"][0]["presence"], "present");
    }
    assert_eq!(snapshots[1]["traces"][1]["record_count"], "2");
    h.no_path(&page);
    // A page after the last revision is empty, never an error.
    let later = h.line_with("501", &[("after", json!("2"))]);
    let page = h.read("history_read_snapshots", later, &none).unwrap();
    assert_eq!(page["snapshots"], json!([]));

    let diff = h.line_with("501", &[("revision", json!("2"))]);
    let started = h.read("history_read_diff", diff, &none).unwrap();
    assert_eq!(
        started,
        json!({"schemaVersion":1,"started":true,"rejection":null})
    );
    let done = h.diff_done();
    assert_eq!(done["phase"], "ready", "{done}");
    assert_eq!(done["revision"], "2");
    // The same counts the candidate showed before its approval.
    for kind in [
        "inserted",
        "updated",
        "disappeared",
        "reactivated",
        "unchanged",
    ] {
        assert_eq!(done["counts"][kind], audit[kind], "{kind}: {done} {audit}");
    }
    assert_eq!(done["counts"]["inserted"], "2");
    assert_eq!(done["traces"][0]["baseline_revision"], "1");
    h.no_path(&done);
    assert!(!done.to_string().contains("E0"), "no key value: {done}");

    let dir = out(&h, "diff");
    let exported = dir.join("revision-2.jsonl");
    let reader = Reader {
        save: Some(exported.clone()),
        ..Default::default()
    };
    let archive_ref = h.archive_ref.clone();
    let request = json!({"schemaVersion":1,"archive_ref":archive_ref,"revision":"2"});
    let reply = h
        .read("history_read_diff_export", request.clone(), &reader)
        .unwrap();
    assert_eq!(reply["disposition"], "published", "{reply}");
    assert_eq!(
        reply["export"]["published_roles"],
        json!(["audit", "audit_summary"])
    );
    assert!(
        reader.asked.borrow().is_empty(),
        "local, new: nothing asked"
    );
    assert_eq!(
        fs::read(&exported).unwrap(),
        fs::read(&approved_rows).unwrap()
    );
    let summary: Value =
        serde_json::from_slice(&fs::read(dir.join("revision-2.summary.json")).unwrap()).unwrap();
    assert_eq!(summary["phase"], "historical_revision");
    assert_eq!(
        summary["audit"]["metadata"]["candidate"]["submission_id"],
        "T2"
    );
    h.no_path(&reply);
    // Again on the same files: the overwrite is asked, then done.
    let reply = h
        .read("history_read_diff_export", request, &reader)
        .unwrap();
    assert_eq!(reply["disposition"], "published");
    assert_eq!(*reader.asked.borrow(), ["Sostituire i file esistenti?"]);
    // The archive folder is never a destination.
    let inside = Reader {
        save: Some(h.files.archive.join("rows.jsonl")),
        ..Default::default()
    };
    let request = json!({"schemaVersion":1,"archive_ref":archive_ref,"revision":"2"});
    let reply = h
        .read("history_read_diff_export", request, &inside)
        .unwrap();
    assert_eq!(reply["reason"], "destination_not_allowed");
    assert!(!h.files.archive.join("rows.jsonl").exists());

    let unknown = h.line_with("501", &[("revision", json!("3"))]);
    let reply = h.read("history_read_diff", unknown, &none).unwrap();
    assert_eq!(reply["rejection"], "revision_unknown");
}

/// Codex U-CAD-07 R1-01: an input the runs read is renamed and another file
/// takes its path. The diff export still refuses it, by its new name and
/// through a hard link, before any consent: first while its run is the last
/// one, then once a later run replaced it. Its bytes never change.
#[test]
fn a_file_read_by_a_run_is_never_a_diff_destination_after_a_rename() {
    let (mut h, _, _) = committed_history();
    let diff = h.line_with("501", &[("revision", json!("2"))]);
    h.read("history_read_diff", diff.clone(), &Reader::default())
        .unwrap();
    assert_eq!(h.diff_done()["phase"], "ready");
    let original = h.files.dir.path().join("O.dat");
    let bytes = fs::read(&original).unwrap();
    let moved = h.files.dir.path().join("renamed-input.jsonl");
    fs::rename(&original, &moved).unwrap();
    fs::write(&original, b"a replacement file").unwrap();
    let alias = h.files.dir.path().join("alias.jsonl");
    fs::hard_link(&moved, &alias).unwrap();
    let refused = |h: &mut Harness| {
        for path in [&moved, &alias] {
            let reader = Reader {
                save: Some(path.clone()),
                ..Default::default()
            };
            let request = json!({"schemaVersion":1,"archive_ref":h.archive_ref,"revision":"2"});
            let reply = h
                .read("history_read_diff_export", request, &reader)
                .unwrap();
            assert_eq!(reply["reason"], "destination_not_allowed", "{reply}");
            assert!(reader.asked.borrow().is_empty(), "refused before consent");
            assert_eq!(fs::read(path).unwrap(), bytes);
        }
    };
    refused(&mut h);
    // T3 reads the new O.dat: only the identity kept from T1/T2 still names
    // the renamed file.
    h.commit(("T3", "3"), b"E01\nE02\n", b"E01011A\nE02011A\n");
    h.read("history_read_diff", diff, &Reader::default())
        .unwrap();
    assert_eq!(h.diff_done()["phase"], "ready");
    refused(&mut h);
}

/// Codex U-CAD-07 R1-03: another instance commits T3 after the line was
/// bound at generation 2 and before its page is read. The page stops at the
/// generation it reports; the next read sees generation 3 and revision 3.
#[test]
fn a_commit_between_binding_and_listing_stays_out_of_the_page() {
    let (mut h, _, _) = committed_history();
    let mut preflight = crate::history::preflight::Preflight::default();
    let picks = Picks {
        key: Some(h.files.key.clone()),
        archive: Some(h.files.archive.clone()),
    };
    let choose_key = PreflightRequest::ChooseKey {
        key_id: KEY_ID.into(),
    };
    preflight
        .dispatch(choose_key, "k", &picks, None, &[])
        .unwrap();
    let selected = preflight
        .dispatch(PreflightRequest::ChooseArchive, "a", &picks, None, &[])
        .unwrap();
    let selected: Value = serde_json::from_slice(&selected).unwrap();
    let archive = selected["payload"]["archive"]["archive_ref"]
        .as_str()
        .unwrap()
        .to_owned();
    let values = BTreeMap::from([(
        "sending_ulss".to_owned(),
        lintra::JoinParameterValue::Text("501".into()),
    )]);
    let key = lintra::SchemaKey {
        flow_id: lintra::FlowId("HISTORY-SYNTHETIC".into()),
        version: lintra::SchemaVersion("v1".into()),
    };
    let raw = serde_json::from_value(history_schema::raw()).unwrap();
    let line = preflight
        .line(&archive, &key, raw, &values)
        .unwrap()
        .unwrap();
    assert_eq!(line.read.generation.unwrap().value(), 2);
    h.commit(("T3", "3"), b"E01\nE02\n", b"E01011A\nE02011A\n");
    let mut reads = crate::history::read::Reads::default();
    let request = crate::history::read::ReadRequest::Snapshots {
        schema_ref: h.schema_ref.clone(),
        archive_ref: archive.clone(),
        values,
        after: None,
    };
    let none = Reader::default();
    let bytes = reads
        .dispatch(request, "read", Some(Ok(line)), Some(&archive), &none, &[])
        .unwrap();
    let page = &serde_json::from_slice::<Value>(&bytes).unwrap()["payload"];
    assert_eq!(page["rejection"], Value::Null, "{page}");
    assert_eq!(page["generation"], "2");
    let revisions: Vec<_> = page["snapshots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["revision"].clone())
        .collect();
    assert_eq!(revisions, [json!("1"), json!("2")]);
    assert_eq!(page["next"], Value::Null);
    let fresh = h.line_with("501", &[("after", Value::Null)]);
    let page = h.read("history_read_snapshots", fresh, &none).unwrap();
    assert_eq!(page["generation"], "3");
    assert_eq!(page["snapshots"][2]["submission_id"], "T3");
}

/// A record is found by the key typed in the native dialog, in its own
/// namespace only; the reply carries revisions, never the key.
#[test]
fn a_record_is_found_by_its_typed_key_in_its_line_only() {
    let (mut h, _, _) = committed_history();
    let lookup = |h: &mut Harness, unit: &str, trace: &str, key: Option<&[&str]>| {
        let reader = Reader {
            key: key.map(|k| k.iter().map(|v| v.to_string()).collect()),
            ..Default::default()
        };
        let request = h.line_with(unit, &[("trace_id", json!(trace))]);
        let reply = h.read("history_read_record", request, &reader).unwrap();
        assert!(!reply.to_string().contains("E0"), "no key value: {reply}");
        (reply, reader.asked.into_inner())
    };
    let (found, asked) = lookup(&mut h, "501", "T", Some(&["E01", "01"]));
    assert_eq!(
        asked,
        [
            "Campo event (al più 3 caratteri)|3",
            "Campo seq (al più 2 caratteri)|2"
        ]
    );
    assert_eq!(found["disposition"], "found", "{found}");
    // Unchanged in T2: its last occurrence is the current revision.
    assert_eq!(found["occurrence"]["revision"], "2");
    assert_eq!(found["occurrence"]["submission_id"], "T2");
    assert_eq!(found["occurrence"]["current"], true);
    assert_eq!(found["generation"], "2");
    let (missing, _) = lookup(&mut h, "501", "T", Some(&["E09", "01"]));
    assert_eq!(missing["disposition"], "not_found");
    assert_eq!(missing["generation"], "2");
    // The same key in another namespace of the same archive: nothing.
    let (other, _) = lookup(&mut h, "502", "T", Some(&["E01", "01"]));
    assert_eq!(other["disposition"], "not_found");
    assert_eq!(other["generation"], Value::Null);
    let (cancelled, _) = lookup(&mut h, "501", "T", None);
    assert_eq!(cancelled["disposition"], "cancelled");
    let (long, _) = lookup(&mut h, "501", "T", Some(&["E01", "011"]));
    assert_eq!(
        (&long["disposition"], &long["reason"], &long["field_id"]),
        (
            &json!("invalid"),
            &json!("component_too_long"),
            &json!("seq")
        )
    );
    let (accented, _) = lookup(&mut h, "501", "T", Some(&["È01", "01"]));
    assert_eq!(accented["reason"], "component_not_ascii");
    assert_eq!(accented["field_id"], "event");
    let (undeclared, asked) = lookup(&mut h, "501", "X", Some(&["E01"]));
    assert_eq!(undeclared["reason"], "not_declared");
    assert!(asked.is_empty(), "no dialog for an undeclared trace");
}

/// Reads go only through the archive verified now and the exact namespace:
/// another archive reference is stale, a period is refused, and a new
/// archive choice drops the diff of the old one.
#[test]
fn reads_need_the_verified_archive_and_exactly_the_namespace() {
    let (mut h, _, _) = committed_history();
    let none = Reader::default();
    let mut stale = h.line_with("501", &[("after", Value::Null)]);
    stale["archive_ref"] = json!("0".repeat(32));
    assert_eq!(
        h.read("history_read_snapshots", stale, &none),
        Err(ErrorCode::StaleContext)
    );
    let mut period = h.line_with("501", &[("after", Value::Null)]);
    period["values"]
        .as_array_mut()
        .unwrap()
        .push(json!({"schemaVersion":1,
        "parameter_id":"year","value":{"schemaVersion":1,"kind":"integer","text":"2026"}}));
    let reply = h.read("history_read_snapshots", period, &none).unwrap();
    assert_eq!(reply["rejection"], "invalid_binding");
    assert_eq!(reply["snapshots"], Value::Null);
    let reply = h
        .read("history_read_diff_state", json!({"schemaVersion":1}), &none)
        .unwrap();
    assert_eq!(reply["diff"], Value::Null);
    let archive_ref = h.archive_ref.clone();
    let export = json!({"schemaVersion":1,"archive_ref":archive_ref,"revision":"1"});
    assert_eq!(
        h.read("history_read_diff_export", export, &none),
        Err(ErrorCode::StaleContext)
    );
    let diff = h.line_with("501", &[("revision", json!("1"))]);
    h.read("history_read_diff", diff, &none).unwrap();
    assert_eq!(h.diff_done()["phase"], "ready");
    let picks = Picks {
        key: None,
        archive: Some(h.files.archive.clone()),
    };
    h.config
        .history_preflight(PreflightRequest::ChooseArchive, "again", &picks)
        .unwrap();
    let reply = h
        .read("history_read_diff_state", json!({"schemaVersion":1}), &none)
        .unwrap();
    assert_eq!(reply["diff"], Value::Null, "the new archive_ref drops it");
    let old = json!({"schemaVersion":1,"archive_ref":archive_ref,"revision":"1"});
    assert_eq!(
        h.read("history_read_diff_export", old, &none),
        Err(ErrorCode::StaleContext)
    );
}

/// T-UR-125: the worker settles its facts before the job is joined; until
/// the terminal is known the answer is that of an open run.
#[test]
fn a_decision_is_published_only_with_the_terminal() {
    let approval = |outcome: &str, resolution: Value| {
        json!({"schemaVersion":1,"outcome":outcome,"revision":null,
            "resolution":resolution,"files":null})
    };
    let run = json!({"schemaVersion":1,"instance_id":"a".repeat(32),"run_id":"7"});
    let mut current = Current {
        run: jobs::RunRef::decode(&run).unwrap(),
        terminal: None,
        archive_ref: "c".repeat(32),
        scope: String::new(),
        period: None,
        absent: Vec::new(),
        facts: Arc::default(),
    };
    for (decision, settled) in [
        ("abandoned", None),
        ("approved", Some(approval("committed", Value::Null))),
        (
            "not_approved",
            Some(approval("generation_conflict", Value::Null)),
        ),
        (
            "outcome_unknown",
            Some(approval("commit_outcome_unknown", json!("unavailable"))),
        ),
    ] {
        current.terminal = None;
        {
            let mut facts = current.facts.lock().unwrap();
            facts.decision = Some(decision);
            facts.approval = settled.clone();
        }
        let open = current.dto().unwrap();
        assert_eq!(open["phase"], "running");
        for field in ["decision", "approval", "terminal"] {
            assert_eq!(open[field], Value::Null, "{decision}: {field}");
        }
        current.terminal = Some(json!({"kind":"technical_failure"}));
        let ended = current.dto().unwrap();
        assert_eq!(ended["phase"], "finished");
        assert_eq!(ended["decision"], decision);
        assert_eq!(ended["approval"], settled.unwrap_or(Value::Null));
    }
    // A commit found not written is shown while the operator decides again.
    current.terminal = None;
    {
        let mut facts = current.facts.lock().unwrap();
        facts.decision = None;
        facts.awaiting = true;
        facts.approval = Some(approval("commit_outcome_unknown", json!("not_published")));
    }
    let again = current.dto().unwrap();
    assert_eq!(again["phase"], "awaiting_decision");
    assert_eq!(again["approval"]["resolution"], "not_published");
}
