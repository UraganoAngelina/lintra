//! M-FLUSSI-02: CAD and SIOC driven by the real React app (Analisi, Storico,
//! Risultati), through the bridge of `gui.rs` to `AppState::handle`. The page
//! script is `tests/flussi-gui/probe.ts`: every trace of both flows in
//! LocalOnly, Full of SIOC and CAD with the flow's archive and the automatic
//! commit, a missing trace named before the start (R1.6), and ZZTEST added
//! to and removed from the account's external folder with «Aggiorna elenco».
//!
//! Screenshots are taken through the browser's DevTools protocol when the
//! page asks (`/shot`), into `LINTRA_FLUSSI_GUI_SHOTS`.
//!
//! What is not this app: Chromium instead of WebKitGTK/WebView2, Tauri's own
//! transport, real GTK/Win32 dialogs, and a test build, whose embedded
//! snapshot also holds the development flow SYNTHETIC (the production
//! catalog is proved by `tests/flows_embedded.rs` and the release binary).
//!
//! Ignored by default: `npm run build:flussi-gui`, then
//! `LINTRA_CAD_GUI_BROWSER=<chromium> cargo test … flussi_gui -- --include-ignored`.
use super::flussi::production_state;
use super::gui::{Browser, Exchange, asset, serve};
use super::*;
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    process::Command,
    sync::mpsc,
};

const CAD_TRACES: [&str; 5] = ["A", "B1", "B2", "C", "D"];
const SIOC_TRACES: [&str; 3] = ["1", "2", "3"];

fn fixture(flow: &str, trace: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures")
        .join(flow)
        .join(trace)
        .join("valid.dat")
}

/// What Risultati must show for each LocalOnly run of a valid file (R1.4): one
/// record, no diagnostic, and the checks between records and traces skipped
/// (D-07) for every trace but SIOC 1, the only one without any.
fn expected_results() -> Value {
    let combinations = CAD_TRACES
        .iter()
        .map(|trace| ("CAD", *trace))
        .chain(SIOC_TRACES.iter().map(|trace| ("SIOC", *trace)));
    let mut expected = serde_json::Map::new();
    for (flow, trace) in combinations {
        let version = match flow {
            "CAD" => "2024-06.runtime-candidate.1",
            _ => "2026-04-20.cross-run-monthly.1",
        };
        let (partial, checks) = match (flow, trace) {
            ("SIOC", "1") => ("", "complete nell'ambito richiesto"),
            _ => (", controlli incompleti", "parziali"),
        };
        expected.insert(
            format!("{flow} {trace}"),
            json!({
                "outcome": format!("Nessuna violazione nei controlli eseguiti{partial}"),
                "scope": format!("{flow} · {version} · verifiche {checks}"),
                "records": "1",
                "diagnostics": "0",
            }),
        );
    }
    Value::Object(expected)
}

/// Every native dialog of `probe.ts`, in its order.
fn dialogs(files: &Files) -> Vec<Dialog> {
    let mut script = Vec::new();
    for trace in CAD_TRACES {
        script.push(Dialog::Input(fixture("CAD", trace)));
    }
    for trace in SIOC_TRACES {
        script.push(Dialog::Input(fixture("SIOC", trace)));
    }
    script.push(Dialog::Key(files.key.clone()));
    let inputs = files.dir.path().join("flussi-gui-inputs");
    let write = |name: String, records: &[Vec<u8>]| {
        fs::create_dir_all(&inputs).unwrap();
        let path = inputs.join(name);
        let mut bytes = Vec::new();
        for record in records {
            bytes.extend(record);
            bytes.push(b'\n');
        }
        fs::write(&path, bytes).unwrap();
        Dialog::Input(path)
    };
    // SIOC Full: the empty January (DEC-SIOC-HIST-02-A01).
    for trace in SIOC_TRACES {
        script.push(write(format!("sioc-{trace}.dat"), &[]));
    }
    // CAD Full: the first quarter of ULSS 501.
    let rows = cad83::rows("501", 1);
    for trace in CAD_TRACES {
        script.push(write(format!("cad-{trace}.dat"), &rows[trace]));
    }
    script.push(Dialog::Input(fixture("CAD", "A")));
    let structural =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/structural");
    for name in ["regionale.xlsx", "valid.txt", "invalid.txt"] {
        script.push(Dialog::Input(structural.join(name)));
    }
    script
}

/// One HTTP request on a fresh connection; returns the body, read by its
/// `Content-Length` (the DevTools server keeps the connection open).
fn http_get(port: u16, path: &str) -> Vec<u8> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
    )
    .unwrap();
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0u8];
        stream.read_exact(&mut byte).unwrap();
        head.push(byte[0]);
    }
    let head = String::from_utf8_lossy(&head).to_ascii_lowercase();
    let length: usize = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .expect("Content-Length")
        .trim()
        .parse()
        .unwrap();
    let mut body = vec![0u8; length];
    stream.read_exact(&mut body).unwrap();
    body
}

fn base64(text: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => panic!("base64 byte {c}"),
    };
    let digits: Vec<u8> = text.bytes().filter(|c| *c != b'=').map(value).collect();
    digits
        .chunks(4)
        .flat_map(|chunk| {
            let bits = chunk.iter().fold(0u32, |acc, d| acc << 6 | u32::from(*d))
                << (6 * (4 - chunk.len()));
            let bytes = bits.to_be_bytes();
            bytes[1..chunk.len()].to_vec()
        })
        .collect()
}

/// `Page.captureScreenshot` of the app's page over the DevTools websocket
/// (one masked text frame out, frames in until the answer to id 1).
fn screenshot(debug: u16, app: u16) -> Vec<u8> {
    let pages: Value = serde_json::from_slice(&http_get(debug, "/json/list")).unwrap();
    let url = pages
        .as_array()
        .unwrap()
        .iter()
        .find(|p| {
            p["type"] == "page"
                && p["url"]
                    .as_str()
                    .unwrap_or_default()
                    .starts_with(&format!("http://127.0.0.1:{app}/"))
        })
        .expect("the app's page")["webSocketDebuggerUrl"]
        .as_str()
        .unwrap()
        .to_owned();
    let path = &url[url.find("/devtools").unwrap()..];
    let mut stream = TcpStream::connect(("127.0.0.1", debug)).unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{debug}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
    )
    .unwrap();
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0u8];
        stream.read_exact(&mut byte).unwrap();
        head.push(byte[0]);
    }
    assert!(
        head.starts_with(b"HTTP/1.1 101"),
        "{}",
        String::from_utf8_lossy(&head)
    );
    let command = br#"{"id":1,"method":"Page.captureScreenshot","params":{"format":"png"}}"#;
    let mut frame = vec![0x81, 0x80 | command.len() as u8];
    frame.extend([0, 0, 0, 0]); // mask key zero: the payload goes as it is
    frame.extend(command);
    stream.write_all(&frame).unwrap();
    loop {
        let mut message = Vec::new();
        loop {
            let mut header = [0u8; 2];
            stream.read_exact(&mut header).unwrap();
            let length = match header[1] & 0x7f {
                126 => {
                    let mut l = [0u8; 2];
                    stream.read_exact(&mut l).unwrap();
                    u64::from(u16::from_be_bytes(l))
                }
                127 => {
                    let mut l = [0u8; 8];
                    stream.read_exact(&mut l).unwrap();
                    u64::from_be_bytes(l)
                }
                n => u64::from(n),
            };
            let mut payload = vec![0u8; length as usize];
            stream.read_exact(&mut payload).unwrap();
            message.extend(payload);
            if header[0] & 0x80 != 0 {
                break;
            }
        }
        let answer: Value = serde_json::from_slice(&message).unwrap();
        if answer["id"] == 1 {
            return base64(answer["result"]["data"].as_str().expect("screenshot data"));
        }
    }
}

#[test]
#[ignore = "needs LINTRA_CAD_GUI_BROWSER and `npm run build:flussi-gui`"]
fn flussi_gui_cad_and_sioc_driven_by_the_real_react_app() {
    let browser = std::env::var_os("LINTRA_CAD_GUI_BROWSER")
        .expect("LINTRA_CAD_GUI_BROWSER: a Chromium or Edge executable");
    let dist =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../node_modules/.cache/lintra-flussi-gui");
    assert!(
        dist.join("index.html").is_file(),
        "run `npm run build:flussi-gui` first"
    );
    let shots = std::env::var_os("LINTRA_FLUSSI_GUI_SHOTS").map(PathBuf::from);
    let files = files();
    let operator = Operator::default();
    operator.expect(dialogs(&files));
    let state = production_state(&files, "local");
    let account = files.dir.path().join("local/Lintra");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let debug = {
        let probe = TcpListener::bind("127.0.0.1:0").unwrap();
        probe.local_addr().unwrap().port()
    };
    let (requests, incoming) = mpsc::channel::<Exchange>();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let requests = requests.clone();
            std::thread::spawn(move || serve(stream, requests));
        }
    });
    let profile = files.dir.path().join("flussi-gui-profile");
    let _browser = Browser(
        Command::new(browser)
            .args([
                "--headless",
                "--disable-gpu",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-extensions",
                "--window-size=1440,1100",
            ])
            .arg(format!("--remote-debugging-port={debug}"))
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg(format!("http://127.0.0.1:{port}/"))
            .spawn()
            .expect("browser"),
    );
    let origin = Url::parse("tauri://localhost/").unwrap();
    let scenario =
        serde_json::to_vec(&json!({"key_id": KEY_ID, "cad": CAD_TRACES, "sioc": SIOC_TRACES}))
            .unwrap();
    let private = private(&files);
    let zztest = account.join("schemas/ZZTEST/2024-06.runtime-candidate.1");
    let mut taken = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(900);
    let report = loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let request = incoming
            .recv_timeout(left)
            .expect("the page did not finish in time");
        let (status, kind, body) = match (request.method.as_str(), request.path.as_str()) {
            ("POST", "/ipc") => {
                let reply = state.handle("main", &origin, Some(&request.body), &operator);
                let decoded: Value = serde_json::from_slice(&reply).unwrap();
                assert_eq!(leaked(&decoded, &private), None);
                if decoded["kind"] == "error" {
                    let frame: Value = serde_json::from_slice(&request.body).unwrap();
                    println!("{}: {}", frame["operation"], decoded["error"]["code"]);
                }
                ("200 OK", "application/octet-stream", reply)
            }
            ("GET", "/scenario.json") => ("200 OK", "application/json", scenario.clone()),
            ("POST", "/log") => {
                println!("page: {}", String::from_utf8_lossy(&request.body));
                ("204 No Content", "text/plain", Vec::new())
            }
            ("POST", "/shot") => {
                let name: String = serde_json::from_slice(&request.body).unwrap();
                assert!(
                    name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
                    "{name}"
                );
                let png = screenshot(debug, port);
                assert!(png.starts_with(b"\x89PNG"), "screenshot {name}");
                if let Some(dir) = &shots {
                    fs::create_dir_all(dir).unwrap();
                    fs::write(dir.join(format!("{name}.png")), &png).unwrap();
                }
                taken.push(name);
                ("204 No Content", "text/plain", Vec::new())
            }
            // ZZTEST: CAD copied into the account's external folder (R1.2).
            ("POST", "/zztest/add") => {
                let source = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../../schemas/operational/CAD/2024-06.runtime-candidate.1");
                let mut raw: Value =
                    serde_json::from_slice(&fs::read(source.join("flow.json")).unwrap()).unwrap();
                raw["flow_id"] = json!("ZZTEST");
                fs::create_dir_all(&zztest).unwrap();
                fs::write(zztest.join("flow.json"), serde_json::to_vec(&raw).unwrap()).unwrap();
                fs::create_dir_all(account.join("reference-data/data")).unwrap();
                for dataset in ["icd9-membership.json", "prestations-membership.json"] {
                    fs::copy(
                        source.join("data").join(dataset),
                        account.join("reference-data/data").join(dataset),
                    )
                    .unwrap();
                }
                ("204 No Content", "text/plain", Vec::new())
            }
            ("POST", "/zztest/remove") => {
                fs::remove_dir_all(account.join("schemas/ZZTEST")).unwrap();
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
    assert_eq!(report["ok"], true, "{report:#}");
    assert_eq!(report["shown"], expected_results(), "Risultati (R1.4)");
    assert!(operator.0.borrow().is_empty(), "unanswered native dialogs");
    assert_eq!(
        taken,
        [
            "analisi-flussi",
            "risultati-cad",
            "risultati-sioc",
            "full-sioc",
            "full-cad",
            "zztest",
            "xlsx-preview",
            "xlsx-invalid"
        ]
    );
    // Optional evidence for comparing the actual GUI publication with the
    // CLI in an isolated directory. The only copied file is the synthetic one.
    if let Some(dir) = shots {
        fs::copy(
            account.join("schemas/ESEMPIO/2026-03.struttura.1/flow.json"),
            dir.join("structural-flow.json"),
        )
        .unwrap();
    }
    state.close();
    state.shutdown();
}
