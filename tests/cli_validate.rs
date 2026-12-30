//! Real binary processes with synthetic data, native paths and isolated bundles.
#[cfg(target_os = "linux")]
#[path = "support/owned_child.rs"]
mod owned_child;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Fixture {
    root: PathBuf,
}
impl Fixture {
    fn new(input: &[u8]) -> Self {
        let root = std::env::temp_dir().join(format!(
            "lintra validate à {} {} {}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("schemas/SYNTHETIC/v1")).unwrap();
        fs::create_dir(root.join("reference-data")).unwrap();
        fs::create_dir(root.join("unrelated cwd")).unwrap();
        fs::write(
            root.join("schemas/SYNTHETIC/v1/flow.json"),
            include_bytes!("fixtures/application/schema.json"),
        )
        .unwrap();
        fs::write(root.join("input data.txt"), input).unwrap();
        Self { root }
    }
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_lintra"));
        command
            .current_dir(self.root.join("unrelated cwd"))
            .env_remove("LINTRA_SCHEMA_DIR")
            .env_remove("LINTRA_REFERENCE_DATA_DIR")
            .args([
                "validate",
                "--flow",
                "SYNTHETIC",
                "--schema-version",
                "v1",
                "--trace",
                "T1",
                "--encoding",
                "utf8",
            ])
            .arg("--input")
            .arg(self.root.join("input data.txt"))
            .arg("--schema-dir")
            .arg(self.root.join("schemas"))
            .arg("--reference-data-dir")
            .arg(self.root.join("reference-data"));
        command
    }
    fn run(&self) -> Output {
        self.with_outputs("errors.jsonl", "summary.json")
    }
    fn with_outputs(&self, errors: &str, summary: &str) -> Output {
        self.command()
            .arg("--output")
            .arg(self.root.join(errors))
            .arg("--summary")
            .arg(self.root.join(summary))
            .output()
            .unwrap()
    }
    fn assert_no_parts(&self) {
        assert!(!self.root.join("errors.jsonl.part").exists());
        assert!(!self.root.join("summary.json.part").exists());
    }
    fn old_reports(&self) {
        fs::write(self.root.join("errors.jsonl"), b"old errors").unwrap();
        fs::write(self.root.join("summary.json"), b"old summary").unwrap();
    }
    fn assert_old(&self) {
        assert_eq!(
            fs::read(self.root.join("errors.jsonl")).unwrap(),
            b"old errors"
        );
        assert_eq!(
            fs::read(self.root.join("summary.json")).unwrap(),
            b"old summary"
        );
        self.assert_no_parts();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}
#[test]
fn valid_process_publishes_empty_jsonl_and_audited_local_summary() {
    let file = Fixture::new(b"001A  \r\n");
    file.old_reports();
    let out = file.run();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    assert!(text(&out.stdout).starts_with("Esito: VALIDO\nModalità: solo controlli locali"));
    assert!(text(&out.stdout).contains("Nessun errore trovato nella modalità scelta."));
    assert!(fs::read(file.root.join("errors.jsonl")).unwrap().is_empty());
    let bytes = fs::read(file.root.join("summary.json")).unwrap();
    assert!(!bytes.starts_with(&[239, 187, 191]));
    assert!(!bytes.contains(&b'\r'));
    let summary: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(summary["result"], "VALID");
    assert_eq!(summary["validation_mode"], "local_only");
    assert_eq!(summary["records_processed"], 1);
    assert_eq!(summary["inputs"][0]["bytes_read"], 8);
    assert_eq!(summary["inputs"][0]["completion"]["kind"], "complete");
    assert_eq!(summary["inputs"][0]["file_name"], "input data.txt");
    for line in text(&out.stderr).lines() {
        let event: serde_json::Value = serde_json::from_str(line).unwrap();
        assert!(event["event"].is_string());
        assert!(!line.contains("001A"));
    }
    assert!(text(&out.stderr).contains("run_completed"));
    file.assert_no_parts();
}
#[test]
fn normative_invalidity_returns_two_with_real_streamed_diagnostics() {
    let file = Fixture::new(b"002A  \n\n");
    let out = file.run();
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert!(text(&out.stdout).starts_with("Esito: NON VALIDO\n"));
    let bytes = fs::read(file.root.join("errors.jsonl")).unwrap();
    let errors: Vec<serde_json::Value> = text(&bytes)
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0]["code"], "E_INVALID_DOMAIN");
    assert_eq!(errors[1]["code"], "E_RECORD_LENGTH");
    assert!(!bytes.contains(&b'\r'));
    let summary: serde_json::Value =
        serde_json::from_slice(&fs::read(file.root.join("summary.json")).unwrap()).unwrap();
    assert_eq!(summary["records_processed"], 2);
    assert_eq!(summary["invalid_records"], 2);
    file.assert_no_parts();
}
#[test]
fn bom_and_schema_failures_preserve_existing_reports_and_clean_parts() {
    for schema_error in [false, true] {
        let file = Fixture::new(b"\xef\xbb\xbf001A  \n");
        file.old_reports();
        if schema_error {
            fs::write(file.root.join("schemas/SYNTHETIC/v1/flow.json"), b"{}").unwrap();
        }
        let out = file.run();
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
        assert!(text(&out.stderr).contains("comando non riuscito:"));
        file.assert_old();
    }
}
#[test]
fn missing_input_and_missing_selected_schema_are_technical_without_fallback() {
    for missing_input in [false, true] {
        let file = Fixture::new(b"001A  \n");
        file.old_reports();
        if missing_input {
            fs::remove_file(file.root.join("input data.txt")).unwrap();
        } else if cfg!(feature = "synthetic-bundle") {
            // D-12: the embedded SYNTHETIC snapshot of this test build would
            // answer the key (tests/bundle_cli.rs); the build without it
            // keeps proving the technical error.
            continue;
        } else {
            fs::remove_file(file.root.join("schemas/SYNTHETIC/v1/flow.json")).unwrap();
        }
        assert_eq!(file.run().status.code(), Some(1));
        file.assert_old();
    }
}
#[test]
fn output_collisions_cannot_replace_input_bundle_or_each_other() {
    let file = Fixture::new(b"001A  \n");
    for (errors, summary) in [
        ("input data.txt", "summary.json"),
        ("errors.jsonl", "errors.jsonl"),
        ("errors.jsonl", "errors.jsonl.part"),
        ("schemas/SYNTHETIC/v1/flow.json", "summary.json"),
        ("reference-data/new.json", "summary.json"),
    ] {
        assert_eq!(file.with_outputs(errors, summary).status.code(), Some(1));
        assert_eq!(
            fs::read(file.root.join("input data.txt")).unwrap(),
            b"001A  \n"
        );
        assert_eq!(
            fs::read(file.root.join("schemas/SYNTHETIC/v1/flow.json")).unwrap(),
            include_bytes!("fixtures/application/schema.json")
        );
        file.assert_no_parts();
    }
}
#[test]
fn second_output_creation_failure_aborts_first_and_preserves_foreign_part() {
    let file = Fixture::new(b"001A  \n");
    file.old_reports();
    fs::write(
        file.root.join("summary.json.part"),
        b"foreign pending output",
    )
    .unwrap();
    assert_eq!(file.run().status.code(), Some(1));
    assert!(!file.root.join("errors.jsonl.part").exists());
    assert_eq!(
        fs::read(file.root.join("summary.json.part")).unwrap(),
        b"foreign pending output"
    );
    assert_eq!(
        fs::read(file.root.join("errors.jsonl")).unwrap(),
        b"old errors"
    );
}
#[test]
fn version_is_a_real_process_success_with_version_and_provenance() {
    let out = Command::new(env!("CARGO_BIN_EXE_lintra"))
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        text(&out.stdout),
        concat!(
            "lintra ",
            env!("CARGO_PKG_VERSION"),
            " (commit ",
            env!("LINTRA_BUILD_COMMIT"),
            ")\n"
        )
    );
    assert!(out.stderr.is_empty());
}

/// A real failed stdout write must abort both pending report files. /dev/full is
/// a Linux device, so native Windows coverage uses the portable sink tests.
#[cfg(target_os = "linux")]
#[test]
fn human_output_failure_aborts_reports_before_publication() {
    let file = Fixture::new(b"001A  \n");
    file.old_reports();
    let out = file
        .command()
        .arg("--errors")
        .arg(file.root.join("errors.jsonl"))
        .arg("--summary")
        .arg(file.root.join("summary.json"))
        .stdout(
            fs::OpenOptions::new()
                .write(true)
                .open("/dev/full")
                .unwrap(),
        )
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    file.assert_old();
}

/// T-UR-172: with a stderr that cannot be written the CLI still exits 1, both
/// when the run's first event fails there and when only the diagnosis does.
#[cfg(target_os = "linux")]
#[test]
fn an_unwritable_stderr_is_a_technical_exit_and_never_a_panic() {
    let file = Fixture::new(b"001A  \n");
    file.old_reports();
    for case in ["event", "diagnosis"] {
        let summary = file.root.join(if case == "diagnosis" {
            "absent/s.json"
        } else {
            "summary.json"
        });
        let out = file
            .command()
            .arg("--errors")
            .arg(file.root.join("errors.jsonl"))
            .arg("--summary")
            .arg(summary)
            .stderr(
                fs::OpenOptions::new()
                    .write(true)
                    .open("/dev/full")
                    .unwrap(),
            )
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1), "{case}");
        file.assert_old();
    }
}

/// T-UR-171: a budget configuration that is not a regular file is refused at
/// once. A named pipe without a writer used to hold the CLI, deaf to Ctrl+C.
#[cfg(target_os = "linux")]
#[test]
fn a_budget_configuration_that_is_not_a_regular_file_never_waits() {
    let file = Fixture::new(b"001A  \n");
    file.old_reports();
    let pipe = file.root.join("budget pipe");
    assert!(
        Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .unwrap()
            .success()
    );
    for budget in [
        pipe,
        "/dev/zero".into(),
        file.root.join("schemas/SYNTHETIC"),
    ] {
        let child = file
            .command()
            .arg("--errors")
            .arg(file.root.join("errors.jsonl"))
            .arg("--summary")
            .arg(file.root.join("summary.json"))
            .arg("--resource-budget")
            .arg(&budget)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let out = owned_child::Owned(Some(child)).wait(std::time::Duration::from_secs(20));
        assert_eq!(out.status.code(), Some(1), "{budget:?}");
        assert!(
            text(&out.stderr).contains("richiede file regolari"),
            "{budget:?}: {}",
            text(&out.stderr)
        );
        file.assert_old();
    }
}

/// T-UR-173: the diagnosis counts the files already visible. A folder that can
/// be written but not read lets the rename through and fails the sync after it;
/// an output path that is a folder fails the rename itself.
#[cfg(target_os = "linux")]
#[test]
fn a_publication_failure_counts_the_outputs_already_visible() {
    use std::os::unix::fs::PermissionsExt;
    for (locked, blocked, persistent, count) in [
        ("errors", "", true, 1),
        ("summary", "", true, 2),
        ("summary", "", false, 1),
        ("csv", "", true, 3),
        ("xlsx", "", true, 4),
        ("", "summary", true, 1),
        ("", "summary", false, 0),
        ("", "xlsx", true, 3),
    ] {
        let file = Fixture::new(b"001A  \n");
        let unreadable = file.root.join("write only");
        fs::create_dir(&unreadable).unwrap();
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o300)).unwrap();
        assert!(
            fs::File::open(&unreadable).is_err(),
            "the folder is readable: this test needs an ordinary account"
        );
        let mut command = file.command();
        let mut paths = Vec::new();
        for flag in ["errors", "summary", "csv", "xlsx"] {
            if flag == "errors" && !persistent {
                continue;
            }
            let folder = if flag == locked {
                &unreadable
            } else {
                &file.root
            };
            let path = folder.join(format!("{flag}.out"));
            if flag == blocked {
                fs::create_dir(&path).unwrap();
            }
            command.arg(format!("--{flag}")).arg(&path);
            paths.push(path);
        }
        let out = command.output().unwrap();
        let visible = paths.iter().filter(|path| path.is_file()).count();
        let parts = paths
            .iter()
            .filter(|path| PathBuf::from(format!("{}.part", path.display())).exists())
            .count();
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o700)).unwrap();
        let case = format!("{locked}{blocked} {persistent}: {}", text(&out.stderr));
        assert_eq!(out.status.code(), Some(1), "{case}");
        assert_eq!((visible, parts), (count, 0), "{case}");
        assert!(
            text(&out.stderr).contains(&format!("; report già pubblicati: {count}\n")),
            "{case}"
        );
        assert_eq!(
            text(&out.stderr).contains("non ha confermato la scrittura su disco"),
            !locked.is_empty(),
            "{case}"
        );
    }
}

/// T-UR-175: Ctrl+C while the budget reads the inputs, the first time or for
/// the check before the run. The sparse input keeps each reading long enough.
#[cfg(target_os = "linux")]
#[test]
fn sigint_during_the_budget_preflight_says_cancelled_and_preserves_old_reports() {
    for recheck in [false, true] {
        let file = Fixture::new(b"");
        fs::OpenOptions::new()
            .write(true)
            .open(file.root.join("input data.txt"))
            .unwrap()
            .set_len(if recheck { 192 << 20 } else { 64 << 30 })
            .unwrap();
        file.old_reports();
        let budget = file.root.join("budget.json");
        fs::write(&budget, br#"{"version":1,"measurement_source":"synthetic","input_bytes":null,"reference_bytes":null}"#).unwrap();
        let child = file
            .command()
            .arg("--errors")
            .arg(file.root.join("errors.jsonl"))
            .arg("--summary")
            .arg(file.root.join("summary.json"))
            .arg("--resource-budget")
            .arg(budget)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let pid = child.id();
        let child = owned_child::Owned(Some(child));
        // The first reading holds the input open; the outputs exist only from
        // the second one on.
        let input = fs::canonicalize(file.root.join("input data.txt")).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let reached = || {
            if recheck {
                return file.root.join("summary.json.part").exists();
            }
            fs::read_dir(format!("/proc/{pid}/fd")).is_ok_and(|entries| {
                entries
                    .flatten()
                    .any(|entry| fs::read_link(entry.path()).is_ok_and(|path| path == input))
            })
        };
        while !reached() {
            assert!(
                std::time::Instant::now() < deadline,
                "preflight not reached"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let signal = Command::new("kill")
            .args(["-INT", &pid.to_string()])
            .status()
            .unwrap();
        assert!(signal.success());
        let out = child.wait(std::time::Duration::from_secs(60));
        assert_eq!(out.status.code(), Some(130), "{}", text(&out.stderr));
        assert_eq!(
            text(&out.stdout),
            "Result: CANCELLED\nValidazione annullata prima dell'avvio: i risultati sono incompleti.\n"
        );
        assert!(!text(&out.stderr).contains("run_started"));
        file.assert_old();
    }
}

#[cfg(unix)]
#[test]
fn symlink_alias_of_input_is_rejected_without_modifying_source() {
    let file = Fixture::new(b"001A  \n");
    std::os::unix::fs::symlink(
        file.root.join("input data.txt"),
        file.root.join("alias.jsonl"),
    )
    .unwrap();
    assert_eq!(
        file.with_outputs("alias.jsonl", "summary.json")
            .status
            .code(),
        Some(1)
    );
    assert_eq!(
        fs::read(file.root.join("input data.txt")).unwrap(),
        b"001A  \n"
    );
    assert!(!file.root.join("alias.jsonl.part").exists());
}

/// Wait for an actual service event before signalling a long-running real CLI.
/// The retained stderr reader prevents a closed pipe from masking cancellation.
#[cfg(target_os = "linux")]
#[test]
fn sigint_returns_130_and_preserves_old_reports() {
    use std::{
        io::{BufRead, BufReader, Read, Write},
        process::Stdio,
    };
    let file = Fixture::new(b"");
    let mut input = fs::File::create(file.root.join("input data.txt")).unwrap();
    let block = b"001A  \n".repeat(8192);
    for _ in 0..128 {
        input.write_all(&block).unwrap();
    }
    drop(input);
    file.old_reports();
    fs::write(file.root.join("report.xlsx"), b"old workbook").unwrap();
    let child = file
        .command()
        .arg("--errors")
        .arg(file.root.join("errors.jsonl"))
        .arg("--summary")
        .arg(file.root.join("summary.json"))
        .arg("--xlsx")
        .arg(file.root.join("report.xlsx"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let pid = child.id().to_string();
    let mut child = owned_child::Owned(Some(child));
    let mut stderr = BufReader::new(child.0.as_mut().unwrap().stderr.take().unwrap());
    let mut first = String::new();
    stderr.read_line(&mut first).unwrap();
    assert_eq!(first, "{\"event\":\"run_started\"}\n");
    let signal = Command::new("kill").args(["-INT", &pid]).status().unwrap();
    assert!(signal.success(), "failed to send SIGINT to CLI process");
    let out = child.wait(std::time::Duration::from_secs(120));
    assert_eq!(out.status.code(), Some(130));
    assert!(text(&out.stdout).starts_with("Esito: ANNULLATO\n"));
    assert!(text(&out.stdout).contains("i risultati sono incompleti"));
    assert!(!text(&out.stdout).contains("Nessun errore trovato"));
    let mut events = String::new();
    stderr.read_to_string(&mut events).unwrap();
    assert!(events.contains("run_completed"));
    file.assert_old();
    assert_eq!(
        fs::read(file.root.join("report.xlsx")).unwrap(),
        b"old workbook"
    );
    assert!(!file.root.join("report.xlsx.part").exists());
}

/// No command is a syntax error, while explicit help/version remain successful.
#[test]
fn process_without_options_is_technical_and_help_is_successful() {
    for args in [vec![], vec!["--help"], vec!["validate", "--help"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_lintra"))
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(if args.is_empty() { 1 } else { 0 }));
        if args.is_empty() {
            assert!(!out.stderr.is_empty());
        } else {
            assert!(!out.stdout.is_empty());
        }
    }
}

/// A request builder with no root flags lets production resolution exercise the
/// actual child environment and executable location, independent of test cwd.
fn request(file: &Fixture, executable: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(executable);
    cmd.current_dir(file.root.join("unrelated cwd"))
        .env_remove("LINTRA_SCHEMA_DIR")
        .env_remove("LINTRA_REFERENCE_DATA_DIR")
        .args([
            "validate",
            "--flow",
            "SYNTHETIC",
            "--schema-version",
            "v1",
            "--trace",
            "T1",
            "--encoding",
            "utf8",
        ])
        .arg("--input")
        .arg(file.root.join("input data.txt"))
        .arg("--errors")
        .arg(file.root.join("errors.jsonl"))
        .arg("--summary")
        .arg(file.root.join("summary.json"));
    cmd
}
#[test]
fn complete_cli_pair_overrides_broken_environment_in_a_real_process() {
    let file = Fixture::new(b"001A  \n");
    let out = file
        .command()
        .env("LINTRA_SCHEMA_DIR", file.root.join("missing schemas"))
        .env(
            "LINTRA_REFERENCE_DATA_DIR",
            file.root.join("missing reference"),
        )
        .arg("--errors")
        .arg(file.root.join("errors.jsonl"))
        .arg("--summary")
        .arg(file.root.join("summary.json"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    file.assert_no_parts();
}
#[test]
fn actual_environment_pair_resolves_and_partial_pair_fails_without_fallback() {
    let file = Fixture::new(b"001A  \n");
    let out = request(&file, env!("CARGO_BIN_EXE_lintra"))
        .env("LINTRA_SCHEMA_DIR", file.root.join("schemas"))
        .env(
            "LINTRA_REFERENCE_DATA_DIR",
            file.root.join("reference-data"),
        )
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    file.old_reports();
    let partial = request(&file, env!("CARGO_BIN_EXE_lintra"))
        .env("LINTRA_SCHEMA_DIR", file.root.join("schemas"))
        .output()
        .unwrap();
    assert_eq!(partial.status.code(), Some(1));
    assert!(text(&partial.stderr).contains("cartella dati esterna incompleta"));
    file.assert_old();
}
// Concurrent process spawning can transiently hold the just-copied executable
// open on Linux (observed ETXTBSY). Retry only that spawn error, at most 100ms;
// exit status/report assertions stay exact and every other error fails at once.
fn copied_output(command: &mut Command) -> Output {
    let mut retries = 0;
    loop {
        match command.output() {
            Ok(output) => return output,
            Err(error)
                if error.kind() == std::io::ErrorKind::ExecutableFileBusy && retries < 20 =>
            {
                retries += 1;
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err(error) => panic!("copied executable spawn failed: {error}"),
        }
    }
}
#[test]
fn copied_executable_resolves_adjacent_bundle_but_never_falls_back_from_selected_env() {
    let file = Fixture::new(b"001A  \n");
    let portable = file.root.join("portable binary");
    fs::create_dir(&portable).unwrap();
    let executable = portable.join(format!("lintra{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_lintra"), &executable).unwrap();
    fs::rename(file.root.join("schemas"), portable.join("schemas")).unwrap();
    fs::rename(
        file.root.join("reference-data"),
        portable.join("reference-data"),
    )
    .unwrap();
    let out = copied_output(&mut request(&file, &executable));
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    file.old_reports();
    fs::create_dir(file.root.join("empty schemas")).unwrap();
    fs::create_dir(file.root.join("empty reference")).unwrap();
    let selected = copied_output(
        request(&file, &executable)
            .env("LINTRA_SCHEMA_DIR", file.root.join("empty schemas"))
            .env(
                "LINTRA_REFERENCE_DATA_DIR",
                file.root.join("empty reference"),
            ),
    );
    if cfg!(feature = "synthetic-bundle") {
        // D-12: the selected (empty) external bundle lacks the key, so the
        // embedded SYNTHETIC snapshot of this test build answers it; the
        // adjacent bundle is still never used.
        assert_eq!(
            selected.status.code(),
            Some(0),
            "{}",
            text(&selected.stderr)
        );
        let summary: serde_json::Value =
            serde_json::from_slice(&fs::read(file.root.join("summary.json")).unwrap()).unwrap();
        assert_eq!(summary["bundle_source"], "embedded");
    } else {
        assert_eq!(selected.status.code(), Some(1));
        assert!(selected.stdout.is_empty());
        file.assert_old();
    }
}

/// A compiler-supported range must also pass the record capability preflight
/// and reach the normative pipeline when invoked through the executable.
#[test]
fn numeric_range_runs_through_service_and_returns_normative_invalidity() {
    let file = Fixture::new(b"002A  \n");
    let path = file.root.join("schemas/SYNTHETIC/v1/flow.json");
    let mut schema: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    schema["traces"][0]["fields"][0]["constraints"] =
        serde_json::json!([{"kind":"numeric_range","min":1,"max":1}]);
    fs::write(path, serde_json::to_vec(&schema).unwrap()).unwrap();
    let out = file.run();
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    let bytes = fs::read(file.root.join("errors.jsonl")).unwrap();
    let errors: Vec<serde_json::Value> = text(&bytes)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0]["code"], "E_OUT_OF_RANGE");
    file.assert_no_parts();
}

#[test]
fn calendar_dates_reach_real_record_validation_with_valid_and_invalid_outcomes() {
    for (date, expected) in [(b"29022000A  \n", 0), (b"29021900A  \n", 2)] {
        let file = Fixture::new(date);
        let path = file.root.join("schemas/SYNTHETIC/v1/flow.json");
        let mut schema: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        schema["traces"][0]["record_length"] = 11.into();
        schema["traces"][0]["fields"][0]["physical"] = serde_json::json!({"type":"date","start":1,"length":8,"format":"DDMMYYYY","alignment":{"kind":"exact"}});
        schema["traces"][0]["fields"][0]["constraints"] =
            serde_json::json!([{"kind":"date","format":"DDMMYYYY","calendar_valid":true}]);
        schema["traces"][0]["fields"][1]["physical"]["start"] = 9.into();
        fs::write(path, serde_json::to_vec(&schema).unwrap()).unwrap();
        let out = file.run();
        assert_eq!(out.status.code(), Some(expected), "{}", text(&out.stderr));
        let bytes = fs::read(file.root.join("errors.jsonl")).unwrap();
        if expected == 0 {
            assert!(bytes.is_empty());
        } else {
            let errors: Vec<serde_json::Value> = text(&bytes)
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect();
            assert_eq!(errors.len(), 1);
            assert_eq!(errors[0]["code"], "E_INVALID_DATE");
        }
        file.assert_no_parts();
    }
}

/// A compiled regex is usable through the real service and atomic reports;
/// invalid programs fail schema compilation before any report is published.
#[test]
fn regex_constraints_reach_cli_and_invalid_patterns_fail_before_reporting() {
    for (pattern, exit) in [("^A$", 0), ("^B$", 2), ("[", 1)] {
        let file = Fixture::new(b"001A  \n");
        let path = file.root.join("schemas/SYNTHETIC/v1/flow.json");
        let mut schema: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        schema["traces"][0]["fields"][1]["constraints"] = serde_json::json!([
            {"kind":"regex","pattern":pattern,"match":"required","target":"logical"}
        ]);
        fs::write(path, serde_json::to_vec(&schema).unwrap()).unwrap();
        let output = file.run();
        assert_eq!(output.status.code(), Some(exit), "{}", text(&output.stderr));
        if exit == 1 {
            assert!(!file.root.join("errors.jsonl").exists());
            assert!(!file.root.join("summary.json").exists());
            assert!(!output.stderr.is_empty());
        } else {
            let errors = fs::read(file.root.join("errors.jsonl")).unwrap();
            if exit == 2 {
                let error: serde_json::Value = serde_json::from_slice(&errors).unwrap();
                assert_eq!(error["code"], "E_INVALID_DOMAIN");
                assert_eq!(error["field"]["id"], "F2");
            } else {
                assert!(errors.is_empty());
            }
        }
        file.assert_no_parts();
    }
}

/// Conditional presence is real end-to-end; an undecidable obligation cannot
/// overwrite old reports with an apparently VALID or normative INVALID run.
#[test]
fn conditional_presence_reports_real_violations_and_aborts_undecidable_runs() {
    for (input, exit) in [
        (b"   A  \n".as_slice(), 2),
        (b"001A  \n", 0),
        (b"001   \n", 1),
    ] {
        let file = Fixture::new(input);
        let path = file.root.join("schemas/SYNTHETIC/v1/flow.json");
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        value["required_capabilities"] = serde_json::json!(["local.v1", "expressions.v1"]);
        value["traces"][0]["fields"][0]["presence"] = serde_json::json!({"base":"optional","required_if":[{"eq":{"ref":{"field":"F2"},"value":"A"}}],"forbidden_if":[]});
        value["traces"][0]["fields"][1]["presence"]["base"] = serde_json::json!("optional");
        fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
        if exit == 1 {
            file.old_reports();
        }
        let output = file.run();
        assert_eq!(output.status.code(), Some(exit), "{}", text(&output.stderr));
        if exit == 1 {
            file.assert_old();
        } else if exit == 2 {
            let error: serde_json::Value =
                serde_json::from_slice(&fs::read(file.root.join("errors.jsonl")).unwrap()).unwrap();
            assert_eq!(error["code"], "E_CONDITIONAL_REQUIRED");
            assert_eq!(error["field"]["id"], "F1");
        }
        file.assert_no_parts();
    }
}

#[test]
fn local_rules_reach_real_cli_with_context_and_undecidable_run_abort() {
    for (input, exit) in [
        (b"001   \n".as_slice(), 2),
        (b"001A  \n", 0),
        (b"   A  \n", 1),
    ] {
        let file = Fixture::new(input);
        let path = file.root.join("schemas/SYNTHETIC/v1/flow.json");
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        value["required_capabilities"] = serde_json::json!(["local.v1", "expressions.v1"]);
        for field in value["traces"][0]["fields"].as_array_mut().unwrap() {
            field["presence"]["base"] = serde_json::json!("optional");
        }
        value["traces"][0]["rules"] = serde_json::json!([{"id":"LOCAL-CHECK","when":{"eq":{"ref":{"field":"F1"},"value":"1"}},"assertions":[{"kind":"field_present","field":{"field":"F2"}}],"error_code":"E_CROSS_FIELD","message_template":"Regola {rule_id}: {field_id}, {condition}"}]);
        fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
        if exit == 1 {
            file.old_reports();
        }
        let output = file.run();
        assert_eq!(output.status.code(), Some(exit), "{}", text(&output.stderr));
        if exit == 1 {
            file.assert_old();
        } else if exit == 2 {
            let error: serde_json::Value =
                serde_json::from_slice(&fs::read(file.root.join("errors.jsonl")).unwrap()).unwrap();
            assert_eq!(error["code"], "E_CROSS_FIELD");
            assert_eq!(error["field"]["id"], "F2");
            assert_eq!(error["context"][0]["field_id"], "F1");
        }
        file.assert_no_parts();
    }
}

#[test]
fn derived_rules_reach_cli_and_unknown_keeps_existing_reports() {
    for (input, exit) in [
        (b"001A  \n".as_slice(), 2),
        (b"001B  \n", 0),
        (b"001   \n", 1),
    ] {
        let file = Fixture::new(input);
        let path = file.root.join("schemas/SYNTHETIC/v1/flow.json");
        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        value["required_capabilities"] =
            serde_json::json!(["local.v1", "expressions.v1", "derived.substring.v1"]);
        value["traces"][0]["fields"][1]["presence"]["base"] = serde_json::json!("optional");
        value["traces"][0]["fields"][1]["constraints"] = serde_json::json!([]);
        value["traces"][0]["derived_values"] = serde_json::json!({"FIRST":{"kind":"substring","source_ref":{"field":"F2"},"target":"logical","start":1,"length":1}});
        value["traces"][0]["rules"] = serde_json::json!([{"id":"DERIVED-CHECK","when":{"derived_compare":{"derived_value":"FIRST","operator":"==","value":"A"}},"assertions":[{"kind":"derived_compare","derived_value":"FIRST","operator":"==","value":"B"}],"error_code":"E_CROSS_FIELD","message_template":"Regola {rule_id}: {condition}"}]);
        fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
        if exit == 1 {
            file.old_reports();
        }
        let output = file.run();
        assert_eq!(output.status.code(), Some(exit), "{}", text(&output.stderr));
        if exit == 1 {
            file.assert_old();
        } else if exit == 2 {
            let error: serde_json::Value =
                serde_json::from_slice(&fs::read(file.root.join("errors.jsonl")).unwrap()).unwrap();
            assert_eq!(error["code"], "E_CROSS_FIELD");
            assert!(error["field"].is_null());
            assert_eq!(error["context"].as_array().unwrap().len(), 1);
            assert_eq!(error["context"][0]["field_id"], "F2");
            assert_eq!(error["context"][0]["value"]["display"], "A  ");
            assert_eq!(
                error["message"],
                "Regola DERIVED-CHECK: sottostringa logica di F2 [inizio 1, lunghezza 1] = \"A\". Campi controllati: F2 (Synthetic text code)."
            );
        }
        file.assert_no_parts();
    }
}

/// T-UR-002: a pipe without a writer is refused instead of awaited. Only the
/// harness has a timeout; the process must end by itself.
#[cfg(target_os = "linux")]
#[test]
fn a_named_pipe_input_is_refused_without_waiting_for_a_writer() {
    use std::os::unix::ffi::OsStrExt;
    let file = Fixture::new(b"");
    let input = file.root.join("input data.txt");
    fs::remove_file(&input).unwrap();
    let name = std::ffi::CString::new(input.as_os_str().as_bytes()).unwrap();
    // SAFETY: a valid NUL-terminated path inside this test's own directory.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    file.old_reports();
    let mut child = file
        .command()
        .arg("--output")
        .arg(file.root.join("errors.jsonl"))
        .arg("--summary")
        .arg(file.root.join("summary.json"))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let started = std::time::Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() > std::time::Duration::from_secs(20) {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("validate waited for a pipe writer");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert_eq!(status.code(), Some(1)); // technical, not a normative outcome
    file.assert_old();
}
/// T-UR-001, DEC-12: the operator reads which BOM was found and what to do. The
/// other technical input errors do not receive that advice.
#[test]
fn a_rejected_bom_is_named_with_the_way_to_proceed() {
    for (bom, kind) in [
        (b"\xef\xbb\xbf".as_slice(), "UTF-8"),
        (b"\xff\xfe".as_slice(), "UTF-16LE"),
        (b"\xfe\xff".as_slice(), "UTF-16BE"),
        (b"\xff\xfe\x00\x00".as_slice(), "UTF-32LE"),
        (b"\x00\x00\xfe\xff".as_slice(), "UTF-32BE"),
    ] {
        let file = Fixture::new(&[bom, b"001A  \n"].concat());
        file.old_reports();
        let out = file.run();
        assert_eq!(out.status.code(), Some(1));
        let message = text(&out.stderr);
        assert!(message.contains(&format!("BOM {kind}, ")), "{message}");
        assert!(message.contains("Salvarlo senza BOM"), "{message}");
        file.assert_old();
    }
    let file = Fixture::new(b"001A  \n");
    fs::remove_file(file.root.join("input data.txt")).unwrap();
    let out = file.run();
    assert_eq!(out.status.code(), Some(1));
    assert!(!text(&out.stderr).contains("BOM"));
}
