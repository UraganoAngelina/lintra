//! M-FLUSSI-05 R3: one CLI run writes `errors.jsonl`, CSV and XLSX; reread,
//! they carry the same diagnostics. Expectations are written by hand: the 14
//! columns of DET A.2, the fixtures' diagnostics of R1.8 and the structural
//! ESEMPIO records below. D-20: "file" is the trace, every row is an error.
#![cfg(feature = "embedded-bundle")]
#[cfg(target_os = "linux")]
#[path = "support/owned_child.rs"]
mod owned_child;
#[path = "support/target_dir.rs"]
mod target_dir;
use calamine::{Data, Reader, Xlsx, open_workbook};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const COLUMNS: [&str; 14] = [
    "Codice",
    "Flusso",
    "Versione schema",
    "Tracciato",
    "Riga",
    "ID record",
    "Codice fiscale",
    "ID campo",
    "Nome campo",
    "Inizio",
    "Fine",
    "Valore",
    "Valore atteso",
    "Messaggio",
];

struct Run {
    output: Output,
    jsonl: Vec<Value>,
    csv: Vec<Vec<String>>,
    xlsx: Vec<Vec<String>>,
    summary: Value,
}

/// The CLI on its embedded bundle, whatever roots the environment names.
fn lintra() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_lintra"));
    command
        .env_remove("LINTRA_SCHEMA_DIR")
        .env_remove("LINTRA_REFERENCE_DATA_DIR");
    command
}

/// `lintra validate` LocalOnly with every report; `extra` adds schema dirs.
fn validate(
    dir: &Path,
    flow: &str,
    version: &str,
    trace: &str,
    input: &Path,
    extra: &[&Path],
) -> Run {
    let out = |name: &str| dir.join(name);
    let mut command = lintra();
    command
        .args(["validate", "--encoding", "utf8", "--flow", flow])
        .args(["--schema-version", version, "--trace", trace, "--input"])
        .arg(input)
        .arg("--errors")
        .arg(out("errors.jsonl"))
        .arg("--csv")
        .arg(out("errors.csv"))
        .arg("--xlsx")
        .arg(out("report.xlsx"))
        .arg("--summary")
        .arg(out("summary.json"));
    if let [schemas, references] = extra {
        command
            .arg("--schema-dir")
            .arg(schemas)
            .arg("--reference-data-dir")
            .arg(references);
    }
    let output = command.output().unwrap();
    assert!(
        matches!(output.status.code(), Some(0 | 2)),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let jsonl = fs::read_to_string(out("errors.jsonl")).unwrap();
    Run {
        jsonl: jsonl
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect(),
        csv: csv_rows(&fs::read(out("errors.csv")).unwrap()),
        xlsx: xlsx_rows(&out("report.xlsx")),
        summary: serde_json::from_slice(&fs::read(out("summary.json")).unwrap()).unwrap(),
        output,
    }
}

/// RFC 4180 as DET A.2 writes it: CRLF records, `"` quoting with `""`.
fn csv_rows(bytes: &[u8]) -> Vec<Vec<String>> {
    let text = std::str::from_utf8(bytes).expect("UTF-8 without BOM");
    assert!(!text.starts_with('\u{feff}'));
    let (mut rows, mut row, mut cell) = (Vec::new(), Vec::new(), String::new());
    let mut chars = text.chars().peekable();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            (true, '"') => quoted = false,
            (true, c) => cell.push(c),
            (false, '"') if cell.is_empty() => quoted = true,
            (false, ',') => row.push(std::mem::take(&mut cell)),
            (false, '\r') => {
                assert_eq!(chars.next(), Some('\n'), "CRLF only");
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            (false, c) => cell.push(c),
        }
    }
    assert!(
        !quoted && cell.is_empty() && row.is_empty(),
        "last record ends with CRLF"
    );
    rows
}

/// The `Errori` sheet: every non-empty cell is text and none is a formula.
fn xlsx_rows(path: &Path) -> Vec<Vec<String>> {
    let mut book: Xlsx<_> = open_workbook(path).unwrap();
    assert_eq!(book.sheet_names(), ["Riepilogo", "Errori"]);
    let range = book.worksheet_range("Errori").unwrap();
    let formulas = book.worksheet_formula("Errori").unwrap();
    assert!(
        formulas.used_cells().all(|(_, _, f)| f.is_empty()),
        "no formula"
    );
    range
        .rows()
        .map(|row| {
            row.iter()
                .map(|cell| match cell {
                    Data::String(s) => s.clone(),
                    Data::Empty => String::new(),
                    other => panic!("non-text cell {other:?}"),
                })
                .collect()
        })
        .collect()
}

/// The text received: `display` unless it is escaped, then the exact bytes.
/// Bytes that are not UTF-8 have no text and keep the display (DET §34).
fn original(actual: &Value) -> String {
    let display = actual["display"].as_str().unwrap_or_default();
    raw(actual)
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_else(|| display.to_owned())
}
fn raw(actual: &Value) -> Option<Vec<u8>> {
    let hex = actual["raw_hex"].as_str()?;
    Some(
        hex.split(' ')
            .map(|byte| u8::from_str_radix(byte, 16).unwrap())
            .collect(),
    )
}

/// The JSONL line projected onto the 14 columns, as DET A.2 defines them.
fn projection(line: &Value) -> Vec<String> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let field = &line["field"];
    let number = |v: &Value| v.as_u64().map_or(String::new(), |n| n.to_string());
    vec![
        text(&line["code"]),
        text(&line["flow"]),
        text(&line["schema_version"]),
        text(&line["trace"]),
        number(&line["line"]),
        text(&line["record_identity"]["sioc_record_id"]),
        text(&line["record_identity"]["fiscal_code"]),
        text(&field["id"]),
        text(&field["name"]),
        number(&field["start"]),
        number(&field["end"]),
        original(&line["actual"]),
        text(&line["expected"]),
        text(&line["message"]),
    ]
}

/// Keys of every JSONL object equal the `required` list of the versioned
/// schema; the full JSON Schema check is docs/verification/m-flussi/check_errors_jsonl.py.
fn conforms_to_schema_keys(line: &Value) {
    let schema: Value =
        serde_json::from_str(include_str!("../docs/reports/errors-jsonl.v1.schema.json")).unwrap();
    let keys = |v: &Value| {
        let mut k: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
        k.sort();
        k
    };
    let required = |v: &Value| {
        let mut k: Vec<String> = serde_json::from_value(v["required"].clone()).unwrap();
        k.sort();
        k
    };
    let p = &schema["properties"];
    // T-UR-095: the reserved technical code is no diagnostic, here as in Rust.
    let reserved = p["code"]["not"]["const"].as_str().unwrap();
    assert!(reserved.parse::<lintra::ValidationCode>().is_err());
    assert_ne!(line["code"], reserved);
    assert_eq!(keys(line), required(&schema));
    assert_eq!(
        keys(&line["record_identity"]),
        required(&p["record_identity"])
    );
    if !line["field"].is_null() {
        assert_eq!(keys(&line["field"]), required(&p["field"]["oneOf"][1]));
    }
    if !line["actual"].is_null() {
        assert_eq!(keys(&line["actual"]), required(&schema["$defs"]["value"]));
    }
}

/// The total and the counts by code the CLI prints, as whole lines: `Errori: N`
/// once, then one `E_CODE: n` each. `None` if one is missing or malformed.
fn printed_counts(stdout: &str) -> Option<(u64, Vec<(String, u64)>)> {
    let mut totals = stdout.lines().filter_map(|l| l.strip_prefix("Errori: "));
    let (total, None) = (totals.next()?.parse().ok()?, totals.next()) else {
        return None;
    };
    let codes = stdout
        .lines()
        .filter(|l| l.starts_with("E_"))
        .map(|l| {
            let (code, count) = l.split_once(": ")?;
            Some((code.to_owned(), count.parse().ok()?))
        })
        .collect::<Option<_>>()?;
    Some((total, codes))
}

/// T-UR-153: a missing or different total and a count sharing only its first
/// digits are not the printed counts.
#[test]
fn printed_counts_are_exact() {
    let text = "Record non validi: 9\nErrori: 12\nRegole saltate: 4\n\nE_A: 10\nE_B: 2\n";
    let wanted = Some((12, vec![("E_A".to_owned(), 10), ("E_B".to_owned(), 2)]));
    assert_eq!(printed_counts(text), wanted);
    for (from, to) in [
        ("Errori: 12\n", ""),
        ("Errori: 12", "Errori: 1"),
        ("Errori: 12", "Errori: 12\nErrori: 12"),
        ("E_A: 10", "E_A: 100"),
        ("E_B: 2\n", ""),
    ] {
        assert_ne!(printed_counts(&text.replace(from, to)), wanted, "{to:?}");
    }
    let empty = "Errori: 0\n\nNessun errore trovato nella modalità scelta.\n";
    assert_eq!(printed_counts(empty), Some((0, vec![])));
}

fn check_agreement(run: &Run, input: &[u8], what: &str) {
    assert_eq!(run.csv[0], COLUMNS, "{what}: CSV header");
    assert_eq!(run.xlsx[0], COLUMNS, "{what}: XLSX header");
    let rows: Vec<_> = run.jsonl.iter().map(projection).collect();
    assert_eq!(run.csv[1..], rows[..], "{what}: CSV = JSONL");
    assert_eq!(run.xlsx[1..], rows[..], "{what}: XLSX = JSONL");
    // R3.2: the summary and the counts the CLI prints are those of the rows.
    let mut by_code = BTreeMap::<String, u64>::new();
    for row in &rows {
        *by_code.entry(row[0].clone()).or_default() += 1;
    }
    assert_eq!(run.summary["total_errors"], rows.len(), "{what}: summary");
    assert_eq!(
        run.summary["errors_by_code"],
        serde_json::json!(by_code),
        "{what}: errors_by_code"
    );
    assert_eq!(
        printed_counts(&String::from_utf8_lossy(&run.output.stdout)),
        Some((rows.len() as u64, by_code.into_iter().collect())),
        "{what}: stdout"
    );
    let records: Vec<&[u8]> = input
        .split(|b| *b == b'\n')
        .map(|r| r.strip_suffix(b"\r").unwrap_or(r))
        .collect();
    for line in &run.jsonl {
        conforms_to_schema_keys(line);
        // R3.6: the raw value is the record's bytes at the declared slot,
        // padding included (DET §29: never trimmed). A LocalOnly diagnostic
        // that names a field has read it, so its value is never absent
        // (T-UR-154); without a field there is no slot to compare.
        let field = &line["field"];
        if field.is_null() {
            continue;
        }
        let at = |key: &str| field[key].as_u64().unwrap() as usize;
        let record = records[line["line"].as_u64().unwrap() as usize - 1];
        let display = line["actual"]["display"].as_str();
        assert_eq!(
            Some(&record[at("start") - 1..at("end")]),
            raw(&line["actual"])
                .as_deref()
                .or(display.map(str::as_bytes)),
            "{what}: raw value of {}",
            field["id"]
        );
    }
}

#[test]
fn the_three_exports_agree_on_every_fixture_of_both_flows() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut runs = 0;
    for flow in ["CAD", "SIOC"] {
        let expected: Value =
            serde_json::from_slice(&fs::read(root.join(flow).join("expected.json")).unwrap())
                .unwrap();
        let version = expected["version"].as_str().unwrap();
        for (trace, cases) in expected["cases"].as_object().unwrap() {
            for (case, wanted) in cases.as_object().unwrap() {
                let dir = tempfile::tempdir().unwrap();
                let input = root.join(flow).join(trace).join(format!("{case}.dat"));
                let run = validate(dir.path(), flow, version, trace, &input, &[]);
                let what = format!("{flow} {trace} {case}");
                check_agreement(&run, &fs::read(&input).unwrap(), &what);
                // The hand-written slots: which diagnostics must have a value.
                let got: Vec<Value> = run
                    .jsonl
                    .iter()
                    .map(|l| {
                        let f = &l["field"];
                        serde_json::json!({"code": l["code"], "line": l["line"],
                            "field": f["id"], "start": f["start"], "end": f["end"]})
                    })
                    .collect();
                assert_eq!(Value::from(got), *wanted, "{what}");
                if run.jsonl.is_empty() {
                    // R3.8: an empty JSONL, header-only CSV and XLSX.
                    assert_eq!(fs::read(dir.path().join("errors.jsonl")).unwrap(), b"");
                    assert_eq!(run.csv.len(), 1);
                    assert_eq!(run.xlsx.len(), 1);
                }
                runs += 1;
            }
        }
    }
    assert_eq!(runs, 42);
}

/// R3.4, R3.5 (c, d): an 8-byte date slot of the block 04 structural schema
/// carries a separator, a quote, an accent, a formula-like and numeric-looking
/// values. Each is an E_INVALID_DATE whose raw value must survive unchanged.
#[test]
fn quotes_accents_formulas_and_leading_zeros_stay_text_in_every_format() {
    let dir = tempfile::tempdir().unwrap();
    let (schemas, references) = (dir.path().join("schemas"), dir.path().join("references"));
    fs::create_dir(&schemas).unwrap();
    fs::create_dir(&references).unwrap();
    let book = lintra::StructuralWorkbook::read(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/structural/regionale.xlsx"),
    )
    .unwrap();
    book.prepare(
        &schemas,
        &references,
        "ESEMPIO",
        "2026-03",
        &BTreeMap::from([(4, "N".to_owned())]),
    )
    .unwrap()
    .publish(false)
    .unwrap();
    let records = [
        "ABC01=1+1,\"è",
        "ABD0100123456",
        "ABE01001.1000",
        "ABF01C:\\dati\t",
    ];
    let input: PathBuf = dir.path().join("esempio è.txt");
    fs::write(&input, records.map(|r| format!("{r}\r\n")).concat()).unwrap();
    let out = dir.path().join("out");
    fs::create_dir(&out).unwrap();
    let run = validate(
        &out,
        "ESEMPIO",
        "2026-03.struttura.1",
        "1",
        &input,
        &[&schemas, &references],
    );
    check_agreement(&run, &fs::read(&input).unwrap(), "ESEMPIO");
    let got: Vec<_> = run
        .csv
        .iter()
        .skip(1)
        .map(|r| {
            (
                r[0].as_str(),
                r[4].as_str(),
                r[7].as_str(),
                r[9].as_str(),
                r[10].as_str(),
                r[11].as_str(),
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            ("E_INVALID_DATE", "1", "3", "6", "13", "=1+1,\"è"),
            ("E_INVALID_DATE", "2", "3", "6", "13", "00123456"),
            ("E_INVALID_DATE", "3", "3", "6", "13", "001.1000"),
            ("E_INVALID_DATE", "4", "3", "6", "13", "C:\\dati\t"),
        ]
    );
    // T-UR-094: the reading form stays in the JSONL beside the exact bytes.
    assert_eq!(
        run.jsonl[3]["actual"],
        serde_json::json!({"display":"C:\\\\dati\\t","raw_hex":"43 3A 5C 64 61 74 69 09"})
    );
    // The quoted CSV cell is the RFC 4180 form of the raw value.
    let csv = fs::read_to_string(out.join("errors.csv")).unwrap();
    assert!(csv.contains(",\"=1+1,\"\"è\","));
}

/// Takes away, or gives back, the right to create files in a folder.
fn set_writable(folder: &Path, writable: bool) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if writable { 0o700 } else { 0o500 };
        fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
    }
    // Everyone, S-1-1-0: an explicit denial binds an administrator too.
    #[cfg(windows)]
    {
        let change = if writable {
            ["/remove:d", "*S-1-1-0"]
        } else {
            ["/deny", "*S-1-1-0:(WD,AD)"]
        };
        let out = Command::new("icacls")
            .arg(folder)
            .args(change)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }
}

/// R3.9: an unwritable destination is a CLI failure (exit 1), without a panic
/// and without leaving any report, partial or complete, behind. The same
/// command on a writable folder publishes, so each refusal is about its
/// destination and nothing earlier (T-UR-156).
#[test]
fn an_unwritable_destination_leaves_no_report() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/CAD/A/date.dat");
    let dir = tempfile::tempdir().unwrap();
    let run = |out: &Path| {
        lintra()
            .args(["validate", "--encoding", "utf8", "--flow", "CAD"])
            .args([
                "--schema-version",
                "2024-06.runtime-candidate.1",
                "--trace",
                "A",
                "--input",
            ])
            .arg(&root)
            .arg("--errors")
            .arg(out.join("errors.jsonl"))
            .arg("--csv")
            .arg(out.join("errors.csv"))
            .arg("--xlsx")
            .arg(out.join("report.xlsx"))
            .arg("--summary")
            .arg(out.join("summary.json"))
            .output()
            .unwrap()
    };
    let open = dir.path().join("scrivibile");
    fs::create_dir(&open).unwrap();
    let output = run(&open);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(fs::read_dir(&open).unwrap().count(), 4);
    let refused = |output: &Output, reasons: &[&str]| {
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = stderr.trim_end().strip_prefix("comando non riuscito: ");
        assert!(reasons.contains(&reason.unwrap()), "{stderr}");
    };
    const STAGING: &str = "impossibile preparare o pubblicare il report";
    // The destination folder is a regular file. Unix refuses to resolve the
    // path; Windows calls it not found and stops when the file is created.
    let file = dir.path().join("not-a-folder");
    fs::write(&file, b"keep").unwrap();
    refused(
        &run(&file),
        &["è richiesta una cartella (codice di sistema 20)", STAGING],
    );
    assert_eq!(fs::read(&file).unwrap(), b"keep");
    // An existing folder where this account may not create files, on each OS.
    let locked = dir.path().join("sola lettura");
    fs::create_dir(&locked).unwrap();
    set_writable(&locked, false);
    let probe = fs::File::create(locked.join("probe")).map_err(|e| e.kind());
    let output = run(&locked);
    set_writable(&locked, true);
    assert_eq!(
        probe.err(),
        Some(std::io::ErrorKind::PermissionDenied),
        "the folder is not read-only for this account: R3.9 is not tested"
    );
    refused(&output, &[STAGING]);
    assert_eq!(fs::read_dir(&locked).unwrap().count(), 0);
}

/// Review R1-02: SIGINT while the CSV is being replayed, i.e. after
/// `RunCompleted`, does not rewrite the outcome (T-P8-05). The run with
/// violations still exits 2 and publishes its reports; before the fix it
/// exited 1 with "report export was cancelled". Cancelling before or during
/// the validation keeps 130 (`cli_validate::sigint_returns_130_…`).
#[cfg(target_os = "linux")]
#[test]
fn sigint_during_the_csv_keeps_the_completed_outcome() {
    use std::{process::Stdio, thread, time::Duration};
    let dir = tempfile::tempdir().unwrap();
    let record =
        fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/CAD/A/date.dat"))
            .unwrap();
    let input = dir.path().join("input.dat");
    // One invalid date per record: 100 000 CSV rows, long enough to signal.
    fs::write(&input, record.repeat(100_000)).unwrap();
    let (csv, summary) = (
        dir.path().join("errors.csv"),
        dir.path().join("summary.json"),
    );
    fs::write(&csv, b"old csv").unwrap();
    fs::write(&summary, b"old summary").unwrap();
    let child = lintra()
        .args(["validate", "--encoding", "utf8", "--flow", "CAD"])
        .args([
            "--schema-version",
            "2024-06.runtime-candidate.1",
            "--trace",
            "A",
            "--input",
        ])
        .arg(&input)
        .arg("--csv")
        .arg(&csv)
        .arg("--summary")
        .arg(&summary)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id().to_string();
    let mut child = owned_child::Owned(Some(child));
    let part = dir.path().join("errors.csv.part");
    let mut signalled = false;
    for _ in 0..24_000 {
        if child.0.as_mut().unwrap().try_wait().unwrap().is_some() {
            break;
        }
        if fs::metadata(&part).is_ok_and(|m| m.len() > 8192) {
            let kill = Command::new("kill").args(["-INT", &pid]).status().unwrap();
            signalled = kill.success();
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let out = child.wait(Duration::from_secs(120));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(signalled, "the CSV phase ended before the signal: {stderr}");
    assert!(stderr.contains("run_completed"), "{stderr}");
    assert!(!stderr.contains("cancelled"), "{stderr}");
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    let rows = csv_rows(&fs::read(&csv).unwrap());
    assert_eq!(rows.len(), 100_001, "header and one row per record");
    let summary: Value = serde_json::from_slice(&fs::read(&summary).unwrap()).unwrap();
    assert_eq!(summary["total_errors"], 100_000);
    assert!(!part.exists());
    assert!(!dir.path().join("summary.json.part").exists());
}

/// D-21: `history preview` runs the Full of CAD on the snapshot workflow the
/// desktop Full runs. Every R1.8 case of every trace in one file per trace:
/// the reports name all five traces, the preview writes nothing into the
/// archive, and a missing trace is refused (no omission consent in the CLI),
/// as is `--review`: the CLI never commits a CAD history.
#[test]
fn history_preview_runs_the_full_of_cad_and_never_writes_the_archive() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/CAD");
    let dir = target_dir::target_dir();
    let key = dir.path().join("key/k.key");
    // The key file must sit in an owner-only folder on each OS (0700, or a
    // protected DACL on Windows), as the CLI checks before reading it.
    drop(lintra::PrivateDirectory::provision(&dir.path().join("key")).unwrap());
    fs::write(&key, [0xaa; 32]).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&key, fs::Permissions::from_mode(0o600)).unwrap();
    }
    let archive = dir.path().join("archive");
    let init = lintra()
        .args(["history", "init", "--key-id", "k1", "--archive"])
        .arg(&archive)
        .arg("--key-file")
        .arg(&key)
        .output()
        .unwrap();
    assert_eq!(init.status.code(), Some(0), "{init:?}");
    let before = contents(&archive);
    let traces = ["A", "B1", "B2", "C", "D"];
    // `cases`: the fixture files of a trace that go into its input.
    let preview =
        |traces: &[&str], out: &str, review: bool, cases: &dyn Fn(&str) -> Vec<PathBuf>| {
            let out = dir.path().join(out);
            fs::create_dir(&out).unwrap();
            let mut command = lintra();
            command.args(["history", "preview", "--flow", "CAD", "--encoding", "utf8"]);
            command.args(["--schema-version", "2024-06.runtime-candidate.1"]);
            for parameter in ["sending_ulss=501", "year=2026", "quarter=1"] {
                command.args(["--parameter", parameter]);
            }
            for trace in traces {
                let cases = cases(trace);
                let data = out.join(format!("{trace}.dat"));
                fs::write(
                    &data,
                    cases
                        .iter()
                        .flat_map(|c| fs::read(c).unwrap())
                        .collect::<Vec<_>>(),
                )
                .unwrap();
                command
                    .arg("--trace-input")
                    .arg(format!("{trace}={}", data.display()));
            }
            command.args(["--key-id", "k1", "--submission-id", "preview"]);
            if review {
                command.arg("--review");
            }
            command
                .arg("--archive")
                .arg(&archive)
                .arg("--key-file")
                .arg(&key);
            for (flag, file) in [
                ("--errors", "errors.jsonl"),
                ("--csv", "errors.csv"),
                ("--xlsx", "report.xlsx"),
                ("--summary", "summary.json"),
                ("--audit", "audit.jsonl"),
                ("--audit-summary", "audit-summary.json"),
            ] {
                command.arg(flag).arg(out.join(file));
            }
            (command.output().unwrap(), out)
        };
    let every = |trace: &str| {
        let mut cases: Vec<_> = fs::read_dir(fixtures.join(trace))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        cases.sort();
        cases
    };
    let (output, out) = preview(&traces, "full", false, &every);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let jsonl = fs::read_to_string(out.join("errors.jsonl")).unwrap();
    let rows = csv_rows(&fs::read(out.join("errors.csv")).unwrap());
    let cells = xlsx_rows(&out.join("report.xlsx"));
    assert_eq!(rows.len(), jsonl.lines().count() + 1);
    assert_eq!(cells, rows);
    // R3.7: each format names every trace, on its own (T-UR-155).
    let wanted: BTreeSet<String> = traces.iter().map(|t| (*t).to_owned()).collect();
    let named: BTreeSet<String> = jsonl
        .lines()
        .map(|l| projection(&serde_json::from_str(l).unwrap())[3].clone())
        .collect();
    assert_eq!(named, wanted, "JSONL");
    let named = |rows: &[Vec<String>]| -> BTreeSet<_> {
        rows[1..].iter().map(|row| row[3].clone()).collect()
    };
    assert_eq!(named(&rows), wanted, "CSV");
    assert_eq!(named(&cells), wanted, "XLSX");
    assert_eq!(contents(&archive), before, "a preview never commits");
    // A missing trace, and an approval request: both refused, nothing written.
    for (traces, out, review) in [
        (&traces[..4], "partial", false),
        (&traces[..], "review", true),
    ] {
        let (output, out) = preview(traces, out, review, &every);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(!String::from_utf8_lossy(&output.stderr).contains("panicked"));
        assert!(!out.join("errors.jsonl").exists());
        assert_eq!(contents(&archive), before);
    }
    // A valid Full (C and D empty: their valid fixtures overlap in time with
    // B2's) is a complete preview: exit 0, reports published, no commit.
    let valid = |trace: &str| match trace {
        "C" | "D" => Vec::new(),
        _ => vec![fixtures.join(trace).join("valid.dat")],
    };
    let (output, out) = preview(&traces, "valid", false, &valid);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains(r#""new_commit":false"#));
    assert_eq!(fs::read(out.join("errors.jsonl")).unwrap(), b"");
    assert_eq!(contents(&archive), before, "a valid preview never commits");
    // T-UR-180: with an interrupted write still to recover, the refused review
    // leaves the database and its journal as they are; `history check`, which
    // may write, recovers them. PERSIST keeps the journal SQLite created, so
    // its bytes can be put back without a process holding a lock.
    let (db, journal) = (archive.join("lintra.db"), archive.join("lintra.db-journal"));
    let writer = rusqlite::Connection::open(&db).unwrap();
    writer
        .execute_batch(
            "PRAGMA journal_mode=PERSIST; PRAGMA synchronous=FULL; PRAGMA cache_size=1; BEGIN; \
             CREATE TABLE junk(x); \
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<64) \
             INSERT INTO junk SELECT randomblob(3000) FROM n;",
        )
        .unwrap();
    let hot = (fs::read(&db).unwrap(), fs::read(&journal).unwrap());
    writer.execute_batch("ROLLBACK").unwrap();
    drop(writer);
    fs::write(&db, &hot.0).unwrap();
    fs::write(&journal, &hot.1).unwrap();
    let pending = contents(&archive);
    assert_ne!(pending, before);
    let (output, out) = preview(&traces, "review-hot", true, &valid);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("--review"));
    assert!(!out.join("errors.jsonl").exists());
    assert!(
        contents(&archive) == pending,
        "the refusal wrote the archive"
    );
    // The preview reads the archive only: it waits for the recovery, says how
    // to run it and writes nothing (author, 30 December 2026).
    let (output, out) = preview(&traces, "hot", false, &valid);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("lintra history check"), "{stderr}");
    assert!(!out.join("errors.jsonl").exists());
    assert!(contents(&archive) == pending, "the preview wrote");
    let check = lintra()
        .args(["history", "check", "--key-id", "k1", "--archive"])
        .arg(&archive)
        .arg("--key-file")
        .arg(&key)
        .output()
        .unwrap();
    assert_eq!(check.status.code(), Some(0), "{check:?}");
    assert!(contents(&archive) == before, "the journal was not hot");
    let (output, _) = preview(&traces, "recovered", false, &valid);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(contents(&archive) == before, "the preview wrote");
}

/// Every file of a folder tree with its bytes, by relative path.
fn contents(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                files.insert(path.strip_prefix(root).unwrap().to_path_buf(), bytes);
            }
        }
    }
    files
}
