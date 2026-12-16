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

const TRACES: [&str; 3] = ["1", "2", "3"];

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
        for (id, records) in rows {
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
            let reply = self.frame("plan_prepare", json!({"schemaVersion":1,"plan_ref":plan_ref}));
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
    /// Closes an instance whose account is not `local` or that ran nothing.
    fn finish(self) {
        assert!(self.operator.0.borrow().is_empty(), "unanswered dialogs");
        self.state.close();
        self.state.shutdown();
    }
    /// Approved revisions of organization 1, as (revision, submission).
    fn sioc_revisions(&mut self) -> Vec<(String, String)> {
        let page = self.ok(
            "history_read_snapshots",
            json!({"schemaVersion":1,"schema_ref":self.schema_ref,"archive_ref":self.archive_ref,
                "values":[{"schemaVersion":1,"parameter_id":"organisation_namespace",
                    "value":{"schemaVersion":1,"kind":"integer","text":"1"}}],"after":null}),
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

/// The committed revision of an automatic commit, and its four files in
/// the account's `storico/approvazioni/<submission>`.
fn committed(files: &Files, local: &str, facts: &Value) -> String {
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
    let folders: Vec<_> = fs::read_dir(&approvals)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert!(
        folders
            .iter()
            .any(|f| f.join("report.jsonl").is_file()
                && f.join("report.jsonl.audit.jsonl").is_file()),
        "approval files in the account folder"
    );
    facts["approval"]["revision"].as_str().unwrap().to_owned()
}

#[test]
fn analysis_full_commits_by_itself_on_the_flow_archive_and_localonly_never_does() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let mut app = App::embedded(&files, &transcript, embedded_state(&files, "local"), "SIOC");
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
    assert_eq!(committed(&files, "local", &facts), "1");
    // January with the records, then February: one workflow each.
    let plan = app.analysis_plan("jan", None, 1, &rows(&[]));
    let (_, facts) = app.analysis_full(&plan);
    assert_eq!(facts["outcome"]["completeness"], "complete", "{facts}");
    assert_eq!(committed(&files, "local", &facts), "2");
    let plan = app.analysis_plan("feb", None, 2, &rows(&[]));
    let (_, facts) = app.analysis_full(&plan);
    assert_eq!(committed(&files, "local", &facts), "3");

    // March omits the approved record of trace 3: partial, never written.
    let plan = app.analysis_plan("mar", None, 3, &rows(&["3"]));
    let (_, facts) = app.analysis_full(&plan);
    assert_eq!(facts["outcome"]["completeness"], "partial", "{facts}");
    assert_eq!(facts["outcome"]["approvable"], false, "{facts}");
    assert_eq!(facts["approval"], Value::Null, "{facts}");
    assert_eq!(facts["decision"], Value::Null, "{facts}");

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
    let state = app.ok("history_archive_state", json!({"schemaVersion":1}));
    assert_eq!(state["key"]["key_id"], KEY_ID, "{state}");
    let resolved = app.flow_archive("history_archive_default");
    assert_eq!(resolved["state"]["rejection"], Value::Null, "{resolved}");
    assert_eq!(resolved["active"]["name"], "storico-sioc");
    assert_eq!(app.sioc_revisions().len(), 3);

    // D-10: a verified backup of this archive, then imported by another
    // account that has no archive yet.
    let backup = app.ok("history_archive_backup", json!({"schemaVersion":1}));
    let name = backup["backup"]["name"].as_str().unwrap().to_owned();
    let backup = files.dir.path().join("local/Lintra/backups").join(name);
    app.finish();
    let mut other = App::embedded(&files, &transcript, embedded_state(&files, "other"), "SIOC");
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
    assert_eq!(
        lines[0]["records"], "6",
        "empty January, then three records twice"
    );
    assert_eq!(imported["imported"]["replaced"], Value::Null);
    let shown = other.operator.1.borrow().last().unwrap().clone();
    assert!(
        shown.contains("organisation_namespace=1: 3 revisioni, 6 record"),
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
    assert_eq!(committed(&files, "other", &facts), "4");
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
    other.finish();
}

/// CAD from Analisi (D-07): the first quarter of ULSS 501, complete and
/// valid, is committed by itself as the namespace's first snapshot; a
/// reevaluation-only file of ULSS 502 is Unknown (an event without origin),
/// so nothing is written for it; a plan without B2 is never prepared.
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
    assert_eq!(created["active"]["name"], "storico-cad", "{created}");
    let params = |unit: &'static str| {
        [
            ("sending_ulss", "text", unit),
            ("year", "integer", "2026"),
            ("quarter", "integer", "1"),
        ]
    };
    let mut without_b2 = cad83::rows("501", 1);
    without_b2.remove("B2");
    app.analysis_plan_with("cad-partial", None, &params("501"), &without_b2, 5);
    let plan = app.analysis_plan_with("cad-501", None, &params("501"), &cad83::rows("501", 1), 5);
    let (job, facts) = app.analysis_full(&plan);
    assert_eq!(job["outcome"]["status"], "completed_valid", "{job}");
    assert_eq!(facts["outcome"]["completeness"], "complete", "{facts}");
    assert_eq!(committed(&files, "local", &facts), "1");
    let plan = app.analysis_plan_with(
        "cad-502",
        None,
        &params("502"),
        &reevaluation_only("502", 1, "01032026"),
        5,
    );
    let (_, facts) = app.analysis_full(&plan);
    assert_eq!(facts["outcome"]["completeness"], "partial", "{facts}");
    assert_eq!(facts["approval"], Value::Null, "{facts}");
    let revisions = app.revisions("501");
    assert_eq!(revisions.len(), 1, "{revisions:?}");
    assert!(revisions[0].1.starts_with("analisi-cad-"), "{revisions:?}");
    assert!(app.revisions("502").is_empty());
    app.close();
}
