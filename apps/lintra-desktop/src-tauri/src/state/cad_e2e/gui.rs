//! U-CAD-08 (Codex R2-01): the CAD83 T1/T2/T3 scenario driven by the real
//! GUI. A headless Chromium-family browser loads the whole React app
//! (`src/main.tsx`, built by `npm run build:cad-gui`); a script in the page
//! (`tests/cad-gui/probe.ts`) clicks and types in the Storico and Risultati
//! sections, so every request comes from `useHistory` and the other real
//! controllers. The page's Tauri transport is replaced by a local HTTP
//! bridge to `AppState::handle`, the same entry point as the `lintra_ipc`
//! command, with the webview's identity (`main`, `tauri://localhost`).
//! Native dialogs are answered by the scripted operator of `cad_e2e`, in
//! the order the scenario opens them; any other dialog fails the test.
//!
//! What is not this app: the WebView (Chromium or Edge instead of WebKitGTK
//! or WebView2), Tauri's own transport, and real GTK/Win32 dialogs.
//!
//! Ignored by default, it needs a browser and the bundle:
//! `npm run build:cad-gui`, then
//! `LINTRA_CAD_GUI_BROWSER=<chromium|msedge> cargo test … cad_gui -- --include-ignored`.
//! `LINTRA_CAD_GUI_TRACE=1` prints every reply, for diagnosis.
use super::*;
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::{Child, Command},
    sync::mpsc,
};

/// The submissions of the scenario, in the order the page sends them, and
/// the report path of the ones it approves.
struct Submission {
    name: &'static str,
    rows: BTreeMap<String, Vec<Vec<u8>>>,
    report: Option<&'static str>,
}

fn submissions() -> Vec<Submission> {
    let submission = |name, rows, report| Submission { name, rows, report };
    vec![
        submission("501-T1", cad83::rows("501", 1), Some("501-T1.jsonl")),
        submission("502-reeval", reevaluation_only("502", 1, "01032026"), None),
        submission(
            "502-reeval-attested",
            reevaluation_only("502", 1, "01032026"),
            None,
        ),
        submission("502-T1", cad83::rows("502", 1), Some("502-T1.jsonl")),
        submission("501-T2", empty(), Some("501-T2.jsonl")),
        submission(
            "501-T3-reeval",
            reevaluation_only("501", 3, "01092026"),
            None,
        ),
        submission(
            "501-T3-reeval-attested",
            reevaluation_only("501", 3, "01092026"),
            None,
        ),
        submission("501-T3-abandoned", cad83::rows("501", 3), None),
        // After the restart.
        submission("501-T3", cad83::rows("501", 3), Some("501-T3.jsonl")),
        submission("501-T1-replay", cad83::rows("501", 1), None),
    ]
}

/// Every native dialog of the scenario, in order. Mirrors `probe.ts`.
fn dialogs(files: &Files, out: &Path, document: &Path) -> Vec<Dialog> {
    let inputs = files.dir.path().join("gui-inputs");
    let mut script = vec![
        Dialog::Key(files.key.clone()),
        Dialog::Archive(files.archive.clone()),
    ];
    for (index, submission) in submissions().into_iter().enumerate() {
        if index == 8 {
            // Restart: a wrong key is refused by the archive, then the right one.
            let wrong = files.key_file("gui-wrong", b"PUBLIC-SYNTHETIC-WRONG-KEY-00002");
            script.extend([
                Dialog::Key(wrong),
                Dialog::Archive(files.archive.clone()),
                Dialog::Key(files.key.clone()),
                Dialog::Archive(files.archive.clone()),
            ]);
        }
        let folder = inputs.join(submission.name);
        fs::create_dir_all(&folder).unwrap();
        for (trace, records) in &submission.rows {
            let path = folder.join(format!("{trace}.dat"));
            let mut bytes = Vec::new();
            for record in records {
                bytes.extend(record);
                bytes.push(b'\n');
            }
            fs::write(&path, bytes).unwrap();
            script.push(Dialog::Input(path));
        }
        if let Some(report) = submission.report {
            script.extend([
                Dialog::Confirm("Approvare il candidato?", true),
                Dialog::Save(out.join(report)),
            ]);
        }
        // The two unknown runs are followed by the attestation of the origin.
        if matches!(submission.name, "502-reeval" | "501-T3-reeval") {
            script.extend([Dialog::Evidence(document.to_owned()), Dialog::Origin(true)]);
        }
    }
    script.push(Dialog::Save(out.join("501-revision-2.jsonl")));
    for unit in ["501", "502"] {
        script.push(Dialog::Record(vec![("1.1", unit), ("1.23", cad83::EVENT)]));
    }
    script
}

/// One HTTP request of the page, answered by the test thread, which owns
/// the app state and the operator.
pub(super) struct Exchange {
    pub(super) method: String,
    pub(super) path: String,
    pub(super) body: Vec<u8>,
    pub(super) reply: mpsc::Sender<(&'static str, &'static str, Vec<u8>)>,
}

/// Reads one request (headers and a `Content-Length` body) and passes it to
/// the test thread; a connection the browser opens and never uses times out.
pub(super) fn serve(
    mut stream: TcpStream,
    requests: mpsc::Sender<Exchange>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 16 * 1024];
    let head = loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            return Ok(());
        }
        buffer.extend_from_slice(&chunk[..read]);
        if let Some(end) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            break end + 4;
        }
        assert!(buffer.len() < 64 * 1024, "request head too large");
    };
    let text = String::from_utf8_lossy(&buffer[..head]).into_owned();
    let mut words = text.split_whitespace();
    let (method, path) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    );
    let length = text
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .map_or(0, |(_, value)| value.trim().parse::<usize>().unwrap());
    // The IPC limit is 1 MiB; a little more lets the backend refuse it.
    assert!(length <= 2 * 1024 * 1024, "request body too large");
    while buffer.len() < head + length {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            return Ok(());
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
    let (reply, answer) = mpsc::channel();
    let exchange = Exchange {
        method: method.to_owned(),
        path: path.to_owned(),
        body: buffer[head..head + length].to_vec(),
        reply,
    };
    if requests.send(exchange).is_err() {
        return Ok(());
    }
    let Ok((status, kind, body)) = answer.recv() else {
        return Ok(());
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)
}

/// A file of the built page; nothing outside `dist` is served.
pub(super) fn asset(dist: &Path, path: &str) -> Option<(&'static str, Vec<u8>)> {
    let path = path.split('?').next().unwrap_or_default();
    let relative = if path == "/" {
        "index.html"
    } else {
        path.trim_start_matches('/')
    };
    if relative
        .split('/')
        .any(|part| part.is_empty() || part == "..")
    {
        return None;
    }
    let kind = match Path::new(relative).extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("woff2") => "font/woff2",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    };
    fs::read(dist.join(relative)).ok().map(|body| (kind, body))
}

/// The browser process, killed when the test ends, passed or not.
pub(super) struct Browser(pub(super) Child);
impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "needs LINTRA_CAD_GUI_BROWSER and `npm run build:cad-gui`"]
fn cad_gui_t1_t2_t3_driven_by_the_real_react_app() {
    let browser = std::env::var_os("LINTRA_CAD_GUI_BROWSER")
        .expect("LINTRA_CAD_GUI_BROWSER: a Chromium or Edge executable");
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("../node_modules/.cache/lintra-cad-gui");
    assert!(
        dist.join("index.html").is_file(),
        "run `npm run build:cad-gui` first"
    );

    let files = files();
    let out = files.dir.path().join("gui-out");
    fs::create_dir(&out).unwrap();
    let document = files.dir.path().join("gui-origin-evidence.txt");
    fs::write(&document, EVIDENCE).unwrap();
    let operator = Operator::default();
    operator.expect(dialogs(&files, &out, &document));
    let mut state = app_state(&files);

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (requests, incoming) = mpsc::channel::<Exchange>();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let requests = requests.clone();
            std::thread::spawn(move || serve(stream, requests));
        }
    });
    let profile = files.dir.path().join("gui-browser-profile");
    let _browser = Browser(
        Command::new(browser)
            .args([
                "--headless",
                "--disable-gpu",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-extensions",
                "--window-size=1440,1000",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg(format!("http://127.0.0.1:{port}/"))
            .spawn()
            .expect("browser"),
    );

    let origin = Url::parse("tauri://localhost/").unwrap();
    let scenario = serde_json::to_vec(
        &json!({"key_id": KEY_ID, "evidence_sha256": EVIDENCE_SHA256,
        "initial_required": INITIAL_REQUIRED}),
    )
    .unwrap();
    let private = private(&files);
    let mut operations = BTreeMap::<String, u32>::new();
    let deadline = Instant::now() + Duration::from_secs(900);
    let report = loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let request = incoming
            .recv_timeout(left)
            .expect("the page did not finish in time");
        let (status, kind, body) = match (request.method.as_str(), request.path.as_str()) {
            ("POST", "/ipc") => {
                let frame: Value = serde_json::from_slice(&request.body).unwrap();
                let operation = frame["operation"].as_str().unwrap().to_owned();
                *operations.entry(operation.clone()).or_default() += 1;
                let reply = state.handle("main", &origin, Some(&request.body), &operator);
                let decoded: Value = serde_json::from_slice(&reply).unwrap();
                assert_eq!(leaked(&decoded, &private), None, "{operation}");
                if std::env::var_os("LINTRA_CAD_GUI_TRACE").is_some() {
                    println!("TRACE {operation} {decoded}");
                }
                if decoded["kind"] == "error" {
                    println!("{operation}: {}", decoded["error"]["code"]);
                }
                ("200 OK", "application/octet-stream", reply)
            }
            ("GET", "/scenario.json") => ("200 OK", "application/json", scenario.clone()),
            ("POST", "/log") => {
                println!("page: {}", String::from_utf8_lossy(&request.body));
                ("204 No Content", "text/plain", Vec::new())
            }
            // The app is closed and started again on the same archive; the
            // page then reloads, as a new launch of the program would.
            ("POST", "/restart") => {
                state.close();
                state.shutdown();
                state = app_state(&files);
                ("204 No Content", "text/plain", Vec::new())
            }
            ("POST", "/done") => break serde_json::from_slice::<Value>(&request.body).unwrap(),
            ("GET", path) => match asset(&dist, path) {
                Some((kind, body)) => ("200 OK", kind, body),
                None => ("404 Not Found", "text/plain", Vec::new()),
            },
            _ => ("405 Method Not Allowed", "text/plain", Vec::new()),
        };
        let _ = request.reply.send((status, kind, body));
    };
    println!("page report: {report:#}");
    println!("operations: {operations:?}");
    assert_eq!(report["ok"], true, "{report:#}");
    assert!(operator.0.borrow().is_empty(), "unanswered native dialogs");
    state.close();
    state.shutdown();

    // The requests that move the scenario on came from the GUI's controllers.
    for (operation, count) in [
        ("history_key_choose", 3),
        ("history_archive_choose", 3),
        ("history_input_choose", 50),
        ("history_run_start", 10),
        ("history_candidate_approve", 4),
        ("history_candidate_decide", 1),
        ("history_origin_attest", 2),
        ("history_read_diff_export", 1),
        ("history_read_record", 2),
    ] {
        assert_eq!(operations.get(operation), Some(&count), "{operation}");
    }
    // Each approval published its four files; the exported diff of revision
    // 2 is the audit its approval published.
    for report in [
        "501-T1.jsonl",
        "502-T1.jsonl",
        "501-T2.jsonl",
        "501-T3.jsonl",
    ] {
        let summary: Value =
            serde_json::from_slice(&fs::read(out.join(format!("{report}.summary.json"))).unwrap())
                .unwrap();
        assert_eq!(summary["result"], "VALID", "{report}");
        assert!(
            out.join(format!("{report}.audit.jsonl")).is_file(),
            "{report}"
        );
    }
    assert_eq!(
        fs::read(out.join("501-revision-2.jsonl")).unwrap(),
        fs::read(out.join("501-T2.jsonl.audit.jsonl")).unwrap()
    );
}
