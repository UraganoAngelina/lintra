//! M-FLUSSI-02: CAD and SIOC driven by the real React app (Analisi, Storico,
//! Risultati), through the bridge of `gui.rs` to `AppState::handle`. The page
//! script is `tests/flussi-gui/probe.ts`: every trace of both flows in
//! LocalOnly, Full of SIOC and CAD with the flow's archive and the automatic
//! commit, a missing trace named before the start (R1.6), Full of HOSPICE and COT
//! with their company and quarter, and ZZTEST added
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
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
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
/// (D-07). Each trace has some: in SIOC 1 the related stay (SIOC-1-EPISODE).
fn expected_results() -> Value {
    let combinations = CAD_TRACES
        .iter()
        .map(|trace| ("CAD", *trace))
        .chain(SIOC_TRACES.iter().map(|trace| ("SIOC", *trace)));
    let mut expected = serde_json::Map::new();
    for (flow, trace) in combinations {
        let version = "2026-11.runtime-candidate.1";
        expected.insert(
            format!("{flow} {trace}"),
            json!({
                "outcome": "Nessuna violazione nei controlli eseguiti, controlli incompleti",
                "scope": format!("{flow} · {version} · verifiche parziali"),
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
    // The first quarter of ULSS 501, in the layout of the default version.
    let rows = cad83::adi_rows(&cad83::rows("501", 1));
    for trace in CAD_TRACES {
        // The CAD fixtures have the 2024-06 layout, where only B1 differs.
        script.push(match trace {
            "B1" => write("cad-local-B1.dat".into(), &rows[trace]),
            _ => Dialog::Input(fixture("CAD", trace)),
        });
    }
    for trace in SIOC_TRACES {
        script.push(Dialog::Input(fixture("SIOC/2026-11", trace)));
    }
    script.push(Dialog::Key(files.key.clone()));
    // SIOC Full: the empty January (DEC-SIOC-HIST-02-A01).
    for trace in SIOC_TRACES {
        script.push(write(format!("sioc-{trace}.dat"), &[]));
    }
    for trace in ["1", "2"] {
        script.push(Dialog::Input(fixture("HOSPICE", trace)));
    }
    for trace in ["A", "B", "C"] {
        script.push(Dialog::Input(fixture("COT", trace)));
    }
    // CAD Full.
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

/// How long one capture may take; the whole probe keeps its own limit.
const SHOT_LIMIT: Duration = Duration::from_secs(30);

/// A connection to the browser whose reads and writes all end by `deadline`,
/// also when the browser answers one byte at a time (T-UR-170).
struct Timed {
    stream: TcpStream,
    deadline: Instant,
}
fn left(deadline: Instant) -> io::Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|left| !left.is_zero())
        .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "deadline reached"))
}
impl Timed {
    fn connect(port: u16, deadline: Instant) -> io::Result<Self> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let stream = TcpStream::connect_timeout(&address, left(deadline)?)?;
        Ok(Self { stream, deadline })
    }
    /// The head of an HTTP answer, blank line included.
    fn head(&mut self) -> io::Result<Vec<u8>> {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            let mut byte = [0u8];
            self.read_exact(&mut byte)?;
            head.push(byte[0]);
        }
        Ok(head)
    }
}
impl Read for Timed {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.stream.set_read_timeout(Some(left(self.deadline)?))?;
        self.stream.read(buffer)
    }
}
impl Write for Timed {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.stream.set_write_timeout(Some(left(self.deadline)?))?;
        self.stream.write(buffer)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// One HTTP request on a fresh connection; returns the body, read by its
/// `Content-Length` (the DevTools server keeps the connection open).
fn http_get(port: u16, path: &str, deadline: Instant) -> io::Result<Vec<u8>> {
    let mut stream = Timed::connect(port, deadline)?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
    )?;
    let head = stream.head()?;
    let head = String::from_utf8_lossy(&head).to_ascii_lowercase();
    let length: usize = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .expect("Content-Length")
        .trim()
        .parse()
        .unwrap();
    let mut body = vec![0u8; length];
    stream.read_exact(&mut body)?;
    Ok(body)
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
/// (one masked text frame out, frames in until the answer to id 1). The error
/// names the phase in which the browser did not answer by `deadline`.
fn screenshot(debug: u16, app: u16, deadline: Instant) -> Result<Vec<u8>, String> {
    let list = http_get(debug, "/json/list", deadline).map_err(|e| format!("page list: {e}"))?;
    let pages: Value = serde_json::from_slice(&list).unwrap();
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
    let open = || {
        let mut stream = Timed::connect(debug, deadline)?;
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{debug}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )?;
        let head = stream.head()?;
        Ok((stream, head))
    };
    let (mut stream, head) = open().map_err(|e: io::Error| format!("websocket: {e}"))?;
    assert!(
        head.starts_with(b"HTTP/1.1 101"),
        "{}",
        String::from_utf8_lossy(&head)
    );
    capture(&mut stream).map_err(|e| format!("capture: {e}"))
}

fn capture(stream: &mut Timed) -> io::Result<Vec<u8>> {
    let command = br#"{"id":1,"method":"Page.captureScreenshot","params":{"format":"png"}}"#;
    let mut frame = vec![0x81, 0x80 | command.len() as u8];
    frame.extend([0, 0, 0, 0]); // mask key zero: the payload goes as it is
    frame.extend(command);
    stream.write_all(&frame)?;
    loop {
        let mut message = Vec::new();
        loop {
            let mut header = [0u8; 2];
            stream.read_exact(&mut header)?;
            let length = match header[1] & 0x7f {
                126 => {
                    let mut l = [0u8; 2];
                    stream.read_exact(&mut l)?;
                    u64::from(u16::from_be_bytes(l))
                }
                127 => {
                    let mut l = [0u8; 8];
                    stream.read_exact(&mut l)?;
                    u64::from_be_bytes(l)
                }
                n => u64::from(n),
            };
            let mut payload = vec![0u8; length as usize];
            stream.read_exact(&mut payload)?;
            message.extend(payload);
            if header[0] & 0x80 != 0 {
                break;
            }
        }
        let answer: Value = serde_json::from_slice(&message).unwrap();
        if answer["id"] == 1 {
            let data = answer["result"]["data"].as_str().expect("screenshot data");
            return Ok(base64(data));
        }
    }
}

/// A DevTools server that answers `answered` requests and then keeps the
/// connection open: silent, or one zero byte every 20 ms when `drip`. The
/// third answer is the capture's.
fn devtools(answered: usize, drip: bool) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let list = format!(
            r#"[{{"type":"page","url":"http://127.0.0.1:1/","webSocketDebuggerUrl":"ws://127.0.0.1:{port}/devtools/page/1"}}]"#
        );
        let image = br#"{"id":1,"result":{"data":"iVBORw=="}}"#;
        let answers = [
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{list}",
                list.len()
            )
            .into_bytes(),
            b"HTTP/1.1 101 Switching Protocols\r\n\r\n".to_vec(),
            [&[0x81, image.len() as u8][..], image].concat(),
        ];
        // The first connection asks the list, the second is the websocket.
        let mut streams = Vec::new();
        for (index, answer) in answers.iter().enumerate() {
            if index < 2 {
                streams.push(listener.accept().unwrap().0);
            }
            let stream = streams.last_mut().unwrap();
            let _ = stream.read(&mut [0u8; 1024]);
            if index < answered {
                stream.write_all(answer).unwrap();
                continue;
            }
            while !drip || stream.write_all(&[0]).is_ok() {
                std::thread::sleep(Duration::from_millis(20));
            }
            return;
        }
        // Closing with a request still unread would reset the connection, and
        // Windows then drops the answer too: wait for the client to leave.
        let _ = io::copy(streams.last_mut().unwrap(), &mut io::sink());
    });
    port
}

/// T-UR-170: a browser that stays alive without answering ends the capture by
/// its limit, in the phase it stopped at, and is collected; one that answers
/// gives the image.
#[test]
fn a_capture_the_browser_never_answers_ends_by_its_limit_and_names_the_phase() {
    let limit = Duration::from_millis(400);
    for (answered, phase) in [(0, "page list: "), (1, "websocket: "), (2, "capture: ")] {
        for drip in [false, true] {
            let port = devtools(answered, drip);
            let started = Instant::now();
            let error = screenshot(port, 1, started + limit).unwrap_err();
            let elapsed = started.elapsed();
            assert!(error.starts_with(phase), "{phase}{drip}: {error}");
            assert!(
                elapsed >= limit && elapsed < limit * 10,
                "{error}: {elapsed:?}"
            );
        }
    }
    let png = screenshot(devtools(3, false), 1, Instant::now() + SHOT_LIMIT).unwrap();
    assert_eq!(png, b"\x89PNG");
    #[cfg(target_os = "linux")]
    {
        let child = Command::new("sleep").arg("600").spawn().unwrap();
        let process = PathBuf::from(format!("/proc/{}", child.id()));
        let port = devtools(0, false);
        let failed = std::panic::catch_unwind(move || {
            let _browser = Browser(child);
            screenshot(port, 1, Instant::now() + limit).unwrap()
        });
        assert!(failed.is_err());
        assert!(!process.exists(), "the browser is collected");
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
                // Within the limit of the whole probe.
                let png = screenshot(debug, port, deadline.min(Instant::now() + SHOT_LIMIT))
                    .unwrap_or_else(|error| panic!("screenshot {name}: {error}"));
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
            "hospice-trimestre",
            "full-hospice",
            "full-cot",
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
