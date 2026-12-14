//! U-NORM-04 (DEC-SIOC-SCOPE-01): the operational SIOC profile, traces 1–3
//! only, through the real IPC entry point with the CAD e2e harness.
//!
//! The empty January submission proves the initial baseline, then January
//! and February are approved month after month (C20 cumulative
//! re-coverage); a March that omits an approved record is refused by the
//! core. The year's revisions, a diff and a record lookup are then read as
//! for CAD. A run without every profile trace is refused before it starts,
//! and 4.1/4.2 are not traces of the profile. Data are the public
//! synthetic SIOC golden records, one record per trace.
use super::*;

const VERSION: &str = "2026-04-20.cross-run-monthly.1";
const TRACES: [&str; 3] = ["1", "2", "3"];
const TRANSCRIPT: &str = "../tests/sioc-e2e-transcript.json";

/// The SIOC bundle an operator installs: the operational profile and an
/// empty reference root (the profile declares no reference data).
fn sioc_bundle(root: &Path) -> AnalysisBundle {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../schemas/operational/SIOC")
        .join(VERSION);
    let profile = root.join("schemas").join("SIOC").join(VERSION);
    fs::create_dir_all(&profile).unwrap();
    fs::create_dir_all(root.join("reference-data")).unwrap();
    fs::copy(source.join("flow.json"), profile.join("flow.json")).unwrap();
    AnalysisBundle::from_selection(BundleSelection::External {
        schema_root: root.join("schemas"),
        reference_data_root: root.join("reference-data"),
    })
    .unwrap()
}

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

fn values(month: u8) -> Value {
    let value = |id: &str, text: &str| {
        json!({"schemaVersion":1,"parameter_id":id,
            "value":{"schemaVersion":1,"kind":"integer","text":text}})
    };
    json!([
        value("organisation_namespace", "1"),
        value("reporting_year", "2026"),
        value("reporting_month", &month.to_string())
    ])
}

/// The cross-run counts of `trace` in a run state.
fn counts(state: &Value, trace: &str) -> Value {
    state["outcome"]["cross_run"]["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["trace_id"] == trace)
        .unwrap_or_else(|| panic!("no cross-run trace {trace}: {state}"))
        .clone()
}

#[test]
fn sioc_monthly_traces_1_to_3_through_the_real_ipc() {
    let files = files();
    let transcript = RefCell::new(Vec::new());
    let out = files.dir.path().join("out");
    fs::create_dir(&out).unwrap();
    let state = app_state_with(&files, sioc_bundle(&files.private_dir("sioc-bundle")));
    let mut app = App::start_with(
        &files,
        &transcript,
        state,
        "SIOC",
        &["organisation_namespace"],
        &TRACES,
    );
    let schema = json!({"schemaVersion":1,"schema_ref":app.schema_ref});
    let parameters = app.ok("history_namespace_parameters", schema.clone());
    assert_eq!(parameters["kind"], "cross_run", "{parameters}");

    // 4.1 and 4.2 are not traces of the operational profile: a stale
    // choice, as for any trace the schema does not list.
    let mut wrong = schema.clone();
    wrong["trace_id"] = "4.1".into();
    assert_eq!(
        app.error("history_input_choose", wrong),
        "IPC_STALE_CONTEXT"
    );

    // Only trace 1 chosen: the run is refused before it starts, with no
    // PROCEED consent to give (a SIOC submission is all of 1–3).
    let folder = files.dir.path().join("inputs").join("partial");
    fs::create_dir_all(&folder).unwrap();
    let one = folder.join("1.dat");
    fs::write(&one, b"").unwrap();
    app.operator.expect([Dialog::Input(one)]);
    let mut choose = schema.clone();
    choose["trace_id"] = "1".into();
    assert_eq!(
        app.ok("history_input_choose", choose)["rejection"],
        Value::Null
    );
    let start = json!({"schemaVersion":1,"schema_ref":app.schema_ref,"archive_ref":app.archive_ref,
        "submission_id":"partial","values":values(1),"reference_policy":"strict"});
    let check = app.ok(
        "history_namespace_check",
        json!({"schemaVersion":1,"schema_ref":app.schema_ref,"archive_ref":app.archive_ref,
            "submission_id":"partial","values":values(1)}),
    );
    let preflight = &check["preflight"];
    assert_eq!(
        (
            &preflight["kind"],
            &preflight["year"],
            &preflight["month"],
            &preflight["quarter"]
        ),
        (&json!("cross_run"), &json!(2026), &json!(1), &Value::Null),
        "{check}"
    );
    assert_eq!(preflight["base_generation"], Value::Null, "{check}");
    let refused = app.ok("history_run_start", start);
    assert_eq!(refused["rejection"], "traces_required", "{refused}");
    let archive = json!({"schemaVersion":1,"archive_ref":app.archive_ref});
    assert_eq!(
        app.ok("history_omissions_state", archive)["omission"],
        Value::Null
    );

    // The empty January proves the initial baseline (SIOC_CROSS_RUN.md).
    let initial = app.submit_values("initial", values(1), &rows(&TRACES));
    assert_eq!(
        initial["outcome"]["cross_run"]["initial_baseline"], true,
        "{initial}"
    );
    assert_eq!(initial["outcome"]["cross_run"]["reporting_month"], "1");
    assert_eq!(app.approve(&initial, &out.join("initial.jsonl")), "1");

    // January with the records, then February re-covering them.
    let january = app.submit_values("jan", values(1), &rows(&[]));
    assert_eq!(january["outcome"]["completeness"], "complete", "{january}");
    for trace in TRACES {
        let c = counts(&january, trace);
        assert_eq!(
            (&c["new_records"], &c["carry_forward_identical"]),
            (&json!("1"), &json!("0")),
            "{c}"
        );
    }
    assert_eq!(app.approve(&january, &out.join("jan.jsonl")), "2");
    let february = app.submit_values("feb", values(2), &rows(&[]));
    assert_eq!(
        february["outcome"]["cross_run"]["base_generation"], "2",
        "{february}"
    );
    for trace in TRACES {
        let c = counts(&february, trace);
        assert_eq!(
            (&c["new_records"], &c["carry_forward_identical"]),
            (&json!("0"), &json!("1")),
            "{c}"
        );
        assert_eq!(c["indeterminate"], false, "{c}");
    }
    assert_eq!(app.approve(&february, &out.join("feb.jsonl")), "3");

    // March omits the approved record of trace 3: partial, not approvable
    // (the core keeps an omission non-definitive, never a valid candidate).
    let march = app.submit_values("mar", values(3), &rows(&["3"]));
    assert_eq!(
        counts(&march, "3")["missing_previous_records"],
        "1",
        "{march}"
    );
    assert_eq!(march["outcome"]["completeness"], "partial", "{march}");
    app.not_approvable(&march);

    // Consultation, as for CAD: the approved revisions of the year, the
    // diff of a revision (the audit its approval published) and the last
    // revision that holds a record, found by its primary key.
    let line = json!({"schemaVersion":1,"schema_ref":app.schema_ref,"archive_ref":app.archive_ref,
        "values":[{"schemaVersion":1,"parameter_id":"organisation_namespace",
            "value":{"schemaVersion":1,"kind":"integer","text":"1"}}]});
    let mut list = line.clone();
    list["after"] = Value::Null;
    let page = app.ok("history_read_snapshots", list);
    assert_eq!(page["rejection"], Value::Null, "{page}");
    let revisions: Vec<(&str, &str)> = page["snapshots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            assert_eq!(s["state"], "approved_immutable", "{s}");
            (
                s["revision"].as_str().unwrap(),
                s["submission_id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(revisions, [("1", "initial"), ("2", "jan"), ("3", "feb")]);
    let mut diff = line.clone();
    diff["revision"] = json!("3");
    let started = app.ok("history_read_diff", diff);
    assert_eq!(started["started"], true, "{started}");
    let ready = app.until("history_read_diff_state", json!({"schemaVersion":1}), |s| {
        s["diff"]["phase"] != "running"
    });
    assert_eq!(ready["diff"]["phase"], "ready", "{ready}");
    let exported = out.join("revision-3.jsonl");
    app.operator.expect([Dialog::Save(exported.clone())]);
    let reply = app.ok(
        "history_read_diff_export",
        json!({"schemaVersion":1,"archive_ref":app.archive_ref,"revision":"3"}),
    );
    assert_eq!(reply["disposition"], "published", "{reply}");
    assert_eq!(
        fs::read(&exported).unwrap(),
        fs::read(out.join("feb.jsonl.audit.jsonl")).unwrap()
    );
    let mut lookup = line.clone();
    lookup["trace_id"] = json!("1");
    app.operator.expect([Dialog::Record(vec![
        ("1.1", "E001"),
        ("1.17", "050001"),
        ("1.18", "STS001"),
    ])]);
    let found = app.ok("history_read_record", lookup.clone());
    assert_eq!(found["disposition"], "found", "{found}");
    // February re-covered it identically: its last revision is February's.
    assert_eq!(found["occurrence"]["revision"], "3", "{found}");
    assert_eq!(found["occurrence"]["submission_id"], "feb", "{found}");
    // The diff of February against January: the same three records.
    assert_eq!(
        ready["diff"]["counts"],
        json!({"schemaVersion":1,"inserted":"0","updated":"0","disappeared":"0",
            "reactivated":"0","unchanged":"3"}),
        "{ready}"
    );
    app.operator.expect([Dialog::Record(vec![
        ("1.1", "E001"),
        ("1.17", "050001"),
        ("1.18", "STS999"),
    ])]);
    let missing = app.ok("history_read_record", lookup);
    assert_eq!(missing["disposition"], "not_found", "{missing}");
    app.close();

    // No path and no record reaches the renderer.
    let mut private = vec![files.dir.path().to_str().unwrap().to_owned()];
    for record in rows(&[]).into_values().flatten() {
        let text = String::from_utf8(record).unwrap();
        private.extend(text.split_whitespace().map(str::to_owned));
    }
    check_transcript(transcript.into_inner(), &private, TRANSCRIPT);
}
