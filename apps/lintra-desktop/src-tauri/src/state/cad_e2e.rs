//! U-CAD-08: end-to-end T1/T2/T3 of the operational CAD83 profile through
//! the real IPC entry point, `AppState::handle`, with the frames the
//! renderer's client sends (`src/ipc.ts`) and native dialogs answered by a
//! script that also checks their order.
//!
//! Two namespaces (ULSS 501 and 502) on one SQLite archive, the C1 origin
//! of an event, the L1 annulment of an initial, the four approval files,
//! errors, and a restart of the app on the same archive. Data are the
//! public synthetic CAD83 records of `tests/support/cad83_records.rs`.
//!
//! The frames are kept in `tests/cad-e2e-transcript.json` with random
//! references and times replaced by stable placeholders; the Node test
//! `cad-e2e.test.mjs` replays them through the real client and its
//! decoders, so the GUI is checked against what this backend answers, not
//! against hand-written mocks. `LINTRA_UPDATE_GOLDEN=1` rewrites the file.
use super::*;
use crate::history::preflight::fixture::{Files, KEY_ID, files};
use lintra::{AnalysisBundle, BundleSelection};
use serde_json::Value;
use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

mod flussi;
mod flussi_gui;
mod gui;
mod perf;
mod sioc;

mod cad83 {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../tests/support/cad83_records.rs"
    ));
}

const VERSION: &str = "2024-06.runtime-candidate.1";
/// The C1/L1 violation: a reevaluation with no valid initial.
const INITIAL_REQUIRED: &str = "E_CAD_INITIAL_EVALUATION_REQUIRED";
const TRANSCRIPT: &str = "../tests/cad-e2e-transcript.json";
/// Public synthetic origin document and its SHA-256 (`sha256sum`), which
/// the operator types; the core checks it at attestation.
const EVIDENCE: &[u8] = b"Public synthetic CAD83 origin evidence, no patient data.";
const EVIDENCE_SHA256: &str = "9b45441f242ab21e22473002629a39ecc3c4665717d22370548204905a99f8c7";

/// One native dialog the backend is expected to open, with its answer.
enum Dialog {
    Key(PathBuf),
    Archive(PathBuf),
    /// Archive picker closed without a choice.
    NoArchive,
    Input(PathBuf),
    Evidence(PathBuf),
    /// Native origin confirmation.
    Origin(bool),
    /// Export confirmation whose title starts with the text.
    Confirm(&'static str, bool),
    Save(PathBuf),
    /// Values of the record key, by field ID.
    Record(Vec<(&'static str, &'static str)>),
    /// Native confirmation of an archive import (M-FLUSSI-02, D-10).
    Import(bool),
    /// The same, after something else happened while it was open.
    ImportAfter(Box<dyn FnOnce()>, bool),
}

/// The operator: answers each native dialog in the scripted order; the
/// messages of import confirmations are kept for the test to read.
#[derive(Default)]
struct Operator(RefCell<VecDeque<Dialog>>, RefCell<Vec<String>>);
impl Operator {
    fn expect(&self, dialogs: impl IntoIterator<Item = Dialog>) {
        assert!(self.0.borrow().is_empty(), "unanswered native dialogs");
        self.0.borrow_mut().extend(dialogs);
    }
    fn next(&self, asked: &str) -> Dialog {
        self.0
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| panic!("unexpected native dialog: {asked}"))
    }
}
impl crate::exports::ExportDialogs for Operator {
    fn save(&self, _: &str) -> Result<Option<PathBuf>, ErrorCode> {
        match self.next("save") {
            Dialog::Save(path) => Ok(Some(path)),
            _ => panic!("save dialog out of order"),
        }
    }
    fn confirm(&self, title: &str, _: &str) -> Result<bool, ErrorCode> {
        match self.next(title) {
            Dialog::Confirm(expected, answer) if title.starts_with(expected) => Ok(answer),
            _ => panic!("confirmation out of order: {title}"),
        }
    }
}
impl crate::history::preflight::Pickers for Operator {
    fn key_file(&self) -> Result<Option<PathBuf>, ErrorCode> {
        match self.next("key") {
            Dialog::Key(path) => Ok(Some(path)),
            _ => panic!("key picker out of order"),
        }
    }
    fn archive_folder(&self) -> Result<Option<PathBuf>, ErrorCode> {
        match self.next("archive") {
            Dialog::Archive(path) => Ok(Some(path)),
            Dialog::NoArchive => Ok(None),
            _ => panic!("archive picker out of order"),
        }
    }
    fn confirm_import(&self, title: &str, message: &str) -> Result<bool, ErrorCode> {
        self.1.borrow_mut().push(message.to_owned());
        match self.next(title) {
            Dialog::Import(answer) => Ok(answer),
            Dialog::ImportAfter(meanwhile, answer) => {
                meanwhile();
                Ok(answer)
            }
            _ => panic!("import confirmation out of order: {title}"),
        }
    }
}
impl crate::history::origins::EvidenceDialogs for Operator {
    fn evidence_document(&self) -> Result<Option<PathBuf>, ErrorCode> {
        match self.next("evidence") {
            Dialog::Evidence(path) => Ok(Some(path)),
            _ => panic!("evidence picker out of order"),
        }
    }
    fn confirm_origin(&self, title: &str, message: &str) -> Result<bool, ErrorCode> {
        // The event is shown to the operator here, never to the renderer.
        assert!(message.contains(cad83::EVENT), "{message}");
        match self.next(title) {
            Dialog::Origin(answer) => Ok(answer),
            _ => panic!("origin confirmation out of order"),
        }
    }
}
impl crate::history::read::KeyDialog for Operator {
    fn record_key(
        &self,
        title: &str,
        fields: &[(String, usize)],
    ) -> Result<Option<Vec<String>>, ErrorCode> {
        let Dialog::Record(values) = self.next(title) else {
            panic!("record dialog out of order")
        };
        assert_eq!(fields.len(), values.len(), "{fields:?}");
        Ok(Some(
            fields
                .iter()
                .zip(values)
                .map(|((label, _), (id, value))| {
                    assert!(label.starts_with(&format!("Campo {id} ")), "{label}");
                    value.to_owned()
                })
                .collect(),
        ))
    }
}
impl Native for Operator {
    fn choose_input(&self) -> Result<Option<PathBuf>, ErrorCode> {
        match self.next("input") {
            Dialog::Input(path) => Ok(Some(path)),
            _ => panic!("input picker out of order"),
        }
    }
}

/// The external bundle an operator installs: the CAD profile and, as its
/// reference root, the profile's two membership datasets.
fn bundle(root: &Path) -> AnalysisBundle {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../schemas/operational/CAD")
        .join(VERSION);
    let schemas = root.join("schemas");
    let profile = schemas.join("CAD").join(VERSION);
    let references = root.join("reference-data");
    fs::create_dir_all(&profile).unwrap();
    fs::create_dir_all(references.join("data")).unwrap();
    fs::copy(source.join("flow.json"), profile.join("flow.json")).unwrap();
    for dataset in ["icd9-membership.json", "prestations-membership.json"] {
        fs::copy(
            source.join("data").join(dataset),
            references.join("data").join(dataset),
        )
        .unwrap();
    }
    AnalysisBundle::from_selection(BundleSelection::External {
        schema_root: schemas,
        reference_data_root: references,
    })
    .unwrap()
}

/// A fresh app instance configured with the operator's CAD bundle.
fn app_state(files: &Files) -> AppState {
    app_state_with(files, bundle(&files.private_dir("bundle")))
}
/// A fresh app instance configured with `bundle` (CAD or SIOC, U-NORM-04).
fn app_state_with(files: &Files, bundle: AnalysisBundle) -> AppState {
    let state = AppState::new(false);
    #[cfg(target_os = "windows")]
    state
        .guards
        .resource_guard_ready
        .store(true, Ordering::Release);
    // Configuration::resolve reads the bundle from the environment
    // (LINTRA_SCHEMA_DIR, LINTRA_REFERENCE_DATA_DIR); a test must not
    // change the process environment, so the same bundle is given here.
    // The bundle directory is rewritten with the same files at each start,
    // in a private folder: an operator's reference tree must not be writable
    // by other accounts, and the core refuses one that is.
    // The per-account data root as setup provisions it (U-OPS-03), in the
    // same private local folder at every start: spools go to its `spool`.
    let local = files.private_dir("local");
    let _ = state
        .account
        .set(crate::account::AccountData::provision(&local));
    let account = state.account.get().and_then(|a| a.as_ref().ok());
    assert!(account.is_some(), "per-account root");
    *state.gate.lock().unwrap() = Some(Configuration::new(bundle).unwrap().with_account(account));
    state
}

/// One app instance: its state, the operator and the recorded frames.
struct App<'a> {
    state: AppState,
    operator: Operator,
    files: &'a Files,
    transcript: &'a RefCell<Vec<Value>>,
    calls: u32,
    schema_ref: String,
    archive_ref: String,
}

impl<'a> App<'a> {
    /// Starts the app as the renderer does, with the operator's bundle,
    /// and loads the key and the archive through the native pickers.
    fn start(files: &'a Files, transcript: &'a RefCell<Vec<Value>>) -> Self {
        let state = app_state(files);
        Self::start_with(
            files,
            transcript,
            state,
            "CAD",
            &["sending_ulss"],
            &["A", "B1", "B2", "C", "D"],
        )
    }
    /// The same for the bundle's one flow, checking its namespace
    /// parameters and its traces.
    fn start_with(
        files: &'a Files,
        transcript: &'a RefCell<Vec<Value>>,
        state: AppState,
        flow: &str,
        namespace_ids: &[&str],
        trace_ids: &[&str],
    ) -> Self {
        let mut app = Self {
            state,
            operator: Operator::default(),
            files,
            transcript,
            calls: 0,
            schema_ref: String::new(),
            archive_ref: String::new(),
        };
        app.ok("app_info", json!({"schemaVersion":1}));
        app.ok("client_ready", json!({"schemaVersion":1}));
        let catalog = app.ok("catalog_page", json!({"schemaVersion":1,"offset":"0"}));
        // The fixture's external profile, among the embedded flows of the
        // merged catalog (M-FLUSSI-02).
        let entry = catalog["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["flow_id"] == flow && e["provenance"]["bundle_source"] == "external")
            .unwrap_or_else(|| panic!("{catalog}"));
        app.schema_ref = entry["schema_ref"].as_str().unwrap().to_owned();
        let parameters = app.ok(
            "history_namespace_parameters",
            json!({"schemaVersion":1,"schema_ref":app.schema_ref}),
        );
        let namespace: Vec<&str> = parameters["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["namespace"] == true)
            .map(|p| p["parameter_id"].as_str().unwrap())
            .collect();
        assert_eq!(namespace, namespace_ids, "{parameters}");
        app.archive_ref = app.open(&files.key);
        let traces = app.ok(
            "history_run_traces",
            json!({"schemaVersion":1,"schema_ref":app.schema_ref}),
        );
        let ids: Vec<&str> = traces["traces"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["trace_id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, trace_ids);
        app
    }

    /// Key, then archive; returns the verified archive's reference.
    fn open(&mut self, key: &Path) -> String {
        self.operator.expect([Dialog::Key(key.to_owned())]);
        let loaded = self.ok(
            "history_key_choose",
            json!({"schemaVersion":1,"key_id":KEY_ID}),
        );
        assert_eq!(loaded["rejection"], Value::Null, "{loaded}");
        self.operator
            .expect([Dialog::Archive(self.files.archive.clone())]);
        let archive = self.ok("history_archive_choose", json!({"schemaVersion":1}));
        assert_eq!(archive["rejection"], Value::Null, "{archive}");
        archive["archive"]["archive_ref"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// One frame through the dispatcher, recorded with its answer.
    fn frame(&mut self, operation: &str, payload: Value) -> Value {
        self.calls += 1;
        let raw = serde_json::to_vec(&json!({"schemaVersion":1,
            "request_id":format!("e2e_{}", self.calls),"kind":"request",
            "operation":operation,"payload":payload}))
        .unwrap();
        let mut reply: Value = serde_json::from_slice(&self.state.handle(
            "main",
            &Url::parse("tauri://localhost/").unwrap(),
            Some(&raw),
            &self.operator,
        ))
        .unwrap();
        reply.as_object_mut().unwrap().remove("request_id");
        self.transcript
            .borrow_mut()
            .push(json!({"operation":operation,"payload":payload,"reply":reply}));
        reply
    }
    fn ok(&mut self, operation: &str, payload: Value) -> Value {
        let reply = self.frame(operation, payload);
        assert_eq!(reply["kind"], "result", "{operation}: {reply}");
        reply["payload"].clone()
    }
    fn error(&mut self, operation: &str, payload: Value) -> String {
        let reply = self.frame(operation, payload);
        assert_eq!(reply["kind"], "error", "{operation}: {reply}");
        reply["error"]["code"].as_str().unwrap().to_owned()
    }
    /// Polls like the renderer; only the answer that ends the wait is
    /// recorded, so the transcript does not depend on thread timing.
    fn until(&mut self, operation: &str, payload: Value, done: impl Fn(&Value) -> bool) -> Value {
        // Minutes, not seconds: U-PERF-02 approves the observed CAD shape here.
        let deadline = Instant::now() + Duration::from_secs(1800);
        loop {
            let mark = self.transcript.borrow().len();
            let reply = self.ok(operation, payload.clone());
            if done(&reply) {
                return reply;
            }
            self.transcript.borrow_mut().truncate(mark);
            assert!(Instant::now() < deadline, "{operation}: {reply}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn values(&self, unit: &str, quarter: u8) -> Value {
        let value = |id: &str, kind: &str, text: &str| {
            json!({"schemaVersion":1,"parameter_id":id,
                "value":{"schemaVersion":1,"kind":kind,"text":text}})
        };
        json!([
            value("sending_ulss", "text", unit),
            value("year", "integer", "2026"),
            value("quarter", "integer", &quarter.to_string())
        ])
    }
    fn line(&self, unit: &str) -> Value {
        json!({"schemaVersion":1,"schema_ref":self.schema_ref,"archive_ref":self.archive_ref,
            "values":[{"schemaVersion":1,"parameter_id":"sending_ulss",
                "value":{"schemaVersion":1,"kind":"text","text":unit}}]})
    }

    /// Picks the five files natively, checks the namespace and starts the
    /// run; returns the run state once it waits for a decision or ends.
    fn submit(
        &mut self,
        submission: &str,
        unit: &str,
        quarter: u8,
        rows: &BTreeMap<String, Vec<Vec<u8>>>,
    ) -> Value {
        let values = self.values(unit, quarter);
        self.submit_values(submission, values, rows)
    }
    /// Picks the files, checks the namespace for `values` and starts the run.
    fn submit_values(
        &mut self,
        submission: &str,
        values: Value,
        rows: &BTreeMap<String, Vec<Vec<u8>>>,
    ) -> Value {
        let folder = self.files.dir.path().join("inputs").join(submission);
        fs::create_dir_all(&folder).unwrap();
        for (trace, records) in rows {
            let path = folder.join(format!("{trace}.dat"));
            let mut bytes = Vec::new();
            for record in records {
                bytes.extend(record);
                bytes.push(b'\n');
            }
            fs::write(&path, bytes).unwrap();
            self.operator.expect([Dialog::Input(path)]);
            let chosen = self.ok(
                "history_input_choose",
                json!({"schemaVersion":1,"schema_ref":self.schema_ref,"trace_id":trace}),
            );
            assert_eq!(chosen["rejection"], Value::Null, "{chosen}");
        }
        let check = self.ok(
            "history_namespace_check",
            json!({"schemaVersion":1,"schema_ref":self.schema_ref,"archive_ref":self.archive_ref,
                "submission_id":submission,"values":values}),
        );
        assert_eq!(check["rejection"], Value::Null, "{check}");
        let started = self.start_run(
            json!({"schemaVersion":1,"schema_ref":self.schema_ref,"archive_ref":self.archive_ref,
                "submission_id":submission,"values":values,"reference_policy":"strict"}),
        );
        assert_eq!(started["rejection"], Value::Null, "{started}");
        self.until("history_run_state", json!({"schemaVersion":1}), |s| {
            s["phase"] == "awaiting_decision" || s["phase"] == "finished"
        })
    }

    /// `history_run_start`. With an absent trace the backend answers
    /// `consent_required` and publishes the omission; the operator types
    /// PROCEED and starts again (U-CAD-04).
    fn start_run(&mut self, start: Value) -> Value {
        let reply = self.ok("history_run_start", start.clone());
        if reply["rejection"] != "consent_required" {
            return reply;
        }
        let archive = json!({"schemaVersion":1,"archive_ref":self.archive_ref});
        let omission = self.ok("history_omissions_state", archive)["omission"].clone();
        let given = self.ok(
            "history_omissions_consent",
            json!({"schemaVersion":1,"archive_ref":self.archive_ref,
                "omission_ref":omission["omission_ref"],"confirmation":"PROCEED"}),
        );
        assert_eq!(given["omission"]["consent"], true, "{given}");
        self.ok("history_run_start", start)
    }

    /// Reads the ended job and acknowledges it, as the run panel does.
    fn acknowledge(&mut self) -> Value {
        let job = self.until(
            "validation_state",
            json!({"schemaVersion":1,"run":null}),
            |s| s["state"] == "terminal",
        );
        self.ok(
            "validation_acknowledge",
            json!({"schemaVersion":1,"run":job["run"]}),
        );
        job
    }

    /// A run that cannot be approved: no candidate, nothing to decide. The
    /// slot may still hold the last decided candidate; the GUI reads it only
    /// while a run awaits a decision (`awaitedCandidate` in History.tsx).
    fn not_approvable(&mut self, state: &Value) -> Value {
        assert_eq!(state["phase"], "finished", "{state}");
        assert_eq!(state["outcome"]["approvable"], false, "{state}");
        assert_eq!(state["outcome"]["candidate"], Value::Null, "{state}");
        assert_eq!(state["decision"], Value::Null);
        let slot = self.ok(
            "history_candidate_state",
            json!({"schemaVersion":1,"candidate":null}),
        );
        assert_ne!(slot["state"], "awaiting_decision", "{slot}");
        self.acknowledge()
    }
    /// Diagnostic codes of the report the GUI's charts show for `job`.
    fn codes(&mut self, job: &Value) -> Vec<String> {
        let overview = self.ok(
            "results_overview",
            json!({"schemaVersion":1,"run":job["run"]}),
        );
        overview["by_code"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["code"]["text"].as_str().unwrap().to_owned())
            .collect()
    }

    /// Approves the candidate the slot shows, saving the four files at
    /// `report`; returns the committed revision.
    fn approve(&mut self, state: &Value, report: &Path) -> String {
        assert_eq!(state["phase"], "awaiting_decision", "{state}");
        assert_eq!(state["outcome"]["approvable"], true, "{state}");
        let slot = self.ok(
            "history_candidate_state",
            json!({"schemaVersion":1,"candidate":null}),
        );
        self.operator.expect([
            Dialog::Confirm("Approvare il candidato?", true),
            Dialog::Save(report.to_owned()),
        ]);
        let reply = self.ok(
            "history_candidate_approve",
            json!({"schemaVersion":1,"candidate":slot["candidate"],
                "confirmation":slot["review"]["confirmation"],"format":"jsonl"}),
        );
        assert_eq!(reply["disposition"], "requested", "{reply}");
        let done = self.until("history_run_state", json!({"schemaVersion":1}), |s| {
            s["phase"] == "finished"
        });
        assert_eq!(done["decision"], "approved", "{done}");
        assert_eq!(done["approval"]["outcome"], "committed", "{done}");
        assert_eq!(
            done["approval"]["files"]["published_roles"],
            json!(["report", "summary", "audit", "audit_summary"])
        );
        let summary: Value = serde_json::from_slice(
            &fs::read(format!("{}.summary.json", report.display())).unwrap(),
        )
        .unwrap();
        assert_eq!(summary["result"], "VALID", "{summary}");
        assert!(Path::new(&format!("{}.audit.jsonl", report.display())).is_file());
        assert_eq!(self.acknowledge()["outcome"]["status"], "completed_valid");
        done["approval"]["revision"].as_str().unwrap().to_owned()
    }

    /// Attests the C1 origin of the one event the last run listed.
    fn attest_origin(&mut self, document: &Path) {
        let page = self.ok(
            "history_origins_page",
            json!({"schemaVersion":1,"archive_ref":self.archive_ref,"offset":"0"}),
        );
        let events = page["entries"].as_array().unwrap().clone();
        assert_eq!(events.len(), 1, "{page}");
        self.operator
            .expect([Dialog::Evidence(document.to_owned()), Dialog::Origin(true)]);
        let answer = self.ok(
            "history_origin_attest",
            json!({"schemaVersion":1,"archive_ref":self.archive_ref,
                "origin_ref":events[0]["origin_ref"],"year":2026,"quarter":1,
                "reference":"cad83-public-origin-document","responsible":"public-synthetic-curator",
                "evidence_sha256":EVIDENCE_SHA256}),
        );
        assert_eq!(answer["outcome"], "attested", "{answer}");
    }

    fn revisions(&mut self, unit: &str) -> Vec<(String, String)> {
        let mut line = self.line(unit);
        line["after"] = Value::Null;
        let page = self.ok("history_read_snapshots", line);
        assert_eq!(page["rejection"], Value::Null, "{page}");
        page["snapshots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                assert_eq!(s["state"], "approved_immutable");
                (
                    s["revision"].as_str().unwrap().to_owned(),
                    s["submission_id"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    }

    fn close(self) {
        assert!(self.operator.0.borrow().is_empty(), "unanswered dialogs");
        // The published report's spool is in the account folder, not in
        // the system temporary directory, and leaves with the instance.
        let spool = self.files.dir.path().join("local/Lintra/spool");
        let entries = || {
            std::fs::read_dir(&spool)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        };
        assert!(
            entries()
                .iter()
                .any(|n| n.starts_with("lintra-desktop-run-")),
            "run spool in the account folder"
        );
        self.state.close();
        self.state.shutdown();
        assert_eq!(entries(), Vec::<String>::new(), "spools removed at close");
    }
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

/// Every trace present, no record: the T2 of the L1 annulment (CAD04/05).
fn empty() -> BTreeMap<String, Vec<Vec<u8>>> {
    ["A", "B1", "B2", "C", "D"]
        .into_iter()
        .map(|t| (t.to_owned(), Vec::new()))
        .collect()
}

/// A quarter whose only evaluation is a reevaluation: its initial must
/// come from the history or from an attested origin (C1).
fn reevaluation_only(unit: &str, quarter: u8, date: &str) -> BTreeMap<String, Vec<Vec<u8>>> {
    let mut rows = cad83::rows(unit, quarter);
    rows.insert("B1".into(), vec![cad83::evaluation("2", date, 2)]);
    rows
}

/// A PROCEED given for an absent B2 belongs to the runs without B2: the
/// same submission resent complete is an ordinary run, complete and
/// approvable, and the omission is gone. It used to end as a technical
/// failure (`invalid_binding`): the stored consent went to the core with no
/// absent trace (found by U-PERF-02).
#[test]
fn a_complete_resubmission_after_proceed_for_b2_is_not_bound_to_that_consent() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::start(&files, &transcript);
    let mut without_b2 = cad83::rows("501", 1);
    without_b2.remove("B2");
    let partial = app.submit("T1", "501", 1, &without_b2);
    assert_eq!(partial["outcome"]["status"], "completed_valid", "{partial}");
    assert_eq!(partial["outcome"]["completeness"], "partial", "{partial}");
    app.not_approvable(&partial);
    let complete = app.submit("T1", "501", 1, &cad83::rows("501", 1));
    assert_eq!(complete["rejection"], Value::Null, "{complete}");
    assert_eq!(
        complete["outcome"]["completeness"], "complete",
        "{complete}"
    );
    assert_eq!(
        app.approve(&complete, &files.dir.path().join("t1.jsonl")),
        "1"
    );
    let archive = json!({"schemaVersion":1,"archive_ref":app.archive_ref});
    let omissions = app.ok("history_omissions_state", archive);
    assert_eq!(omissions["omission"], Value::Null, "{omissions}");
    app.close();
}

#[test]
fn cad83_t1_t2_t3_two_namespaces_through_the_real_ipc() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let out = files.dir.path().join("out");
    fs::create_dir(&out).unwrap();
    let document = files.dir.path().join("origin-evidence.txt");
    fs::write(&document, EVIDENCE).unwrap();

    let mut app = App::start(&files, &transcript);
    // 501, T1: complete and valid, approved as revision 1.
    let t1 = app.submit("T1", "501", 1, &cad83::rows("501", 1));
    assert_eq!(t1["outcome"]["status"], "completed_valid", "{t1}");
    assert_eq!(t1["outcome"]["completeness"], "complete", "{t1}");
    assert_eq!(app.approve(&t1, &out.join("501-T1.jsonl")), "1");

    // 502, T1 with the same event but only a reevaluation: Unknown, the
    // event is listed as a missing origin, never approvable.
    let unknown = app.submit(
        "T1-502-reeval",
        "502",
        1,
        &reevaluation_only("502", 1, "01032026"),
    );
    assert_eq!(unknown["outcome"]["completeness"], "partial", "{unknown}");
    let job = app.not_approvable(&unknown);
    assert!(!app.codes(&job).contains(&INITIAL_REQUIRED.to_owned()));
    // C1: the attested origin closes the universe; the same file is now a
    // violation (no initial), still not approvable.
    app.attest_origin(&document);
    let violation = app.submit(
        "T1-502-reeval",
        "502",
        1,
        &reevaluation_only("502", 1, "01032026"),
    );
    assert_eq!(
        violation["outcome"]["status"], "completed_invalid",
        "{violation}"
    );
    let job = app.not_approvable(&violation);
    assert_eq!(app.codes(&job), [INITIAL_REQUIRED]);
    // The corrected 502 file is approved in its own namespace.
    let t1_502 = app.submit("T1-502", "502", 1, &cad83::rows("502", 1));
    assert_eq!(app.approve(&t1_502, &out.join("502-T1.jsonl")), "1");

    // 501, T2: B1 present with no record annuls the initial (L1).
    let t2 = app.submit("T2", "501", 2, &empty());
    assert_eq!(app.approve(&t2, &out.join("501-T2.jsonl")), "2");
    // 501, T3 with only a reevaluation: the annulled initial is not a
    // witness; Unknown first, a violation once the origin is attested.
    let t3 = app.submit(
        "T3-reeval",
        "501",
        3,
        &reevaluation_only("501", 3, "01092026"),
    );
    assert_eq!(t3["outcome"]["completeness"], "partial", "{t3}");
    let job = app.not_approvable(&t3);
    assert!(!app.codes(&job).contains(&INITIAL_REQUIRED.to_owned()));
    app.attest_origin(&document);
    let t3 = app.submit(
        "T3-reeval",
        "501",
        3,
        &reevaluation_only("501", 3, "01092026"),
    );
    assert_eq!(t3["outcome"]["status"], "completed_invalid", "{t3}");
    let job = app.not_approvable(&t3);
    assert_eq!(app.codes(&job), [INITIAL_REQUIRED]);
    // An admissible candidate abandoned writes nothing.
    let abandoned = app.submit("T3", "501", 3, &cad83::rows("501", 3));
    let slot = app.ok(
        "history_candidate_state",
        json!({"schemaVersion":1,"candidate":null}),
    );
    assert_eq!(abandoned["outcome"]["approvable"], true);
    app.ok(
        "history_candidate_decide",
        json!({"schemaVersion":1,"candidate":slot["candidate"],
            "confirmation":slot["review"]["confirmation"],"decision":"abandon"}),
    );
    let ended = app.until("history_run_state", json!({"schemaVersion":1}), |s| {
        s["phase"] == "finished"
    });
    assert_eq!(ended["decision"], "abandoned", "{ended}");
    app.acknowledge();
    assert_eq!(app.revisions("501"), pairs(&[("1", "T1"), ("2", "T2")]));
    let old_archive = app.archive_ref.clone();
    app.close();

    // Restart on the same archive: a wrong key is refused, the old
    // archive reference is stale, the history is what was committed.
    let mut app = App::start(&files, &transcript);
    let wrong = files.key_file("wrong", b"PUBLIC-SYNTHETIC-WRONG-KEY-00001");
    app.operator.expect([Dialog::Key(wrong)]);
    app.ok(
        "history_key_choose",
        json!({"schemaVersion":1,"key_id":KEY_ID}),
    );
    app.operator
        .expect([Dialog::Archive(files.archive.clone())]);
    let refused = app.ok("history_archive_choose", json!({"schemaVersion":1}));
    assert_eq!(refused["rejection"], "key_mismatch", "{refused}");
    assert_eq!(refused["archive"], Value::Null);
    app.archive_ref = app.open(&files.key);
    assert_ne!(app.archive_ref, old_archive);
    let mut stale = app.line("501");
    stale["archive_ref"] = json!(old_archive);
    stale["after"] = Value::Null;
    assert_eq!(
        app.error("history_read_snapshots", stale),
        "IPC_STALE_CONTEXT"
    );
    assert_eq!(app.revisions("501"), pairs(&[("1", "T1"), ("2", "T2")]));
    assert_eq!(app.revisions("502"), pairs(&[("1", "T1-502")]));
    // The attestation of the closed instance was never committed.
    let page = app.ok(
        "history_origins_page",
        json!({"schemaVersion":1,"archive_ref":app.archive_ref,"offset":"0"}),
    );
    assert_eq!(page["entries"], json!([]), "{page}");

    // 501, T3 with a new initial after the annulment: approved.
    let t3 = app.submit("T3", "501", 3, &cad83::rows("501", 3));
    assert_eq!(app.approve(&t3, &out.join("501-T3.jsonl")), "3");
    // T1 again after the restart: already approved, no new commit.
    let replay = app.submit("T1", "501", 1, &cad83::rows("501", 1));
    assert_eq!(
        replay["rejection"], "submission_already_approved",
        "{replay}"
    );
    app.acknowledge();
    assert_eq!(
        app.revisions("501"),
        pairs(&[("1", "T1"), ("2", "T2"), ("3", "T3")])
    );

    // Revision 2's diff is the audit its approval published.
    let mut diff = app.line("501");
    diff["revision"] = json!("2");
    let started = app.ok("history_read_diff", diff);
    assert_eq!(started["started"], true, "{started}");
    let ready = app.until("history_read_diff_state", json!({"schemaVersion":1}), |s| {
        s["diff"]["phase"] != "running"
    });
    assert_eq!(ready["diff"]["phase"], "ready", "{ready}");
    let exported = out.join("501-revision-2.jsonl");
    app.operator.expect([Dialog::Save(exported.clone())]);
    let reply = app.ok(
        "history_read_diff_export",
        json!({"schemaVersion":1,"archive_ref":app.archive_ref,"revision":"2"}),
    );
    assert_eq!(reply["disposition"], "published", "{reply}");
    assert_eq!(
        fs::read(&exported).unwrap(),
        fs::read(out.join("501-T2.jsonl.audit.jsonl")).unwrap()
    );
    // The demographic record of the event: last written by T3 in 501, by
    // T1 in 502, each only in its own line.
    for (unit, revision, submission) in [("501", "3", "T3"), ("502", "1", "T1-502")] {
        let mut lookup = app.line(unit);
        lookup["trace_id"] = json!("A");
        app.operator
            .expect([Dialog::Record(vec![("1.1", unit), ("1.23", cad83::EVENT)])]);
        let found = app.ok("history_read_record", lookup);
        assert_eq!(found["disposition"], "found", "{found}");
        assert_eq!(found["occurrence"]["revision"], revision);
        assert_eq!(found["occurrence"]["submission_id"], submission);
    }
    app.close();

    check_transcript(transcript.into_inner(), &private(&files), TRANSCRIPT);
}

/// Compares the recorded frames with the golden transcript at `path`,
/// which the Node replay decodes through the GUI's client.
fn check_transcript(frames: Vec<Value>, private: &[String], path: &str) {
    // No path, record value or event identity reaches the renderer (checked
    // before the placeholders, which are runs of zeros).
    let frames = Value::Array(frames);
    assert_eq!(leaked(&frames, private), None);
    let Value::Array(frames) = frames else {
        unreachable!()
    };
    let transcript = normalized(&frames);
    let text = serde_json::to_string_pretty(&transcript).unwrap();
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    if std::env::var_os("LINTRA_UPDATE_GOLDEN").is_some() {
        fs::write(&golden, format!("{text}\n")).unwrap();
    }
    let expected: Value = serde_json::from_slice(&fs::read(&golden).unwrap()).unwrap();
    assert_eq!(
        transcript, expected,
        "transcript changed: LINTRA_UPDATE_GOLDEN=1"
    );
}

/// What must never reach the renderer: the fixture's directory (every path
/// of the test is under it), the event identity and the fixture marker.
fn private(files: &Files) -> [String; 3] {
    [
        files.dir.path().to_str().unwrap().to_owned(),
        cad83::EVENT.to_owned(),
        "PUBLIC-FIXTURE".to_owned(),
    ]
}

/// The first private text found in a decoded string or key of `value`.
/// Decoded, not in the serialized JSON, where a Windows path has its
/// backslashes escaped and a plain substring search misses it (Codex R2-02).
fn leaked<'a>(value: &Value, private: &'a [String]) -> Option<&'a str> {
    let found = |text: &str| private.iter().find(|p| text.contains(p.as_str()));
    match value {
        Value::String(text) => found(text).map(String::as_str),
        Value::Array(items) => items.iter().find_map(|item| leaked(item, private)),
        Value::Object(map) => map.iter().find_map(|(key, item)| {
            found(key)
                .map(String::as_str)
                .or_else(|| leaked(item, private))
        }),
        _ => None,
    }
}

#[test]
fn the_leak_check_finds_a_windows_path_in_a_decoded_frame() {
    let path = r"C:\Users\synthetic\Lintra\target\history-preflight-tests\fixture";
    let private = [path.to_owned()];
    let frames = json!([{"reply":{"payload":{"note":format!(r"{path}\inputs\A.dat")}}}]);
    // The serialized frame escapes each backslash: the old search missed it.
    assert!(!serde_json::to_string(&frames).unwrap().contains(path));
    assert_eq!(leaked(&frames, &private), Some(path));
    assert_eq!(leaked(&json!({path: 1}), &private), Some(path));
    assert_eq!(
        leaked(&json!([{"note": r"C:\Users\other"}]), &private),
        None
    );
}

/// Replaces what differs between two identical sessions: lowercase hex
/// runs of 32 or 64 digits (instance nonces, references, fingerprints)
/// become numbered placeholders of the same length, the same value always
/// the same placeholder; RFC 3339 times become a fixed instant.
fn normalized(frames: &[Value]) -> Value {
    let mut names = BTreeMap::new();
    let text = serde_json::to_string(frames).unwrap();
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    // A trailing NUL flushes the last run; JSON text never contains one.
    for c in text.chars().chain(['\0']) {
        if hex(c) {
            run.push(c);
            continue;
        }
        if (run.len() == 32 || run.len() == 64) && !run.bytes().all(|b| b.is_ascii_digit()) {
            let count = names.len() + 1;
            let width = run.len();
            run = names
                .entry(std::mem::take(&mut run))
                .or_insert_with(|| format!("{count:0width$x}"))
                .clone();
        }
        out.push_str(&run);
        run.clear();
        if c != '\0' {
            out.push(c);
        }
    }
    let mut value: Value = serde_json::from_str(&out).unwrap();
    fix_times(&mut value);
    value
}
fn fix_times(value: &mut Value) {
    match value {
        Value::String(s) if rfc3339(s) => *s = "2026-01-01T00:00:00Z".into(),
        Value::Array(items) => items.iter_mut().for_each(fix_times),
        Value::Object(map) => map.values_mut().for_each(fix_times),
        _ => {}
    }
}
/// `YYYY-MM-DDTHH:MM:SS` then a fraction, `Z` or an offset.
fn rfc3339(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 20
        && b[..19].iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            _ => c.is_ascii_digit(),
        })
}
