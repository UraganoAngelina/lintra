//! M-FLUSSI-02: the Analisi workflow of the embedded SIOC profile through
//! the real IPC entry point, with the account's per-flow archive (D-09),
//! the remembered key (S-02), Full with automatic commit (author, 16/12),
//! LocalOnly that never commits, a missing trace, and the archive import
//! (D-10). No external bundle: the catalog is the embedded one.
//!
//! Expected values come from the profile and DEC-SIOC-HIST-02-A01, not from
//! the output: the empty January is the initial baseline, January with the
//! golden records adds one record per trace, February re-covers them, and a
//! March that omits the approved record of trace 3 is partial, so nothing
//! may be written for it. Data are the public synthetic SIOC golden records.
use super::*;
use std::{collections::BTreeSet, sync::Arc};

const TRACES: [&str; 3] = ["1", "2", "3"];
/// The layout of the golden records; the default is November 2026.
const SIOC_APRIL: &str = "2026-04-20.cross-run-monthly.1";

/// Golden records of traces 1–3; `empty` traces get no record.
fn rows(empty: &[&str]) -> BTreeMap<String, Vec<Vec<u8>>> {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/golden/cross-trace/sioc-referential/v1/valid");
    TRACES
        .iter()
        .map(|id| {
            let records = if empty.contains(id) {
                Vec::new()
            } else {
                fs::read(golden.join(format!("trace-{id}.dat")))
                    .unwrap()
                    .split(|b| *b == b'\n')
                    .filter(|line| !line.is_empty())
                    .map(<[u8]>::to_vec)
                    .collect()
            };
            ((*id).to_owned(), records)
        })
        .collect()
}

/// An app instance on the embedded catalog only, with the per-account root
/// provisioned in the private folder `local` (one folder per account).
fn embedded_state(files: &Files, local: &str) -> AppState {
    let state = AppState::new(false);
    #[cfg(target_os = "windows")]
    state
        .guards
        .resource_guard_ready
        .store(true, Ordering::Release);
    let local = files.private_dir(local);
    let _ = state
        .account
        .set(crate::account::AccountData::provision(&local));
    let account = state.account.get().and_then(|a| a.as_ref().ok());
    assert!(account.is_some(), "per-account root");
    let bundle = AnalysisBundle::merge(None, None).unwrap();
    *state.gate.lock().unwrap() = Some(Configuration::new(bundle).unwrap().with_account(account));
    state
}

impl<'a> App<'a> {
    /// The renderer's start, then the embedded entry of `flow`.
    fn embedded(
        files: &'a Files,
        transcript: &'a RefCell<Vec<Value>>,
        state: AppState,
        flow: &str,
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
        let entry = catalog["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["flow_id"] == flow && e["provenance"]["bundle_source"] == "embedded")
            .unwrap_or_else(|| panic!("{catalog}"))
            .clone();
        app.schema_ref = entry["schema_ref"].as_str().unwrap().to_owned();
        app
    }
    /// Another version of a flow, chosen in the list instead of the default.
    fn version(&mut self, flow: &str, version: &str) {
        let catalog = self.ok("catalog_page", json!({"schemaVersion":1,"offset":"0"}));
        let mut entries = catalog["entries"].as_array().unwrap().iter();
        let entry = entries.find(|e| e["flow_id"] == flow && e["schema_version"] == version);
        self.schema_ref = entry.unwrap()["schema_ref"].as_str().unwrap().to_owned();
    }
    /// One of the four flow-archive operations on the selected schema.
    fn flow_archive(&mut self, operation: &str) -> Value {
        let reply = self.ok(
            operation,
            json!({"schemaVersion":1,"schema_ref":self.schema_ref}),
        );
        if let Some(archive) = reply["state"]["archive"]["archive_ref"].as_str() {
            self.archive_ref = archive.to_owned();
        }
        reply
    }
    /// The schema selected in Analisi: its configuration, then the trace
    /// and parameter references by ID.
    fn analysis_select(&mut self) -> (String, BTreeMap<String, String>, BTreeMap<String, String>) {
        let selected = self.ok(
            "configuration_select",
            json!({"schemaVersion":1,"schema_ref":self.schema_ref,"encoding":"utf8"}),
        );
        let configuration = selected["configuration_ref"].as_str().unwrap().to_owned();
        let page = self.ok(
            "configuration_page",
            json!({"schemaVersion":1,"configuration_ref":configuration,"offset":"0"}),
        );
        let (mut traces, mut parameters) = (BTreeMap::new(), BTreeMap::new());
        for d in page["descriptors"].as_array().unwrap() {
            if d["kind"] == "trace" {
                traces.insert(
                    d["trace_id"].as_str().unwrap().to_owned(),
                    d["trace_ref"].as_str().unwrap().to_owned(),
                );
            } else {
                parameters.insert(
                    d["parameter_id"].as_str().unwrap().to_owned(),
                    d["parameter_ref"].as_str().unwrap().to_owned(),
                );
            }
        }
        (configuration, traces, parameters)
    }
    /// A prepared Analisi plan: the files of `rows` chosen natively and,
    /// for Full, the SIOC namespace and period of `month`.
    fn analysis_plan(
        &mut self,
        name: &str,
        trace: Option<&str>,
        month: u8,
        rows: &BTreeMap<String, Vec<Vec<u8>>>,
    ) -> String {
        let month = month.to_string();
        let params = [
            ("organisation_namespace", "integer", "1"),
            ("reporting_year", "integer", "2026"),
            ("reporting_month", "integer", month.as_str()),
        ];
        self.analysis_plan_with(name, trace, &params, rows, TRACES.len())
    }
    /// The same for any flow: `params` as (ID, kind, text), `traces` the
    /// number of traces of the profile.
    fn analysis_plan_with(
        &mut self,
        name: &str,
        trace: Option<&str>,
        params: &[(&str, &str, &str)],
        rows: &BTreeMap<String, Vec<Vec<u8>>>,
        trace_count: usize,
    ) -> String {
        let (configuration, traces, parameters) = self.analysis_select();
        let plan = self.ok(
            "plan_create",
            json!({"schemaVersion":1,"configuration_ref":configuration,
                "mode":if trace.is_some() {"local_only"} else {"full"},
                "trace_ref":trace.map(|t| traces[t].clone())}),
        );
        // Every accepted choice answers with the plan's new reference.
        let mut plan_ref = plan["plan_ref"].as_str().unwrap().to_owned();
        let folder = self.files.dir.path().join("inputs").join(name);
        fs::create_dir_all(&folder).unwrap();
        // From the last trace to the first: the order of the choices is not
        // the schema's, so it cannot pass for it (R1.5).
        for (id, records) in rows.iter().rev() {
            if trace.is_some_and(|t| t != id) {
                continue;
            }
            let path = folder.join(format!("{id}.dat"));
            let mut bytes = Vec::new();
            for record in records {
                bytes.extend(record);
                bytes.push(b'\n');
            }
            fs::write(&path, bytes).unwrap();
            self.operator.expect([Dialog::Input(path)]);
            let chosen = self.ok(
                "plan_input_choose",
                json!({"schemaVersion":1,"plan_ref":plan_ref,"trace_ref":traces[id]}),
            );
            plan_ref = chosen["plan_ref"].as_str().unwrap().to_owned();
        }
        if trace.is_none() {
            for (id, kind, text) in params {
                let set = self.ok(
                    "plan_parameter_set",
                    json!({"schemaVersion":1,"plan_ref":plan_ref,"parameter_ref":parameters[*id],
                        "value":{"schemaVersion":1,"kind":kind,"text":text}}),
                );
                plan_ref = set["plan_ref"].as_str().unwrap().to_owned();
            }
        }
        if rows.len() < trace_count && trace.is_none() {
            // A Full plan without every trace: the ordinary preflight may
            // refuse it already (SIOC); otherwise the start must (R1.6).
            let reply = self.frame(
                "plan_prepare",
                json!({"schemaVersion":1,"plan_ref":plan_ref}),
            );
            if reply["kind"] == "result" {
                let refused = self.ok(
                    "analysis_history_start",
                    json!({"schemaVersion":1,"plan_ref":plan_ref}),
                );
                assert_eq!(refused["rejection"], "traces_required", "{refused}");
            } else {
                assert_eq!(reply["error"]["code"], "IPC_INVALID_STATE", "{reply}");
            }
            return plan_ref;
        }
        let ready = self.ok(
            "plan_prepare",
            json!({"schemaVersion":1,"plan_ref":plan_ref}),
        );
        assert_eq!(ready["ready"], true, "{ready}");
        plan_ref
    }
    /// Full from Analisi: started on the historical engine, waited for and
    /// acknowledged as the run panel does; returns the job and the
    /// historical facts (`history_run_state`).
    fn analysis_full(&mut self, plan_ref: &str) -> (Value, Value) {
        // The ordinary engine never runs Full of a historical profile.
        assert_eq!(
            self.error(
                "validation_start",
                json!({"schemaVersion":1,"plan_ref":plan_ref,"mode":"full"})
            ),
            "IPC_INVALID_STATE"
        );
        let started = self.ok(
            "analysis_history_start",
            json!({"schemaVersion":1,"plan_ref":plan_ref}),
        );
        assert_eq!(started["rejection"], Value::Null, "{started}");
        let facts = self.until("history_run_state", json!({"schemaVersion":1}), |s| {
            s["phase"] == "finished"
        });
        (self.acknowledge(), facts)
    }
    /// The same, with the traces in the order the worker started them (R1.5),
    /// from the events of the run itself.
    fn analysis_full_traced(&mut self, plan_ref: &str) -> (Value, Value, Vec<String>) {
        let started = Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = started.clone();
        self.state
            .gate
            .lock()
            .unwrap()
            .as_mut()
            .unwrap()
            .jobs_mut()
            .set_probe(Arc::new(move |event| {
                if let lintra::ProgressEvent::TraceStarted { trace_id } = event {
                    seen.lock().unwrap().push(trace_id.0.clone());
                }
            }));
        let (job, facts) = self.analysis_full(plan_ref);
        let order = std::mem::take(&mut *started.lock().unwrap());
        (job, facts, order)
    }
    /// The traces of the job's report with their counts, in its order.
    fn by_trace(&mut self, job: &Value) -> Vec<(String, String)> {
        let overview = self.ok(
            "results_overview",
            json!({"schemaVersion":1,"run":job["run"]}),
        );
        overview["by_trace"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| {
                (
                    t["trace"]["text"].as_str().unwrap().to_owned(),
                    t["count"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    }
    /// Closes an instance whose account is not `local` or that ran nothing.
    fn finish(self) {
        assert!(self.operator.0.borrow().is_empty(), "unanswered dialogs");
        self.state.close();
        self.state.shutdown();
    }
    /// Approved revisions of organization 1, as (revision, submission).
    fn sioc_revisions(&mut self) -> Vec<(String, String)> {
        self.revisions_of(("organisation_namespace", "integer", "1"))
    }
    /// Approved revisions of the organization, as (revision, submission).
    fn revisions_of(&mut self, (id, kind, text): (&str, &str, &str)) -> Vec<(String, String)> {
        let page = self.ok(
            "history_read_snapshots",
            json!({"schemaVersion":1,"schema_ref":self.schema_ref,"archive_ref":self.archive_ref,
                "values":[{"schemaVersion":1,"parameter_id":id,
                    "value":{"schemaVersion":1,"kind":kind,"text":text}}],"after":null}),
        );
        assert_eq!(page["rejection"], Value::Null, "{page}");
        page["snapshots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                (
                    s["revision"].as_str().unwrap().to_owned(),
                    s["submission_id"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    }
}

/// The committed revision of an automatic commit, and its four files in the
/// folder of that very submission, `storico/approvazioni/<submission>` of the
/// account (S-05). `revisions` are the archive's (revision, submission).
fn committed(files: &Files, local: &str, facts: &Value, revisions: &[(String, String)]) -> String {
    assert_eq!(facts["decision"], "approved", "{facts}");
    assert_eq!(facts["approval"]["outcome"], "committed", "{facts}");
    assert_eq!(
        facts["approval"]["files"]["published_roles"],
        json!(["report", "summary", "audit", "audit_summary"])
    );
    let approvals = files
        .dir
        .path()
        .join(local)
        .join("Lintra/storico/approvazioni");
    let revision = facts["approval"]["revision"].as_str().unwrap().to_owned();
    let own: Vec<&String> = revisions
        .iter()
        .filter(|(r, _)| *r == revision)
        .map(|(_, submission)| submission)
        .collect();
    let [submission] = own[..] else {
        panic!("revision {revision} in {revisions:?}");
    };
    approval_files(&approvals.join(submission)).unwrap();
    revision
}

/// The folder holds the four files of an approval and nothing else, and the
/// two summaries say what they are. The two JSONL may be empty: a valid report,
/// a month without records.
fn approval_files(folder: &Path) -> Result<(), String> {
    let fault = |what: String| format!("{}: {what}", folder.display());
    let mut names: Vec<String> = fs::read_dir(folder)
        .map_err(|e| fault(e.to_string()))?
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    let expected = [
        "report.jsonl",
        "report.jsonl.audit-summary.json",
        "report.jsonl.audit.jsonl",
        "report.jsonl.summary.json",
    ];
    if names != expected {
        return Err(fault(format!("{names:?}")));
    }
    for (name, key, value) in [
        ("report.jsonl.summary.json", "result", "VALID"),
        (
            "report.jsonl.audit-summary.json",
            "phase",
            "historical_preview",
        ),
    ] {
        let content: Value =
            serde_json::from_slice(&fs::read(folder.join(name)).unwrap()).unwrap_or_default();
        if content[key] != value {
            return Err(fault(format!("{name}: {content}")));
        }
    }
    Ok(())
}

/// T-UR-167: files left by another approval, a missing file, a folder used
/// twice and an empty summary do not pass for the four files of an approval.
#[test]
fn the_four_approval_files_are_required_in_the_folder_of_the_approval() {
    let dir = tempfile::tempdir().unwrap();
    let all = [
        ("report.jsonl", ""),
        ("report.jsonl.summary.json", r#"{"result":"VALID"}"#),
        ("report.jsonl.audit.jsonl", ""),
        (
            "report.jsonl.audit-summary.json",
            r#"{"phase":"historical_preview"}"#,
        ),
    ];
    let write = |name: &str, without: &str| {
        let folder = dir.path().join(name);
        fs::create_dir(&folder).unwrap();
        for (file, content) in all.iter().filter(|(file, _)| *file != without) {
            fs::write(folder.join(file), content).unwrap();
        }
        folder
    };
    let first = write("first", "");
    approval_files(&first).unwrap();
    // The second approval left no folder, although the first one is whole.
    assert!(approval_files(&dir.path().join("second")).is_err());
    for (missing, _) in all {
        let folder = write(&format!("without-{missing}"), missing);
        assert!(approval_files(&folder).is_err(), "{missing}");
    }
    for summary in [
        "report.jsonl.summary.json",
        "report.jsonl.audit-summary.json",
    ] {
        let folder = write(&format!("empty-{summary}"), "");
        fs::write(folder.join(summary), "").unwrap();
        assert!(approval_files(&folder).is_err(), "{summary}");
    }
    fs::write(first.join("report-2.jsonl"), "").unwrap();
    assert!(approval_files(&first).is_err(), "a folder used twice");
}

#[test]
fn analysis_full_commits_by_itself_on_the_flow_archive_and_localonly_never_does() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), "SIOC");
    app.version("SIOC", SIOC_APRIL);
    let storico = files.dir.path().join("local/Lintra/storico");

    // D-09: without a key nothing is resolved, never an empty history.
    let resolved = app.flow_archive("history_archive_default");
    assert_eq!(resolved["state"]["rejection"], "key_missing", "{resolved}");
    // The key is chosen once; the account remembers where it is (S-02).
    app.operator.expect([Dialog::Key(files.key.clone())]);
    let loaded = app.ok(
        "history_key_choose",
        json!({"schemaVersion":1,"key_id":KEY_ID}),
    );
    assert_eq!(loaded["rejection"], Value::Null, "{loaded}");
    let settings: Value =
        serde_json::from_slice(&fs::read(storico.join("impostazioni.json")).unwrap()).unwrap();
    assert_eq!(settings["key_id"], KEY_ID);
    assert!(
        !fs::read(storico.join("impostazioni.json"))
            .unwrap()
            .windows(crate::history::preflight::fixture::KEY.len())
            .any(|w| w == crate::history::preflight::fixture::KEY),
        "the key bytes are never stored"
    );
    // No archive yet: an explicit error, no bootstrap.
    let missing = app.flow_archive("history_archive_default");
    assert_eq!(
        missing["state"]["rejection"], "archive_missing",
        "{missing}"
    );
    assert!(!storico.join("storico-sioc").exists());
    let created = app.flow_archive("history_archive_create_default");
    assert_eq!(created["state"]["rejection"], Value::Null, "{created}");
    assert_eq!(
        created["active"],
        json!({"schemaVersion":1,"flow_id":"SIOC","name":"storico-sioc","default":true})
    );
    assert!(storico.join("storico-sioc/lintra.db").is_file());
    // Created once: a second creation never overwrites it.
    let again = app.flow_archive("history_archive_create_default");
    assert_eq!(again["state"]["rejection"], "archive_exists", "{again}");
    app.flow_archive("history_archive_default");

    // A missing trace: refused before the run, nothing written (R1.6).
    let partial = app.analysis_plan("partial", None, 1, &{
        let mut two = rows(&TRACES);
        two.remove("3");
        two
    });
    assert_eq!(
        app.error(
            "analysis_history_start",
            json!({"schemaVersion":1,"plan_ref":partial})
        ),
        "IPC_STALE_CONTEXT",
        "an unprepared plan never starts"
    );

    // The empty January is the initial baseline: committed by itself.
    let plan = app.analysis_plan("initial", None, 1, &rows(&TRACES));
    let (job, facts) = app.analysis_full(&plan);
    assert_eq!(
        facts["outcome"]["cross_run"]["initial_baseline"], true,
        "{facts}"
    );
    assert_eq!(job["outcome"]["status"], "completed_valid", "{job}");
    let revisions = app.sioc_revisions();
    assert_eq!(committed(&files, "local", &facts, &revisions), "1");
    // January with the records, then February: one workflow each.
    let plan = app.analysis_plan("jan", None, 1, &rows(&[]));
    // R1.5: the worker reads the traces in the schema's order, whatever the
    // order the files were chosen in.
    let (_, facts, order) = app.analysis_full_traced(&plan);
    assert_eq!(order, TRACES, "SIOC execution order");
    assert_eq!(facts["outcome"]["completeness"], "complete", "{facts}");
    let revisions = app.sioc_revisions();
    assert_eq!(committed(&files, "local", &facts, &revisions), "2");
    let plan = app.analysis_plan("feb", None, 2, &rows(&[]));
    let (_, facts) = app.analysis_full(&plan);
    let revisions = app.sioc_revisions();
    assert_eq!(committed(&files, "local", &facts, &revisions), "3");

    // March omits the approved record of trace 3: partial, never written.
    let plan = app.analysis_plan("mar", None, 3, &rows(&["3"]));
    let (_, facts) = app.analysis_full(&plan);
    assert_eq!(facts["outcome"]["completeness"], "partial", "{facts}");
    assert_eq!(facts["outcome"]["approvable"], false, "{facts}");
    assert_eq!(facts["approval"], Value::Null, "{facts}");
    assert_eq!(facts["decision"], Value::Null, "{facts}");

    // R1.9 and R1.5: April with one error in trace 3 only (3.2 empty, a
    // field no other trace refers to; a changed key would also orphan the
    // records that refer to it). The traces run and are listed in the
    // profile's order, two separate facts; the error is trace 3's, the others
    // have none, and nothing is written.
    let mut april = rows(&[]);
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/SIOC");
    let broken = fs::read(fixtures.join("3/required.dat")).unwrap();
    april.insert("3".into(), vec![broken[..broken.len() - 1].to_vec()]);
    let plan = app.analysis_plan("apr", None, 4, &april);
    let (job, facts, order) = app.analysis_full_traced(&plan);
    assert_eq!(job["outcome"]["status"], "completed_invalid", "{job}");
    assert_eq!(facts["approval"], Value::Null, "{facts}");
    assert_eq!(order, TRACES, "SIOC execution order");
    assert_eq!(
        app.by_trace(&job),
        pairs(&[("1", "0"), ("2", "0"), ("3", "1")])
    );
    let overview = app.ok(
        "results_overview",
        json!({"schemaVersion":1,"run":job["run"]}),
    );
    assert_eq!(
        overview["by_code"][0]["code"]["text"], "E_REQUIRED_FIELD",
        "{overview}"
    );

    // LocalOnly runs its checks and never commits.
    let plan = app.analysis_plan("local", Some("1"), 4, &rows(&[]));
    app.ok(
        "validation_start",
        json!({"schemaVersion":1,"plan_ref":plan,"mode":"local_only"}),
    );
    let job = app.acknowledge();
    assert_eq!(job["outcome"]["status"], "completed_valid", "{job}");
    let revisions = app.sioc_revisions();
    assert_eq!(revisions.len(), 3, "{revisions:?}");
    assert!(
        revisions
            .iter()
            .all(|(_, s)| s.starts_with("analisi-sioc-"))
    );
    app.close();

    // A restart: the key comes back by itself, the flow's archive with it.
    let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), "SIOC");
    app.version("SIOC", SIOC_APRIL);
    let state = app.ok("history_archive_state", json!({"schemaVersion":1}));
    assert_eq!(state["key"]["key_id"], KEY_ID, "{state}");
    let resolved = app.flow_archive("history_archive_default");
    assert_eq!(resolved["state"]["rejection"], Value::Null, "{resolved}");
    assert_eq!(resolved["active"]["name"], "storico-sioc");
    assert_eq!(app.sioc_revisions().len(), 3);

    // D-10: a verified backup of this archive, then imported by another
    // account that has no archive yet.
    let backup = app.ok(
        "history_archive_backup",
        json!({"schemaVersion":2,"archive_ref":app.archive_ref}),
    );
    let name = backup["backup"]["name"].as_str().unwrap().to_owned();
    let backup = files.dir.path().join("local/Lintra/backups").join(name);
    app.finish();
    let mut other = App::embedded(&files, &transcript, embedded_state(&files, "other"), "SIOC");
    other.version("SIOC", SIOC_APRIL);
    other.operator.expect([Dialog::Key(files.key.clone())]);
    other.ok(
        "history_key_choose",
        json!({"schemaVersion":1,"key_id":KEY_ID}),
    );
    // A SIOC archive is never imported as CAD's.
    let sioc = std::mem::take(&mut other.schema_ref);
    let catalog = other.ok("catalog_page", json!({"schemaVersion":1,"offset":"0"}));
    other.schema_ref = catalog["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["flow_id"] == "CAD")
        .unwrap()["schema_ref"]
        .as_str()
        .unwrap()
        .to_owned();
    other.operator.expect([Dialog::Archive(backup.clone())]);
    let wrong = other.flow_archive("history_archive_import");
    assert_eq!(wrong["state"]["rejection"], "archive_other_flow", "{wrong}");
    assert_eq!(wrong["imported"], Value::Null);
    other.schema_ref = sioc;
    let other_storico = files.dir.path().join("other/Lintra/storico");
    assert!(!other_storico.join("storico-cad").exists());
    assert!(
        fs::read_dir(&other_storico).unwrap().all(|e| !e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with('.')),
        "no staging left"
    );
    // T-UR-086: a folder reached through a link is refused before the question.
    #[cfg(unix)]
    {
        let alias = files.dir.path().join("alias");
        std::os::unix::fs::symlink(&backup, &alias).unwrap();
        let parent = files.dir.path().join("alias-parent");
        std::os::unix::fs::symlink(backup.parent().unwrap(), &parent).unwrap();
        for link in [alias, parent.join(backup.file_name().unwrap())] {
            other.operator.expect([Dialog::Archive(link)]);
            let refused = other.flow_archive("history_archive_import");
            assert_eq!(refused["state"]["rejection"], "archive_unsafe", "{refused}");
            assert_eq!(refused["imported"], Value::Null);
        }
        assert!(!other_storico.join("storico-sioc").exists());
    }
    // Declined: nothing is written.
    other
        .operator
        .expect([Dialog::Archive(backup.clone()), Dialog::Import(false)]);
    let declined = other.flow_archive("history_archive_import");
    assert_eq!(
        declined["state"]["rejection"], "import_declined",
        "{declined}"
    );
    assert!(!other_storico.join("storico-sioc").exists());
    // Confirmed: shown what it holds, then active without a restart.
    other
        .operator
        .expect([Dialog::Archive(backup.clone()), Dialog::Import(true)]);
    let imported = other.flow_archive("history_archive_import");
    assert_eq!(imported["state"]["rejection"], Value::Null, "{imported}");
    assert_eq!(imported["active"]["name"], "storico-sioc");
    let lines = &imported["imported"]["lines"];
    assert_eq!(
        lines[0]["organization"], "organisation_namespace=1",
        "{imported}"
    );
    assert_eq!(lines[0]["revisions"], "3");
    assert_eq!(imported["imported"]["line_count"], "1");
    // IR-05: the periods are told apart, in the question and in the answer.
    assert_eq!(
        lines[0]["periods"],
        json!(["2026-01", "2026-01", "2026-02"]),
        "{imported}"
    );
    assert_eq!(
        lines[0]["records"], "6",
        "empty January, then three records twice"
    );
    assert_eq!(imported["imported"]["replaced"], Value::Null);
    let shown = other.operator.1.borrow().last().unwrap().clone();
    assert!(
        shown.contains(
            "organisation_namespace=1: 3 revisioni, 6 record, periodi 2026-01, 2026-01, 2026-02"
        ),
        "{shown}"
    );
    assert_eq!(other.sioc_revisions().len(), 3);
    // March, now on the imported archive: it continues, no new bootstrap.
    let plan = other.analysis_plan("mar-import", None, 3, &rows(&[]));
    let (_, facts) = other.analysis_full(&plan);
    assert_eq!(
        facts["outcome"]["cross_run"]["initial_baseline"], false,
        "{facts}"
    );
    let revisions = other.sioc_revisions();
    assert_eq!(committed(&files, "other", &facts, &revisions), "4");
    // Importing again over it: the current archive is kept, renamed.
    let before = fs::read(other_storico.join("storico-sioc/lintra.db")).unwrap();
    other
        .operator
        .expect([Dialog::Archive(backup.clone()), Dialog::Import(true)]);
    let replaced = other.flow_archive("history_archive_import");
    let kept = replaced["imported"]["replaced"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(kept.starts_with("storico-sioc-sostituito-"), "{replaced}");
    assert_eq!(
        fs::read(other_storico.join(&kept).join("lintra.db")).unwrap(),
        before
    );
    assert_eq!(other.sioc_revisions().len(), 3);
    let sioc_only = fs::read(other_storico.join("storico-sioc/lintra.db")).unwrap();
    other.finish();
    let kept = other_storico.join(kept);
    interrupted_imports(&files, &transcript, &backup, &kept, &sioc_only);
}

/// T-UR-120, T-UR-121, T-UR-122: an import that cannot complete its two
/// renames never leaves the flow without its archive nor offers to create an
/// empty one, and an archive that could not be remembered is said.
fn interrupted_imports(
    files: &Files,
    transcript: &RefCell<Vec<Value>>,
    backup: &Path,
    longer: &Path,
    before: &[u8],
) {
    let failing = |calls: &[bool]| {
        crate::history::preflight::FAILING_RENAMES
            .with_borrow_mut(|next| *next = calls.iter().copied().collect());
    };
    let storico = files.dir.path().join("other/Lintra/storico");
    let database = storico.join("storico-sioc/lintra.db");
    fs::write(&database, before).unwrap();
    let copies = || {
        let mut copies: Vec<PathBuf> = fs::read_dir(&storico)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.to_string_lossy().contains("storico-sioc-importato-"))
            .collect();
        copies.sort();
        copies
    };
    let staged = || copies().len();
    let start = || {
        let mut app = App::embedded(files, transcript, embedded_state(files, "other"), "SIOC");
        app.version("SIOC", SIOC_APRIL);
        app
    };
    let import = |app: &mut App| {
        app.operator
            .expect([Dialog::Archive(backup.to_owned()), Dialog::Import(true)]);
        app.flow_archive("history_archive_import")
    };
    let mut app = start();
    // The first or the second rename fails: the previous archive is in use.
    for calls in [&[true][..], &[false, true]] {
        failing(calls);
        let refused = import(&mut app);
        assert_eq!(refused["state"]["rejection"], "archive_busy", "{refused}");
        assert_eq!(refused["active"]["name"], "storico-sioc", "{refused}");
        assert_eq!(refused["imported"], Value::Null);
        assert_eq!(fs::read(&database).unwrap(), before);
        assert_eq!(staged(), 0);
        // The replaced copies are named to the second.
        std::thread::sleep(Duration::from_millis(1100));
    }
    // The previous archive cannot be put back either: said, not hidden.
    failing(&[false, true, true]);
    let stuck = import(&mut app);
    assert_eq!(stuck["state"]["rejection"], "import_interrupted", "{stuck}");
    assert_eq!(stuck["active"], Value::Null);
    assert!(!database.exists());
    assert_eq!(staged(), 1);
    // Still not possible: no operation takes the flow for a new one.
    failing(&[true, true]);
    for operation in ["history_archive_default", "history_archive_create_default"] {
        let blocked = app.flow_archive(operation);
        assert_eq!(
            blocked["state"]["rejection"], "import_interrupted",
            "{blocked}"
        );
        assert!(!database.exists());
    }
    app.finish();
    // The next start finds the same folders and recovers the archive, once.
    let mut app = start();
    let recovered = app.flow_archive("history_archive_default");
    assert_eq!(
        recovered["state"]["rejection"], "import_undone",
        "{recovered}"
    );
    assert_eq!(recovered["active"]["name"], "storico-sioc", "{recovered}");
    assert_eq!(fs::read(&database).unwrap(), before);
    // IR-09: the copy, here as the import left it, is kept too.
    let revisions = |root: &Path| {
        let key = lintra::FilePersistenceKeyProvider::load(KEY_ID, &files.key).unwrap();
        lintra::SQLitePersistenceAdapter::open(root, Some(KEY_ID), &key)
            .unwrap()
            .verify_history()
            .unwrap()
            .revisions
    };
    assert_eq!(staged(), 1);
    assert_eq!(revisions(&copies()[0]), 3);
    let again = app.flow_archive("history_archive_default");
    assert_eq!(again["state"]["rejection"], Value::Null, "{again}");
    std::thread::sleep(Duration::from_millis(1100));

    // IR-09: another program approves a revision in the copy while the import
    // asks. Neither installed nor removed, whatever the answer.
    let written = fs::read(longer.join("lintra.db")).unwrap();
    for (left, answer) in [(2, true), (3, false)] {
        let (storico, written) = (storico.clone(), written.clone());
        let approve = move || {
            let copy = fs::read_dir(storico)
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| p.to_string_lossy().contains("storico-sioc-importato-"))
                .max()
                .unwrap();
            fs::write(copy.join("lintra.db"), written).unwrap();
        };
        app.operator.expect([
            Dialog::Archive(backup.to_owned()),
            Dialog::ImportAfter(Box::new(approve), answer),
        ]);
        let kept = app.flow_archive("history_archive_import");
        assert_eq!(kept["state"]["rejection"], "import_left", "{kept}");
        assert_eq!(kept["active"]["name"], "storico-sioc", "{kept}");
        assert_eq!(fs::read(&database).unwrap(), before);
        assert_eq!(staged(), left);
        assert_eq!(revisions(copies().last().unwrap()), 4);
        std::thread::sleep(Duration::from_millis(1100));
    }

    // T-UR-122: another archive is remembered, then the settings cannot be
    // written: the import is active now and says it is not remembered.
    app.operator.expect([Dialog::Archive(backup.to_owned())]);
    let chosen = app.flow_archive("history_archive_select");
    assert_eq!(chosen["active"]["default"], false, "{chosen}");
    let taken = storico.join("impostazioni.json.tmp");
    fs::create_dir(&taken).unwrap();
    let imported = import(&mut app);
    assert_eq!(
        imported["state"]["rejection"], "settings_unsaved",
        "{imported}"
    );
    assert_eq!(imported["active"]["default"], true, "{imported}");
    assert_ne!(imported["imported"], Value::Null);
    app.finish();
    let mut app = start();
    let resolved = app.flow_archive("history_archive_default");
    assert_eq!(resolved["active"]["default"], false, "{resolved}");
    // The same for a new default archive; once written, it is remembered.
    fs::rename(storico.join("storico-sioc"), storico.join("altrove")).unwrap();
    let created = app.flow_archive("history_archive_create_default");
    assert_eq!(
        created["state"]["rejection"], "settings_unsaved",
        "{created}"
    );
    assert_eq!(created["active"]["default"], true, "{created}");
    fs::remove_dir(&taken).unwrap();
    std::thread::sleep(Duration::from_millis(1100));
    let imported = import(&mut app);
    assert_eq!(imported["state"]["rejection"], Value::Null, "{imported}");
    app.finish();
    let mut app = start();
    let resolved = app.flow_archive("history_archive_default");
    assert_eq!(resolved["active"]["default"], true, "{resolved}");

    // IR-06: another archive is remembered. While the interrupted one cannot be
    // put back, the flow does not fall back on it: not by itself, not by choice,
    // not for a run of Analisi or of Storico.
    std::thread::sleep(Duration::from_millis(1100));
    let plan = app.analysis_plan("interrotto", None, 3, &rows(&TRACES));
    app.operator.expect([Dialog::Archive(backup.to_owned())]);
    let chosen = app.flow_archive("history_archive_select");
    assert_eq!(chosen["active"]["default"], false, "{chosen}");
    let remembered = fs::read(backup.join("lintra.db")).unwrap();
    let replaced = fs::read(&database).unwrap();
    failing(&[false, true, true]);
    let stuck = import(&mut app);
    assert_eq!(stuck["state"]["rejection"], "import_interrupted", "{stuck}");
    failing(&[true; 9]);
    // The archive chosen without a flow is held, but not used for this one:
    // not checked nor read (IR-06a). It holds four revisions; the flow's own,
    // three.
    let generic = |app: &mut App| {
        app.operator.expect([Dialog::Archive(longer.to_owned())]);
        let held = app.ok("history_archive_choose", json!({"schemaVersion":1}));
        assert_eq!(held["rejection"], Value::Null, "{held}");
        app.archive_ref = held["archive"]["archive_ref"].as_str().unwrap().to_owned();
    };
    let organisation = json!([{"schemaVersion":1,"parameter_id":"organisation_namespace",
        "value":{"schemaVersion":1,"kind":"integer","text":"1"}}]);
    let read = |app: &mut App, operation: &str, (key, value): (&str, Value)| {
        let mut payload = json!({"schemaVersion":1,"schema_ref":app.schema_ref,
            "archive_ref":app.archive_ref,"values":organisation});
        payload[key] = value;
        app.ok(operation, payload)
    };
    let reads = [
        ("history_namespace_check", ("submission_id", json!("x"))),
        ("history_read_snapshots", ("after", Value::Null)),
        ("history_read_diff", ("revision", json!("1"))),
        ("history_read_record", ("trace_id", json!("1"))),
    ];
    generic(&mut app);
    for (operation, field) in reads {
        let refused = read(&mut app, operation, field);
        let reason = match operation {
            "history_read_record" => &refused["reason"],
            _ => &refused["rejection"],
        };
        assert_eq!(reason, "import_interrupted", "{operation}: {refused}");
        assert!(refused.get("snapshots").is_none_or(Value::is_null));
        let now = app.ok("history_archive_state", json!({"schemaVersion":1}));
        assert_eq!(now["archive"]["archive_ref"], app.archive_ref, "{now}");
        assert!(!database.exists());
    }
    // It stays held, and good for a layout with nothing to put back.
    app.version("SIOC", "2026-11.runtime-candidate.1");
    let other = read(&mut app, "history_read_snapshots", ("after", Value::Null));
    assert_eq!(other["rejection"], Value::Null, "{other}");
    app.version("SIOC", SIOC_APRIL);
    let held = app.archive_ref.clone();
    let input = files.dir.path().join("interrotto.dat");
    fs::write(&input, b"").unwrap();
    app.operator.expect([Dialog::Input(input)]);
    app.ok(
        "history_input_choose",
        json!({"schemaVersion":1,"schema_ref":app.schema_ref,"trace_id":"1"}),
    );
    let refused = app.ok(
        "history_run_start",
        json!({"schemaVersion":1,"schema_ref":app.schema_ref,"archive_ref":held,
            "submission_id":"interrotto","values":[],"reference_policy":"strict"}),
    );
    assert_eq!(refused["rejection"], "import_interrupted", "{refused}");
    for operation in ["history_archive_default", "history_archive_select"] {
        // No folder is asked for: the operator would find no dialog scripted.
        let blocked = app.flow_archive(operation);
        assert_eq!(
            blocked["state"]["rejection"], "import_interrupted",
            "{blocked}"
        );
        assert_eq!(blocked["active"], Value::Null, "{blocked}");
        assert_eq!(blocked["state"]["archive"], Value::Null, "{blocked}");
    }
    let refused = app.ok(
        "analysis_history_start",
        json!({"schemaVersion":1,"plan_ref":plan}),
    );
    assert_eq!(refused["rejection"], "import_interrupted", "{refused}");
    failing(&[]);
    // IR-09: a revision is approved in the copy, then the application restarts.
    // Neither folder of the import is an archive to open until it is undone.
    let copy = copies().pop().unwrap();
    fs::write(copy.join("lintra.db"), &written).unwrap();
    app.finish();
    let mut app = start();
    let set_aside = copy.to_string_lossy().replace("-importato", "-sostituito");
    for pending in [copy.clone(), PathBuf::from(set_aside)] {
        assert!(pending.is_dir());
        app.operator.expect([Dialog::Archive(pending)]);
        let refused = app.ok("history_archive_choose", json!({"schemaVersion":1}));
        assert_eq!(refused["rejection"], "archive_busy", "{refused}");
        assert_eq!(refused["archive"], Value::Null, "{refused}");
    }
    // A read can be what puts it back. The archive chosen by hand is then read
    // as asked, and the news waits for the flow's next answer.
    generic(&mut app);
    let page = read(&mut app, "history_read_snapshots", ("after", Value::Null));
    assert_eq!(page["rejection"], Value::Null, "{page}");
    assert_eq!(page["generation"], "4", "{page}");
    assert_eq!(fs::read(&database).unwrap(), replaced);
    // Said once, and the remembered archive is the active one again.
    let recovered = app.flow_archive("history_archive_default");
    assert_eq!(
        recovered["state"]["rejection"], "import_undone",
        "{recovered}"
    );
    assert_eq!(recovered["active"]["default"], false, "{recovered}");
    assert_eq!(app.sioc_revisions().len(), 3);
    assert_eq!(fs::read(&database).unwrap(), replaced);
    assert_eq!(fs::read(backup.join("lintra.db")).unwrap(), remembered);
    let again = app.flow_archive("history_archive_default");
    assert_eq!(again["state"]["rejection"], Value::Null, "{again}");
    // Both histories are there, and the copy can now be chosen.
    assert_eq!(revisions(&storico.join("storico-sioc")), 3);
    app.operator.expect([Dialog::Archive(copy)]);
    let chosen = app.flow_archive("history_archive_select");
    assert_eq!(chosen["state"]["rejection"], Value::Null, "{chosen}");
    assert_eq!(app.sioc_revisions().len(), 4);
    app.finish();
}

/// CAD from Analisi (D-07): the first quarter of ULSS 501, complete and
/// valid, is committed by itself as the namespace's first snapshot; a
/// reevaluation-only file of ULSS 502 is Unknown (an event without origin),
/// so nothing is written for it; a plan without B2 is never prepared.
/// The 2024-06 layout then uses its own archive: neither sees the other's
/// quarters, and an archive of one is never imported as the other's.
#[test]
fn analysis_full_of_cad_commits_the_first_quarter_and_never_an_unknown_one() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), "CAD");
    app.operator.expect([Dialog::Key(files.key.clone())]);
    app.ok(
        "history_key_choose",
        json!({"schemaVersion":1,"key_id":KEY_ID}),
    );
    let created = app.flow_archive("history_archive_create_default");
    assert_eq!(
        created["active"]["name"], "storico-cad-2026-11",
        "{created}"
    );
    let params = |unit: &'static str| {
        [
            ("sending_ulss", "text", unit),
            ("year", "integer", "2026"),
            ("quarter", "integer", "1"),
        ]
    };
    let mut without_b2 = cad83::adi_rows(&cad83::rows("501", 1));
    without_b2.remove("B2");
    app.analysis_plan_with("cad-partial", None, &params("501"), &without_b2, 5);
    let first = cad83::adi_rows(&cad83::rows("501", 1));
    let plan = app.analysis_plan_with("cad-501", None, &params("501"), &first, 5);
    let (job, facts, order) = app.analysis_full_traced(&plan);
    assert_eq!(job["outcome"]["status"], "completed_valid", "{job}");
    assert_eq!(facts["outcome"]["completeness"], "complete", "{facts}");
    // R1.5, as for SIOC: the run's order, then the report's list.
    let schema = ["A", "B1", "B2", "C", "D"];
    assert_eq!(order, schema, "CAD execution order");
    assert_eq!(app.by_trace(&job), pairs(&schema.map(|t| (t, "0"))));
    let revisions = app.revisions("501");
    assert_eq!(committed(&files, "local", &facts, &revisions), "1");
    let plan = app.analysis_plan_with(
        "cad-502",
        None,
        &params("502"),
        &cad83::adi_rows(&reevaluation_only("502", 1, "01032026")),
        5,
    );
    let (_, facts) = app.analysis_full(&plan);
    assert_eq!(facts["outcome"]["completeness"], "partial", "{facts}");
    assert_eq!(facts["approval"], Value::Null, "{facts}");
    let revisions = app.revisions("501");
    assert_eq!(revisions.len(), 1, "{revisions:?}");
    assert!(revisions[0].1.starts_with("analisi-cad-"), "{revisions:?}");
    assert!(app.revisions("502").is_empty());

    let adi = app.schema_ref.clone();
    app.version("CAD", "2024-06.runtime-candidate.2");
    let missing = app.flow_archive("history_archive_default");
    assert_eq!(
        missing["state"]["rejection"], "archive_missing",
        "{missing}"
    );
    let created = app.flow_archive("history_archive_create_default");
    assert_eq!(created["active"]["name"], "storico-cad", "{created}");
    let plan = app.analysis_plan_with("cad-old", None, &params("501"), &cad83::rows("501", 1), 5);
    let (_, facts) = app.analysis_full(&plan);
    let old = app.revisions("501");
    assert_eq!(committed(&files, "local", &facts, &old), "1");
    assert_eq!(app.revisions("501").len(), 1);
    let backup = app.ok(
        "history_archive_backup",
        json!({"schemaVersion":2,"archive_ref":app.archive_ref}),
    );
    let name = backup["backup"]["name"].as_str().unwrap();
    let backup = files.dir.path().join("local/Lintra/backups").join(name);
    app.schema_ref = adi;
    app.operator.expect([Dialog::Archive(backup)]);
    let wrong = app.flow_archive("history_archive_import");
    assert_eq!(wrong["state"]["rejection"], "archive_other_flow", "{wrong}");
    let resolved = app.flow_archive("history_archive_default");
    assert_eq!(
        resolved["active"]["name"], "storico-cad-2026-11",
        "{resolved}"
    );
    assert_eq!(app.revisions("501"), revisions);
    app.close();
}

/// SIAR from Analisi, the same cycle as CAD: complete and valid quarters are
/// committed one after the other on the flow's own archive; a plan without
/// one trace is never prepared and an invalid quarter writes nothing.
#[test]
fn analysis_full_of_siar_commits_each_valid_quarter() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), "SIAR");
    app.operator.expect([Dialog::Key(files.key.clone())]);
    app.ok(
        "history_key_choose",
        json!({"schemaVersion":1,"key_id":KEY_ID}),
    );
    let created = app.flow_archive("history_archive_create_default");
    assert_eq!(created["active"]["name"], "storico-siar", "{created}");
    let params = |quarter: &'static str| {
        [
            ("sending_ulss", "text", "503"),
            ("year", "integer", "2027"),
            ("quarter", "integer", quarter),
        ]
    };
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/SIAR");
    let rows = |case: &str| -> BTreeMap<String, Vec<Vec<u8>>> {
        ["A", "B", "C"]
            .map(|trace| {
                let bytes = fs::read(fixtures.join(trace).join(format!("{case}.dat"))).unwrap();
                (
                    trace.to_owned(),
                    vec![bytes.strip_suffix(b"\n").unwrap().to_vec()],
                )
            })
            .into()
    };
    let mut without_c = rows("valid");
    without_c.remove("C");
    app.analysis_plan_with("siar-partial", None, &params("1"), &without_c, 3);
    for quarter in ["1", "2"] {
        let name = format!("siar-{quarter}");
        let plan = app.analysis_plan_with(&name, None, &params(quarter), &rows("valid"), 3);
        let (job, facts) = app.analysis_full(&plan);
        assert_eq!(job["outcome"]["status"], "completed_valid", "{job}");
        assert_eq!(facts["outcome"]["completeness"], "complete", "{facts}");
        let revisions = app.revisions("503");
        assert_eq!(committed(&files, "local", &facts, &revisions), quarter);
    }
    let plan = app.analysis_plan_with("siar-bad", None, &params("3"), &rows("length"), 3);
    let (job, facts) = app.analysis_full(&plan);
    assert_eq!(job["outcome"]["status"], "completed_invalid", "{job}");
    assert_eq!(facts["approval"], Value::Null, "{facts}");
    let revisions = app.revisions("503");
    assert_eq!(revisions.len(), 2, "{revisions:?}");
    assert!(
        revisions
            .iter()
            .all(|(_, s)| s.starts_with("analisi-siar-"))
    );
    app.close();
}

/// SIOC November 2026, the default version: its own archive, born from the empty
/// January, then a month committed by itself. The April layout keeps
/// `storico-sioc`, and an archive of one is never imported as the other's.
#[test]
fn analysis_full_of_sioc_november_2026_uses_its_own_archive() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), "SIOC");
    app.operator.expect([Dialog::Key(files.key.clone())]);
    app.ok(
        "history_key_choose",
        json!({"schemaVersion":1,"key_id":KEY_ID}),
    );
    let created = app.flow_archive("history_archive_create_default");
    let name = "storico-sioc-2026-11";
    assert_eq!(created["active"]["name"], name, "{created}");
    let params = [
        ("organisation_namespace", "integer", "1"),
        ("reporting_year", "integer", "2027"),
        ("reporting_month", "integer", "1"),
    ];
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/SIOC/2026-11");
    let january: BTreeMap<String, Vec<Vec<u8>>> = TRACES
        .map(|trace| {
            let bytes = fs::read(fixtures.join(trace).join("valid.dat")).unwrap();
            let row = bytes.strip_suffix(b"\n").unwrap().to_vec();
            (trace.to_owned(), vec![row])
        })
        .into();
    for (label, records, revision) in [("vuoto", rows(&TRACES), "1"), ("gennaio", january, "2")] {
        let plan = app.analysis_plan_with(label, None, &params, &records, 3);
        let (job, facts) = app.analysis_full(&plan);
        assert_eq!(job["outcome"]["status"], "completed_valid", "{job}");
        assert_eq!(facts["outcome"]["completeness"], "complete", "{facts}");
        let revisions = app.sioc_revisions();
        assert_eq!(committed(&files, "local", &facts, &revisions), revision);
    }

    // An import stopped between its renames is undone in this archive's own
    // folder by the next one, which then replaces it and says so.
    let backup = app.ok(
        "history_archive_backup",
        json!({"schemaVersion":2,"archive_ref":app.archive_ref}),
    );
    let backup = backup["backup"]["name"].as_str().unwrap().to_owned();
    let backups = files.dir.path().join("local/Lintra/backups");
    let backup = backups.join(backup);
    crate::history::preflight::FAILING_RENAMES
        .with_borrow_mut(|next| *next = [false, true, true].into());
    let mut import = || {
        app.operator
            .expect([Dialog::Archive(backup.clone()), Dialog::Import(true)]);
        app.flow_archive("history_archive_import")
    };
    let stuck = import();
    assert_eq!(stuck["state"]["rejection"], "import_interrupted", "{stuck}");
    // The replaced copies are named to the second.
    std::thread::sleep(Duration::from_millis(1100));
    let done = import();
    let replaced = done["imported"]["replaced"].as_str().unwrap_or_default();
    assert!(
        replaced.starts_with(&format!("{name}-sostituito-")),
        "{done}"
    );
    assert_eq!(done["active"]["name"], name, "{done}");
    // IR-07: the import done now leaves nothing to repeat, here or elsewhere;
    // the copy of the interrupted one was named in the question.
    let shown = app.operator.1.borrow().last().unwrap().clone();
    assert!(
        shown.contains("Un import precedente si era interrotto"),
        "{shown}"
    );
    assert_eq!(done["state"]["rejection"], Value::Null, "{done}");
    let quiet = app.flow_archive("history_archive_default");
    assert_eq!(quiet["state"]["rejection"], Value::Null, "{quiet}");

    app.version("SIOC", SIOC_APRIL);
    let missing = app.flow_archive("history_archive_default");
    assert_eq!(
        missing["state"]["rejection"], "archive_missing",
        "{missing}"
    );
    let created = app.flow_archive("history_archive_create_default");
    assert_eq!(created["active"]["name"], "storico-sioc", "{created}");
    assert_eq!(created["state"]["rejection"], Value::Null, "{created}");
    let plan = app.analysis_plan("aprile", None, 1, &rows(&TRACES));
    let (_, facts) = app.analysis_full(&plan);
    let revisions = app.sioc_revisions();
    assert_eq!(committed(&files, "local", &facts, &revisions), "1");
    let backup = app.ok(
        "history_archive_backup",
        json!({"schemaVersion":2,"archive_ref":app.archive_ref}),
    );
    let backup = backup["backup"]["name"].as_str().unwrap().to_owned();
    let backup = files.dir.path().join("local/Lintra/backups").join(backup);
    app.version("SIOC", "2026-11.runtime-candidate.1");
    app.operator.expect([Dialog::Archive(backup)]);
    let wrong = app.flow_archive("history_archive_import");
    assert_eq!(wrong["state"]["rejection"], "archive_other_flow", "{wrong}");
    let resolved = app.flow_archive("history_archive_default");
    assert_eq!(resolved["active"]["name"], name, "{resolved}");
    assert_eq!(app.sioc_revisions().len(), 2);

    // IR-07: undone by a read here, it is not said to the April layout.
    let held = app.ok(
        "history_archive_backup",
        json!({"schemaVersion":2,"archive_ref":app.archive_ref}),
    );
    let held = backups.join(held["backup"]["name"].as_str().unwrap());
    std::thread::sleep(Duration::from_millis(1100));
    crate::history::preflight::FAILING_RENAMES
        .with_borrow_mut(|next| *next = [false, true, true].into());
    app.operator
        .expect([Dialog::Archive(held.clone()), Dialog::Import(true)]);
    let stuck = app.flow_archive("history_archive_import");
    assert_eq!(stuck["state"]["rejection"], "import_interrupted", "{stuck}");
    app.operator.expect([Dialog::Archive(held)]);
    let chosen = app.ok("history_archive_choose", json!({"schemaVersion":1}));
    app.archive_ref = chosen["archive"]["archive_ref"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(app.sioc_revisions().len(), 2);
    app.version("SIOC", SIOC_APRIL);
    let april = app.flow_archive("history_archive_default");
    assert_eq!(april["state"]["rejection"], Value::Null, "{april}");
    app.version("SIOC", "2026-11.runtime-candidate.1");
    // IR-10: an import given up at the picker is an answer too.
    app.operator.expect([Dialog::NoArchive]);
    for (operation, said) in [
        ("history_archive_import", json!("import_undone")),
        ("history_archive_default", Value::Null),
    ] {
        let here = app.flow_archive(operation);
        assert_eq!(here.get("imported").unwrap_or(&Value::Null), &Value::Null);
        assert_eq!(here["state"]["rejection"], said, "{here}");
    }
    let here = app.flow_archive("history_archive_default");
    assert_eq!(here["active"]["name"], name, "{here}");
    app.close();
}

/// HOSPICE (author, 23/12): the operator gives company, year and quarter; a key
/// is unique across quarters, and no empty submission has to come first.
#[test]
fn analysis_full_of_hospice_refuses_a_key_of_another_quarter() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::embedded(
        &files,
        &transcript,
        embedded_state(&files, "local"),
        "HOSPICE",
    );
    app.operator.expect([Dialog::Key(files.key.clone())]);
    app.ok(
        "history_key_choose",
        json!({"schemaVersion":1,"key_id":KEY_ID}),
    );
    let created = app.flow_archive("history_archive_create_default");
    assert_eq!(created["active"]["name"], "storico-hospice", "{created}");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/HOSPICE");
    let first: BTreeMap<String, Vec<Vec<u8>>> = ["1", "2"]
        .map(|trace| {
            let bytes = fs::read(fixtures.join(trace).join("valid.dat")).unwrap();
            let row = bytes.strip_suffix(b"\n").unwrap().to_vec();
            (trace.to_owned(), vec![row])
        })
        .into();
    // A trace left out in Storico: refused as for a monthly flow, with no
    // consent to ask for, since the core would refuse it.
    let input = files.dir.path().join("solo-1.dat");
    fs::write(&input, b"").unwrap();
    app.operator.expect([Dialog::Input(input)]);
    app.ok(
        "history_input_choose",
        json!({"schemaVersion":1,"schema_ref":app.schema_ref,"trace_id":"1"}),
    );
    let values = [
        ("azienda", "text", "050503"),
        ("anno", "integer", "2027"),
        ("trimestre", "integer", "1"),
    ]
    .map(|(id, kind, text)| {
        json!({"schemaVersion":1,"parameter_id":id,
            "value":{"schemaVersion":1,"kind":kind,"text":text}})
    });
    let refused = app.ok(
        "history_run_start",
        json!({"schemaVersion":1,"schema_ref":app.schema_ref,"archive_ref":app.archive_ref,
            "submission_id":"solo-1","values":values,"reference_policy":"strict"}),
    );
    assert_eq!(refused["rejection"], "traces_required", "{refused}");
    // The same stay discharged in April, field 43 at byte 136.
    let mut second = first.clone();
    second.get_mut("2").unwrap()[0][135..143].copy_from_slice(b"02042027");
    for (label, quarter, records, reused) in [
        ("primo", "1", &first, "0"),
        ("secondo", "2", &second, "1"),
        ("primo-di-nuovo", "1", &first, "0"),
    ] {
        let period = [
            ("azienda", "text", "050503"),
            ("anno", "integer", "2027"),
            ("trimestre", "integer", quarter),
        ];
        let values: Vec<_> = period
            .iter()
            .map(|(id, kind, text)| {
                json!({"schemaVersion":1,"parameter_id":id,
                    "value":{"schemaVersion":1,"kind":kind,"text":text}})
            })
            .collect();
        let check = app.ok(
            "history_namespace_check",
            json!({"schemaVersion":1,"schema_ref":app.schema_ref,"archive_ref":app.archive_ref,
                "submission_id":label,"values":values}),
        );
        let bound = &check["preflight"];
        assert_eq!(bound["quarter"].to_string(), quarter, "{check}");
        assert_eq!(bound["month"], Value::Null, "{check}");
        let plan = app.analysis_plan_with(label, None, &period, records, 2);
        let (job, facts) = app.analysis_full(&plan);
        let compared = &facts["outcome"]["cross_run"];
        assert_eq!(compared["reporting_quarter"], quarter, "{facts}");
        assert_eq!(compared["reporting_month"], Value::Null, "{facts}");
        for trace in compared["traces"].as_array().unwrap() {
            assert_eq!(trace["reused_records"], reused, "{facts}");
        }
        if reused == "0" {
            assert_eq!(job["outcome"]["status"], "completed_valid", "{job}");
            let revision = if label == "primo" { "1" } else { "2" };
            let revisions = app.revisions_of(period[0]);
            assert_eq!(committed(&files, "local", &facts, &revisions), revision);
        } else {
            assert_eq!(job["outcome"]["status"], "completed_invalid", "{job}");
            assert_eq!(facts["approval"], Value::Null, "{facts}");
        }
    }
    app.close();
}

/// COT (author, 23/12): the quarterly submission repeats the year so far, on the
/// CAD and SIAR history, with one definitive setting per transition.
#[test]
fn analysis_full_of_cot_commits_cumulative_quarters() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), "COT");
    app.operator.expect([Dialog::Key(files.key.clone())]);
    app.ok(
        "history_key_choose",
        json!({"schemaVersion":1,"key_id":KEY_ID}),
    );
    let created = app.flow_archive("history_archive_create_default");
    assert_eq!(created["active"]["name"], "storico-cot", "{created}");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/COT");
    let first: BTreeMap<String, Vec<Vec<u8>>> = ["A", "B", "C"]
        .map(|trace| {
            let bytes = fs::read(fixtures.join(trace).join("valid.dat")).unwrap();
            let rows = bytes.strip_suffix(b"\n").unwrap().split(|b| *b == b'\n');
            (trace.to_owned(), rows.map(<[u8]>::to_vec).collect())
        })
        .into();
    // A second transition closed in April: fields 3.23, 3.25 and 3.27.
    let mut both = first.clone();
    for (trace, rows) in &first {
        for row in rows {
            let mut row = row.clone();
            row[3..15].copy_from_slice(b"202700000002");
            if trace == "C" && row[21] == b'D' {
                for date in [51, 63, 75] {
                    row[date..date + 8].copy_from_slice(b"20042027");
                }
            }
            both.get_mut(trace).unwrap().push(row);
        }
    }
    let mut two_definitive = both.clone();
    let mut again = first["C"][1].clone();
    again[15..21].copy_from_slice(b"000003");
    two_definitive.get_mut("C").unwrap().push(again);
    for (label, quarter, records, revision) in [
        ("cot-1", "1", &first, Some("1")),
        ("cot-presto", "1", &both, None),
        ("cot-doppio", "2", &two_definitive, None),
        ("cot-2", "2", &both, Some("2")),
    ] {
        let period = [
            ("azienda", "text", "503"),
            ("anno", "integer", "2027"),
            ("trimestre", "integer", quarter),
        ];
        let plan = app.analysis_plan_with(label, None, &period, records, 3);
        let (job, facts) = app.analysis_full(&plan);
        if let Some(revision) = revision {
            assert_eq!(job["outcome"]["status"], "completed_valid", "{job}");
            let revisions = app.revisions_of(period[0]);
            assert_eq!(committed(&files, "local", &facts, &revisions), revision);
        } else {
            assert_eq!(job["outcome"]["status"], "completed_invalid", "{job}");
            assert_eq!(facts["approval"], Value::Null, "{facts}");
        }
    }
    // Storico reads the second revision back: the first transition is unchanged.
    let mut line = app.line("503");
    line["values"][0]["parameter_id"] = json!("azienda");
    line["revision"] = json!("2");
    let started = app.ok("history_read_diff", line);
    assert_eq!(started["started"], true, "{started}");
    let ready = app.until("history_read_diff_state", json!({"schemaVersion":1}), |s| {
        s["diff"]["phase"] != "running"
    });
    assert_eq!(ready["diff"]["phase"], "ready", "{ready}");
    let counts = &ready["diff"]["counts"];
    assert_eq!(
        (&counts["inserted"], &counts["unchanged"]),
        (&json!("4"), &json!("4")),
        "{ready}"
    );
    // IR-05: the quarters of an imported archive are told apart.
    let backup = app.ok(
        "history_archive_backup",
        json!({"schemaVersion":2,"archive_ref":app.archive_ref}),
    );
    let backup = backup["backup"]["name"].as_str().unwrap().to_owned();
    let backup = files.dir.path().join("local/Lintra/backups").join(backup);
    app.operator
        .expect([Dialog::Archive(backup), Dialog::Import(true)]);
    let imported = app.flow_archive("history_archive_import");
    assert_eq!(
        imported["imported"]["lines"][0]["periods"],
        json!(["2027-T1", "2027-T2"]),
        "{imported}"
    );
    let shown = app.operator.1.borrow().last().unwrap().clone();
    assert!(shown.contains("periodi 2027-T1, 2027-T2"), "{shown}");
    app.close();
}

/// An app on the production catalog (`Configuration::resolve`): the
/// account's default external folder (S-01) merged with the embedded one.
pub(super) fn production_state(files: &Files, local: &str) -> AppState {
    let state = AppState::new(false);
    #[cfg(target_os = "windows")]
    state
        .guards
        .resource_guard_ready
        .store(true, Ordering::Release);
    let local = files.private_dir(local);
    let _ = state
        .account
        .set(crate::account::AccountData::provision(&local));
    let account = state.account.get().and_then(|a| a.as_ref().ok());
    *state.gate.lock().unwrap() = Some(
        Configuration::resolve(account)
            .unwrap()
            .with_account(account),
    );
    state
}

/// R1.2, R1.3, D-11, D-12 through the real IPC: CAD copied into the
/// account's external folder as ZZTEST appears after «Aggiorna elenco»
/// and validates; an external CAD of the same version with one value
/// removed from 1.10 wins and changes the outcome while SIOC stays the
/// embedded one; removing both brings the embedded CAD back and ZZTEST
/// disappears, with no restart.
#[test]
fn a_flow_added_to_the_external_folder_appears_validates_and_disappears() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::embedded(
        &files,
        &transcript,
        production_state(&files, "local"),
        "CAD",
    );
    let account = files.dir.path().join("local/Lintra");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../schemas/operational/CAD/2026-11.runtime-candidate.1");
    let mut zztest: Value =
        serde_json::from_slice(&fs::read(source.join("flow.json")).unwrap()).unwrap();
    zztest["flow_id"] = json!("ZZTEST");
    let folder = account.join("schemas/ZZTEST/2026-11.runtime-candidate.1");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("flow.json"),
        serde_json::to_vec(&zztest).unwrap(),
    )
    .unwrap();
    fs::create_dir_all(account.join("reference-data/data")).unwrap();
    for dataset in fs::read_dir(source.join("data")).unwrap() {
        let dataset = dataset.unwrap();
        let copy = account
            .join("reference-data/data")
            .join(dataset.file_name());
        fs::copy(dataset.path(), copy).unwrap();
    }
    let flows = |app: &mut App| -> Vec<(String, String)> {
        app.ok("catalog_page", json!({"schemaVersion":1,"offset":"0"}))["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e["flow_id"].as_str().unwrap().to_owned(),
                    e["provenance"]["bundle_source"]
                        .as_str()
                        .unwrap()
                        .to_owned(),
                )
            })
            .collect()
    };
    assert!(!flows(&mut app).iter().any(|(f, _)| f == "ZZTEST"));
    app.ok("catalog_refresh", json!({"schemaVersion":1}));
    let listed = flows(&mut app);
    assert!(
        listed.contains(&("ZZTEST".into(), "external".into())),
        "{listed:?}"
    );
    let valid =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/CAD/A/valid.dat");
    let local_only = |app: &mut App, flow: &str| -> Value {
        let catalog = app.ok("catalog_page", json!({"schemaVersion":1,"offset":"0"}));
        app.schema_ref = catalog["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["flow_id"] == flow)
            .unwrap()["schema_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let (configuration, traces, _) = app.analysis_select();
        let plan = app.ok(
            "plan_create",
            json!({"schemaVersion":1,"configuration_ref":configuration,
            "mode":"local_only","trace_ref":traces["A"]}),
        );
        app.operator.expect([Dialog::Input(valid.clone())]);
        let chosen = app.ok(
            "plan_input_choose",
            json!({"schemaVersion":1,"plan_ref":plan["plan_ref"],"trace_ref":traces["A"]}),
        );
        app.ok(
            "plan_prepare",
            json!({"schemaVersion":1,"plan_ref":chosen["plan_ref"]}),
        );
        app.ok(
            "validation_start",
            json!({"schemaVersion":1,"plan_ref":chosen["plan_ref"],"mode":"local_only"}),
        );
        app.acknowledge()
    };
    assert_eq!(
        local_only(&mut app, "ZZTEST")["outcome"]["status"],
        "completed_valid"
    );
    assert_eq!(
        local_only(&mut app, "CAD")["outcome"]["status"],
        "completed_valid"
    );
    // The external CAD of the same version wins (D-12): 1.10 now admits "2" only.
    let mut changed: Value =
        serde_json::from_slice(&fs::read(source.join("flow.json")).unwrap()).unwrap();
    let field = changed["traces"][0]["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|f| f["id"] == "1.10")
        .unwrap();
    field["constraints"][0]["values"] = json!(["2"]);
    let cad = account.join("schemas/CAD/2026-11.runtime-candidate.1");
    fs::create_dir_all(&cad).unwrap();
    fs::write(cad.join("flow.json"), serde_json::to_vec(&changed).unwrap()).unwrap();
    app.ok("catalog_refresh", json!({"schemaVersion":1}));
    let listed = flows(&mut app);
    assert!(
        listed.contains(&("CAD".into(), "external".into())),
        "{listed:?}"
    );
    assert!(
        listed.contains(&("SIOC".into(), "embedded".into())),
        "{listed:?}"
    );
    assert_eq!(
        local_only(&mut app, "CAD")["outcome"]["status"],
        "completed_invalid"
    );
    // Codex R1-03: the selected external CAD changes in place (same flow and
    // version, no manifest). The rescan compares with what it acquired, so
    // it drops the selection and renames the listing; the old configuration
    // is stale, never kept.
    let (configuration, _, _) = app.analysis_select();
    let before =
        app.ok("catalog_page", json!({"schemaVersion":1,"offset":"0"}))["catalog_ref"].clone();
    let field = changed["traces"][0]["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|f| f["id"] == "1.10")
        .unwrap();
    field["constraints"][0]["values"] = json!(["1"]);
    fs::write(cad.join("flow.json"), serde_json::to_vec(&changed).unwrap()).unwrap();
    let refreshed = app.ok("catalog_refresh", json!({"schemaVersion":1}));
    assert_eq!(refreshed["selection_kept"], false, "{refreshed}");
    assert_ne!(refreshed["catalog_ref"], before, "{refreshed}");
    assert_eq!(
        app.error(
            "configuration_page",
            json!({"schemaVersion":1,"configuration_ref":configuration,"offset":"0"})
        ),
        "IPC_STALE_CONTEXT"
    );
    assert_eq!(
        local_only(&mut app, "CAD")["outcome"]["status"],
        "completed_valid"
    );
    // Both removed: ZZTEST disappears, the embedded CAD answers again.
    fs::remove_dir_all(account.join("schemas/ZZTEST")).unwrap();
    fs::remove_dir_all(account.join("schemas/CAD")).unwrap();
    app.ok("catalog_refresh", json!({"schemaVersion":1}));
    let listed = flows(&mut app);
    assert!(!listed.iter().any(|(f, _)| f == "ZZTEST"), "{listed:?}");
    assert!(
        listed.contains(&("CAD".into(), "embedded".into())),
        "{listed:?}"
    );
    assert_eq!(
        local_only(&mut app, "CAD")["outcome"]["status"],
        "completed_valid"
    );
    // An invalid external schema is refused; the previous listing stays.
    let broken = account.join("schemas/ZZTEST/2026-11.runtime-candidate.1");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("flow.json"), b"{ broken").unwrap();
    assert_eq!(
        app.error("catalog_refresh", json!({"schemaVersion":1})),
        "IPC_TECHNICAL_FAILURE"
    );
    assert!(!flows(&mut app).iter().any(|(f, _)| f == "ZZTEST"));
    app.finish();
}

/// T-UR-085: a key kept where the settings would be written is used for the
/// session and never written over, nor renamed.
#[test]
fn the_settings_never_replace_the_selected_key() {
    for name in ["impostazioni.json", "impostazioni.json.tmp"] {
        let files = files();
        let transcript = RefCell::new(Vec::new());
        let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), "SIOC");
        let storico = files.dir.path().join("local/Lintra/storico");
        let key = storico.join(name);
        fs::rename(&files.key, &key).unwrap();
        app.operator.expect([Dialog::Key(key.clone())]);
        let loaded = app.ok(
            "history_key_choose",
            json!({"schemaVersion":1,"key_id":KEY_ID}),
        );
        assert_eq!(loaded["rejection"], "settings_unsaved", "{loaded}");
        assert_eq!(loaded["key"]["key_id"], KEY_ID, "{loaded}");
        app.flow_archive("history_archive_create_default");
        assert_eq!(
            fs::read(&key).unwrap(),
            crate::history::preflight::fixture::KEY
        );
        let other = if name.ends_with("tmp") {
            "impostazioni.json"
        } else {
            "impostazioni.json.tmp"
        };
        assert!(!storico.join(other).exists());
    }
}

/// Codex R1-01 and R1-02: an archive chosen with «Seleziona archivio
/// storico» whose choice cannot be saved stays the flow's archive for the
/// session, in Storico and for the Full of Analisi; a commit whose approval
/// folder is refused writes nothing and closes the job as a technical
/// failure, as an operator's approval that did not commit.
#[test]
fn an_unsaved_choice_holds_for_the_session_and_a_refused_commit_is_a_technical_failure() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), "SIOC");
    app.version("SIOC", SIOC_APRIL);
    let account = files.dir.path().join("local/Lintra");
    app.operator.expect([Dialog::Key(files.key.clone())]);
    app.ok(
        "history_key_choose",
        json!({"schemaVersion":1,"key_id":KEY_ID}),
    );
    app.flow_archive("history_archive_create_default");
    let other = app.ok(
        "history_archive_create",
        json!({"schemaVersion":1,"name":"selected-history"}),
    );
    assert_eq!(other["rejection"], Value::Null, "{other}");
    // The settings cannot be written: their temporary name is taken.
    fs::create_dir(account.join("storico/impostazioni.json.tmp")).unwrap();
    app.operator
        .expect([Dialog::Archive(account.join("archives/selected-history"))]);
    let selected = app.flow_archive("history_archive_select");
    assert_eq!(
        selected["state"]["rejection"], "settings_unsaved",
        "{selected}"
    );
    let chosen =
        json!({"schemaVersion":1,"flow_id":"SIOC","name":"selected-history","default":false});
    assert_eq!(selected["active"], chosen);
    // Resolved again: the same archive, not the default one.
    let resolved = app.flow_archive("history_archive_default");
    assert_eq!(resolved["active"], chosen, "{resolved}");
    assert_eq!(resolved["state"]["rejection"], Value::Null, "{resolved}");
    // The Full of Analisi writes into it.
    let plan = app.analysis_plan("initial", None, 1, &rows(&TRACES));
    let (_, facts) = app.analysis_full(&plan);
    let revisions = app.sioc_revisions();
    assert_eq!(committed(&files, "local", &facts, &revisions), "1");
    assert_eq!(
        app.flow_archive("history_archive_default")["active"],
        chosen
    );
    assert_eq!(app.sioc_revisions().len(), 1);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // The approval folder refuses a new subfolder: nothing is written.
        let approvals = account.join("storico/approvazioni");
        fs::set_permissions(&approvals, fs::Permissions::from_mode(0o500)).unwrap();
        let plan = app.analysis_plan("jan", None, 1, &rows(&[]));
        let (job, facts) = app.analysis_full(&plan);
        fs::set_permissions(&approvals, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(facts["decision"], "not_approved", "{facts}");
        assert_eq!(
            facts["approval"]["outcome"], "destination_not_allowed",
            "{facts}"
        );
        assert_eq!(facts["approval"]["revision"], Value::Null, "{facts}");
        assert_eq!(facts["terminal"]["kind"], "technical_failure", "{facts}");
        assert_eq!(job["outcome"]["kind"], "technical_failure", "{job}");
        assert_eq!(app.sioc_revisions().len(), 1, "nothing written");
    }
    app.close();
}

/// R4: exercise the native IPC boundary with the real compiler, publisher,
/// catalog and validator. Only the user's file choices are scripted.
#[test]
fn structural_xlsx_publishes_only_after_confirmation_and_validates() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let open = |local| App::embedded(&files, &transcript, production_state(&files, local), "CAD");
    let mut app = open("local");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/structural");
    let ready = |app: &mut App, op: &str, payload: Value| {
        let start = app.ok(op, payload);
        assert_eq!(start["phase"], "working");
        app.until(
            "xlsx_state",
            json!({"schemaVersion":2,"import_ref":start["import_ref"],"missing_offset":"0"}),
            |p| p["phase"] != "working",
        )
    };
    let prepare = |app: &mut App| {
        app.operator
            .expect([Dialog::Input(fixtures.join("regionale.xlsx"))]);
        let preview = ready(app, "xlsx_choose", json!({"schemaVersion":1}));
        assert_eq!(preview["phase"], "preview", "{preview}");
        assert_eq!(preview["missing"][0]["row"], "4");
        let bad = json!({"schemaVersion":1,"import_ref":preview["import_ref"],"flow":"ESEMPIO","date":"2026-03",
            "types":[{"schemaVersion":2,"row":"4","kind":"N"}]});
        assert_eq!(app.error("xlsx_prepare", bad), "IPC_UNSUPPORTED_VERSION");
        let plan = ready(
            app,
            "xlsx_prepare",
            json!({"schemaVersion":1,"import_ref":preview["import_ref"],
         "flow":"ESEMPIO","date":"2026-03","types":[{"schemaVersion":1,"row":"4","kind":"N"}]}),
        );
        assert_eq!(plan["phase"], "ready", "{plan}");
        plan
    };
    let catalog = |app: &mut App| {
        app.ok("catalog_page", json!({"schemaVersion":1,"offset":"0"}))["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["flow_id"] == "ESEMPIO")
            .cloned()
            .collect::<Vec<_>>()
    };
    let plan = prepare(&mut app);
    let cancel = json!({"schemaVersion":1,"import_ref":plan["import_ref"]});
    app.ok("xlsx_cancel", cancel.clone());
    let mut stale = cancel;
    stale["missing_offset"] = json!("0");
    // A payload in the first form is refused as such, before the reference.
    assert_eq!(
        app.error("xlsx_state", stale.clone()),
        "IPC_UNSUPPORTED_VERSION"
    );
    stale["schemaVersion"] = json!(2);
    assert_eq!(app.error("xlsx_state", stale), "IPC_STALE_CONTEXT");
    let plan = prepare(&mut app);
    assert_eq!(plan["version"], "2026-03.struttura.1");
    assert_eq!(
        ready(
            &mut app,
            "xlsx_save",
            json!({"schemaVersion":1,"import_ref":plan["import_ref"],"confirm_existing":false})
        )["phase"],
        "saved"
    );
    app.ok("catalog_refresh", json!({"schemaVersion":1}));
    let listed = catalog(&mut app);
    assert_eq!(listed.len(), 1);
    app.schema_ref = listed[0]["schema_ref"].as_str().unwrap().to_owned();
    for (input, status) in [
        ("valid.txt", "completed_valid"),
        ("invalid.txt", "completed_invalid"),
    ] {
        let (configuration, traces, _) = app.analysis_select();
        let plan=app.ok("plan_create",json!({"schemaVersion":1,"configuration_ref":configuration,"mode":"local_only","trace_ref":traces["1"]}));
        app.operator.expect([Dialog::Input(fixtures.join(input))]);
        let chosen = app.ok(
            "plan_input_choose",
            json!({"schemaVersion":1,"plan_ref":plan["plan_ref"],"trace_ref":traces["1"]}),
        );
        app.ok(
            "plan_prepare",
            json!({"schemaVersion":1,"plan_ref":chosen["plan_ref"]}),
        );
        app.ok(
            "validation_start",
            json!({"schemaVersion":1,"plan_ref":chosen["plan_ref"],"mode":"local_only"}),
        );
        assert_eq!(app.acknowledge()["outcome"]["status"], status);
    }
    // In Full the repeated composite key is a violation even when
    // each individual field is well formed.
    let (configuration, traces, _) = app.analysis_select();
    let plan = app.ok(
        "plan_create",
        json!({"schemaVersion":1,"configuration_ref":configuration,"mode":"full","trace_ref":null}),
    );
    app.operator
        .expect([Dialog::Input(fixtures.join("duplicate.txt"))]);
    let chosen = app.ok(
        "plan_input_choose",
        json!({"schemaVersion":1,"plan_ref":plan["plan_ref"],"trace_ref":traces["1"]}),
    );
    app.ok(
        "plan_prepare",
        json!({"schemaVersion":1,"plan_ref":chosen["plan_ref"]}),
    );
    app.ok(
        "validation_start",
        json!({"schemaVersion":1,"plan_ref":chosen["plan_ref"],"mode":"full"}),
    );
    assert_eq!(app.acknowledge()["outcome"]["status"], "completed_invalid");
    let prior = files
        .dir
        .path()
        .join("local/Lintra/schemas/ESEMPIO/2026-03.struttura.1/flow.json");
    let bytes = fs::read(&prior).unwrap();
    // R4.3, no normalization: the GUI file equals the bytes the CLI writes,
    // which tests/structural_import.rs binds to this same library plan.
    let cli = tempfile::tempdir().unwrap();
    let (schemas, references) = (cli.path().join("s"), cli.path().join("r"));
    fs::create_dir(&schemas).unwrap();
    fs::create_dir(&references).unwrap();
    let book = lintra::StructuralWorkbook::read(&fixtures.join("regionale.xlsx")).unwrap();
    let choices = std::collections::BTreeMap::from([(4, "N".to_owned())]);
    let plan = book
        .prepare(&schemas, &references, "ESEMPIO", "2026-03", &choices)
        .unwrap();
    assert_eq!(
        lintra::canonical_schema_bytes(plan.schema()).unwrap(),
        bytes
    );
    let second = prepare(&mut app);
    assert_eq!(second["existing"], json!(["2026-03.struttura.1"]));
    let mut save =
        json!({"schemaVersion":1,"import_ref":second["import_ref"],"confirm_existing":false});
    assert_eq!(app.error("xlsx_save", save.clone()), "IPC_INVALID_STATE");
    assert_eq!(fs::read(&prior).unwrap(), bytes);
    save["confirm_existing"] = json!(true);
    assert_eq!(ready(&mut app, "xlsx_save", save)["phase"], "saved");
    assert_eq!(fs::read(&prior).unwrap(), bytes);
    drop(app);
    assert_eq!(catalog(&mut open("local")).len(), 2);
    assert!(catalog(&mut open("other")).is_empty());
}

/// The `lintra` CLI the parity test compares with: `LINTRA_CLI_BIN` when set,
/// otherwise built here with `embedded-bundle` (the production catalog of CAD
/// and SIOC) from the repository's own workspace and lock file. Review R1-03:
/// the test runs in every ordinary `cargo test`, never skipped. The separate
/// target folder avoids the lock of the build running this test and is kept,
/// so only the first run pays the build.
fn lintra_cli() -> PathBuf {
    if let Some(path) = std::env::var_os("LINTRA_CLI_BIN") {
        return PathBuf::from(path);
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("target"))
        .join("parity-cli");
    let build = std::process::Command::new(env!("CARGO"))
        .arg("build")
        .arg("--locked")
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .args([
            "--package",
            "lintra",
            "--bin",
            "lintra",
            "--features",
            "embedded-bundle",
        ])
        .arg("--target-dir")
        .arg(&target)
        .env_remove("CARGO_BUILD_TARGET")
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "building the lintra CLI failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    target
        .join("debug")
        .join(format!("lintra{}", std::env::consts::EXE_SUFFIX))
}

/// R1.7, R3.7, R3.10: for each scenario of R1.4 (LocalOnly, every trace of
/// both flows) and R1.5 (Full of both flows) the GUI's exports through the
/// real IPC (`report_about`, `export_prepare`, `export_execute`) equal the
/// CLI's on the same input (`validate`, or `history preview` for Full on the
/// same archive). Inputs: the R1.8 fixtures of each trace in one file, so
/// every trace has violations. Excluded metadata only (R1.7): `started_at`
/// and `elapsed` of the summary, the same two rows of the «Riepilogo» sheet
/// and the workbook's `docProps/core.xml` (creation time).
#[test]
fn gui_and_cli_exports_are_equivalent() {
    let cli = lintra_cli();
    let files = files();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures");
    let out = files.dir.path().join("parity");
    // One input file per trace: its R1.8 cases, one record each.
    let input = |flow: &str, trace: &str| -> Vec<Vec<u8>> {
        ["valid", "length", "required", "domain", "date"]
            .iter()
            .filter_map(|case| {
                fs::read(fixtures.join(flow).join(trace).join(format!("{case}.dat"))).ok()
            })
            .flat_map(|bytes| {
                bytes
                    .split(|b| *b == b'\n')
                    .filter(|r| !r.is_empty())
                    .map(<[u8]>::to_vec)
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    /// Flow, version, traces and Full parameters as (ID, kind, text).
    type Flow<'a> = (
        &'a str,
        &'a str,
        &'a [&'a str],
        [(&'a str, &'a str, &'a str); 3],
    );
    let flows: [Flow; 3] = [
        (
            "CAD",
            cad83::ADI,
            &["A", "B1", "B2", "C", "D"],
            [
                ("sending_ulss", "text", "501"),
                ("year", "integer", "2026"),
                ("quarter", "integer", "1"),
            ],
        ),
        (
            "SIAR",
            "2026-11-03.runtime-candidate.1",
            &["A", "B", "C"],
            [
                ("sending_ulss", "text", "503"),
                ("year", "integer", "2027"),
                ("quarter", "integer", "1"),
            ],
        ),
        (
            "SIOC",
            SIOC_APRIL,
            &["1", "2", "3"],
            [
                ("organisation_namespace", "integer", "1"),
                ("reporting_year", "integer", "2026"),
                ("reporting_month", "integer", "1"),
            ],
        ),
    ];
    let mut cli_runs = Vec::new();
    for (flow, version, traces, params) in &flows {
        let transcript = RefCell::new(Vec::new());
        let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), flow);
        app.version(flow, version);
        app.operator.expect([Dialog::Key(files.key.clone())]);
        app.ok(
            "history_key_choose",
            json!({"schemaVersion":1,"key_id":KEY_ID}),
        );
        if app.flow_archive("history_archive_default")["state"]["rejection"] == "archive_missing" {
            app.flow_archive("history_archive_create_default");
        }
        let mut rows: BTreeMap<String, Vec<Vec<u8>>> = traces
            .iter()
            .map(|t| ((*t).to_owned(), input(flow, t)))
            .collect();
        // The CAD fixtures have the 2024-06 layout, where only B1 differs.
        for record in rows.get_mut("B1").into_iter().flatten() {
            if record.len() == 198 {
                let codes = [("2.11", "K77"), ("2.37", "I50.9")];
                *record = cad83::adi_record(&cad83::adi(), "B1", record, &codes);
            }
        }
        let gui_export = |app: &mut App, run: &Value, name: &str| {
            let dir = out.join(name);
            fs::create_dir_all(dir.join("gui")).unwrap();
            let about = app.ok("report_about", json!({"schemaVersion":1,"run":run}));
            assert_eq!(about["exportable"], true, "{about}");
            for (format, file) in [
                ("jsonl", "errors.jsonl"),
                ("csv", "errors.csv"),
                ("xlsx", "report.xlsx"),
            ] {
                app.operator
                    .expect([Dialog::Save(dir.join("gui").join(file))]);
                let ready = app.ok(
                    "export_prepare",
                    json!({"schemaVersion":1,"report_ref":about["report_ref"],"format":format}),
                );
                let export_ref = ready["export_ref"].clone();
                app.ok(
                    "export_execute",
                    json!({"schemaVersion":1,"export_ref":export_ref}),
                );
                let done = app.until(
                    "export_state",
                    json!({"schemaVersion":1,"export_ref":export_ref}),
                    |s| s["state"] != "writing",
                );
                assert_eq!(done["state"], "succeeded", "{done}");
            }
            dir
        };
        // R1.4: LocalOnly, one run per trace, on the plan's own copy.
        for trace in *traces {
            let name = format!("{flow}-{trace}");
            let plan = app.analysis_plan_with(&name, Some(trace), &[], &rows, traces.len());
            app.ok(
                "validation_start",
                json!({"schemaVersion":1,"plan_ref":plan,"mode":"local_only"}),
            );
            let job = app.acknowledge();
            assert_eq!(job["outcome"]["status"], "completed_invalid", "{job}");
            let dir = gui_export(&mut app, &job["run"], &name);
            let data = files
                .dir
                .path()
                .join("inputs")
                .join(&name)
                .join(format!("{trace}.dat"));
            cli_runs.push((
                dir,
                vec![trace.to_string()],
                vec![
                    "validate".into(),
                    "--flow".into(),
                    flow.to_string(),
                    "--schema-version".into(),
                    version.to_string(),
                    "--trace".into(),
                    trace.to_string(),
                    "--input".into(),
                    data.display().to_string(),
                ],
            ));
        }
        // R1.5 and R3.7: Full of every trace on the flow archive; the
        // violations keep the archive unchanged, so the CLI reads the same.
        let name = format!("{flow}-full");
        let plan = app.analysis_plan_with(&name, None, params, &rows, traces.len());
        let (job, _) = app.analysis_full(&plan);
        assert_eq!(job["outcome"]["status"], "completed_invalid", "{job}");
        let dir = gui_export(&mut app, &job["run"], &name);
        let mut args: Vec<String> = [
            "history",
            "preview",
            "--flow",
            flow,
            "--schema-version",
            version,
        ]
        .map(String::from)
        .into();
        for (id, _, value) in params {
            args.extend(["--parameter".into(), format!("{id}={value}")]);
        }
        for trace in *traces {
            let data = files
                .dir
                .path()
                .join("inputs")
                .join(&name)
                .join(format!("{trace}.dat"));
            args.extend([
                "--trace-input".into(),
                format!("{trace}={}", data.display()),
            ]);
        }
        let archive = files.dir.path().join(format!(
            "local/Lintra/storico/storico-{}{}",
            flow.to_lowercase(),
            if *flow == "CAD" { "-2026-11" } else { "" }
        ));
        args.extend([
            "--archive".into(),
            archive.display().to_string(),
            "--key-id".into(),
            KEY_ID.into(),
            "--key-file".into(),
            files.key.display().to_string(),
            "--submission-id".into(),
            "parity".into(),
            "--audit".into(),
            dir.join("cli/audit.jsonl").display().to_string(),
            "--audit-summary".into(),
            dir.join("cli/audit-summary.json").display().to_string(),
        ]);
        cli_runs.push((dir, traces.iter().map(|t| t.to_string()).collect(), args));
        app.close();
    }
    for (dir, traces, mut args) in cli_runs {
        let cli_dir = dir.join("cli");
        fs::create_dir_all(&cli_dir).unwrap();
        args.extend(["--encoding".into(), "utf8".into()]);
        for (flag, file) in [
            ("--errors", "errors.jsonl"),
            ("--csv", "errors.csv"),
            ("--xlsx", "report.xlsx"),
            ("--summary", "summary.json"),
        ] {
            args.extend([flag.into(), cli_dir.join(file).display().to_string()]);
        }
        let output = std::process::Command::new(&cli)
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(2),
            "{dir:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        equivalent_reports(&dir, &traces);
    }
}

/// The R1.7 comparison of one scenario's `gui` and `cli` folders.
fn equivalent_reports(dir: &Path, expected_traces: &[String]) {
    let read = |side: &str, file: &str| fs::read(dir.join(side).join(file)).unwrap();
    let what = dir.display();
    let jsonl = read("gui", "errors.jsonl");
    assert!(!jsonl.is_empty(), "{what}: violations expected");
    assert_eq!(jsonl, read("cli", "errors.jsonl"), "{what}: JSONL");
    assert_eq!(
        read("gui", "errors.csv"),
        read("cli", "errors.csv"),
        "{what}: CSV"
    );
    let summary = |side: &str, file: &str| {
        let mut value: Value = serde_json::from_slice(&read(side, file)).unwrap();
        let map = value.as_object_mut().unwrap();
        assert!(map.remove("started_at").is_some() && map.remove("elapsed").is_some());
        value
    };
    // Every GUI export writes the same summary beside it.
    let gui = summary("gui", "errors.jsonl.summary.json");
    for file in ["errors.csv.summary.json", "report.xlsx.summary.json"] {
        assert_eq!(summary("gui", file), gui, "{what}: {file}");
    }
    assert_eq!(gui, summary("cli", "summary.json"), "{what}: summary");
    // R3.7: the trace column names, and covers, every trace of the run.
    let expected: BTreeSet<String> = expected_traces.iter().cloned().collect();
    let traces: BTreeSet<String> = String::from_utf8(jsonl)
        .unwrap()
        .lines()
        .map(|l| {
            serde_json::from_str::<Value>(l).unwrap()["trace"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(traces, expected, "{what}: JSONL traces");
    // T-UR-155: and so do the tables. Flow, version and trace are identifiers,
    // never quoted, and these inputs hold no newline inside a cell.
    let traces: BTreeSet<String> = String::from_utf8(read("gui", "errors.csv"))
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| l.split(',').nth(3).unwrap().to_owned())
        .collect();
    assert_eq!(traces, expected, "{what}: CSV traces");
    let entries = |side: &str| {
        let mut zip =
            zip::ZipArchive::new(fs::File::open(dir.join(side).join("report.xlsx")).unwrap())
                .unwrap();
        (0..zip.len())
            .map(|i| {
                let mut entry = zip.by_index(i).unwrap();
                let mut bytes = Vec::new();
                std::io::Read::read_to_end(&mut entry, &mut bytes).unwrap();
                (entry.name().unwrap().into_owned(), bytes)
            })
            .filter(|(name, _)| name != "docProps/core.xml")
            .map(|(name, bytes)| {
                if name != "xl/worksheets/sheet1.xml" {
                    return (name, bytes);
                }
                // «Riepilogo»: blank the values of the excluded rows only.
                let text = String::from_utf8(bytes).unwrap();
                let rows: Vec<String> = text
                    .split("<row ")
                    .map(|row| {
                        if row.contains("<t>/durata/") || row.contains("<t>/inizio</t>") {
                            let value = row.rfind("<t>").unwrap();
                            let end = row[value..].find("</t>").unwrap() + value;
                            format!("{}<t>{}", &row[..value], &row[end..])
                        } else {
                            row.to_owned()
                        }
                    })
                    .collect();
                (name, rows.join("<row ").into_bytes())
            })
            .collect::<Vec<_>>()
    };
    let gui = entries("gui");
    assert_eq!(gui, entries("cli"), "{what}: XLSX");
    // «Errori», column D below its header.
    let (_, sheet) = gui
        .iter()
        .find(|(name, _)| name == "xl/worksheets/sheet2.xml")
        .unwrap();
    let traces: BTreeSet<String> = std::str::from_utf8(sheet)
        .unwrap()
        .split("<c r=\"D")
        .skip(2)
        .map(|cell| {
            let text = cell.split("<t>").nth(1).unwrap();
            text.split("</t>").next().unwrap().to_owned()
        })
        .collect();
    assert_eq!(traces, expected, "{what}: XLSX traces");
}
