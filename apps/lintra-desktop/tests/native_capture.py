"""Native shell captures and keyboard interaction on Hyprland (T-MIG-P5-01).

Personal CachyOS evidence, not a CI or release gate. Every scenario starts its
own process with isolated XDG directories, acts only on the window owned by
that PID (Hyprland dispatchers always receive ``window=address:...``; keys go
through ``send_shortcut`` to that window, no global input device), captures
that window's area with grim, then terminates and joins the process.

Usage: python3 tests/native_capture.py <binary> <output-dir> [<monitor>]
Writes <scenario>.png and receipt.json with binary/image SHA-256.
With <monitor> (e.g. a headless output created at scale 2 for the 200% check)
the scaled scenarios run on that monitor's active workspace instead.
"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

# Synthetic inputs for the native file dialog (only [a-z0-9/.] so they can be
# typed key by key); created before the scenarios and removed afterwards.
SAMPLE_DIR = str(Path.home() / "lintrap503")
# T-MIG-P5-09: the "Tipo di analisi" radio group (one Tab stop, LocalOnly
# checked) sits between the version and the trace.
# Tab stops from the start of the page, and shift-Tab stops back from «Avvia
# analisi» in LocalOnly (T-UR-134). tests/native-probes.test.mjs checks both
# tables, and those of windows_capture.ps1, against the real components.
STOPS = {"collegamento": 1, "risultati": 3, "storico": 4, "informazioni": 5, "tema": 6, "flusso": 9}
BACK = {"risultati": 14, "informazioni": 12}
FULL_EXTRA = 2  # two file buttons and two parameters instead of trace and file
# Down from «Scegli» to SYNTHETIC, the flow of every sample here: a release
# embeds CAD and SIOC and lists them before it (T-UR-163, checked too).
FLOW_STEPS = 3
SELECT = ["Tab"] * STOPS["flusso"] + ["Down"] * FLOW_STEPS + ["wait", "Tab", "Down", "wait", "Tab", "Tab", "Down", "wait"]
# P5-05: the 140000-byte file assigned, then four Tab (XLSX, JSONL, CSV,
# Avvia analisi) and Return. A configured input threshold of 64 KiB is
# crossed by that file; the invalid file has an empty measurement source.
FILE = SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/partial.txt", "wait"]
START = ["Tab"] * 4 + ["Return", "wait", "wait"]
BUDGET = b'{"version":1,"measurement_source":"misura sintetica","input_bytes":65536,"reference_bytes":null}'
# P5-06: a 245 MB input (about 10 s of validation) leaves time to cancel.
FILE_BIG = SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/big.txt", "wait"]
START_NOWAIT = ["Tab"] * 4 + ["Return", "wait"]
INVALID_BUDGET = b'{"version":1,"measurement_source":"","input_bytes":65536,"reference_bytes":null}'
# T-MIG-P5-09: Full on an external synthetic bundle with traces S and T and
# two parameters (FULL_SCHEMA below). Down on the radio group selects Full;
# Tab then reaches the file button of S, then the one of T, then the
# parameters unit and year. "type:<text>" types into the focused field.
FULL = ["Tab"] * STOPS["flusso"] + ["Down"] * FLOW_STEPS + ["wait", "Tab", "Down", "wait", "Tab", "Down", "wait"]
FULL_S = FULL + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/fulls.txt", "wait"]
FULL_ST = FULL_S + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/fullt.txt", "wait"]
# T-MIG-P5-10: parameters applied, then the four Tab to «Avvia analisi».
FULL_PARAMS_START = ["Tab", "type:a", "Tab", "wait", "type:2026", "Tab", "wait"] + ["Tab"] * 3 + ["Return"]
# S is big.txt (245 MB, records 001A: PK 00, KEY 1A; no second large file),
# T the one record every S row joins.
FULL_BIG = FULL + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/big.txt", "wait",
                   "Tab", "Return", f"dialog:{SAMPLE_DIR}/onet.txt", "wait"]
# T-MIG-P6-01: invalid.txt has 100 000 records of 4 bytes instead of 6, one
# length diagnostic each (782 pages of 128). After the run, shift-Tab (BACK)
# from «Avvia analisi» reaches Risultati; the section
# title then has the focus: Tab reaches «Nuova analisi», the five filters
# (T-MIG-P6-02: Codice, ID campo, ID record, Codice fiscale, Riga), «Azzera»,
# «Applica filtri», the grid viewport, «Pagina precedente», «Pagina 1», «Pagina 2».
FILE_INVALID = SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/invalid.txt", "wait"]
TO_RESULTS = ["wait", "wait"] + ["shift-Tab"] * BACK["risultati"] + ["Return", "wait", "wait", "wait"]
GRID = FILE_INVALID + START + TO_RESULTS
# T-MIG-P6-02: Tab x2 from the title reaches «Codice», x6 «Riga». Enter in a
# field applies the filters; a filtered query is built by the Rust worker.
TO_CODE = ["Tab"] * 2
# T-MIG-P6-04: fields.txt has field diagnostics (F1 "002" not allowed, F2 "B"
# not allowed, F1 "00X" not numeric): their detail carries the byte position
# and the field guide Rust writes from the captured schema.
FIELDS = SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/fields.txt", "wait"] + START + TO_RESULTS
REFERENCE = (FIELDS + ["Tab"] * 9 + ["Down", "Down", "wait", "wait"] + ["Tab"] * 3
             + ["Return", "wait", "wait", "Tab", "Tab", "Return", "wait", "wait", "wait"])
TO_LINE = ["Tab"] * 6
INJECTION = SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/hostile.txt", "wait"] + START + TO_RESULTS
# T-MIG-P6-08: «Salva il report», last in Risultati. With the fields.txt
# report, Tab x10 from the heading (Nuova analisi, 5 filters, Azzera, Applica,
# grid) reaches the format group (XLSX, the proposed format).
EXPORT = FIELDS + ["Tab"] * 10
# T-MIG-P6-10: Full results. fullsr.txt (S) against badt.txt (T): DATA of AA
# differs (E_CROSS_FIELD, context with T's value), CC has no record in T
# (E_RELATED_RECORD_MISSING), "bad" is short (E_RECORD_LENGTH). From «Avvia
# analisi» shift-Tab reaches Risultati, FULL_EXTRA stops further than in
# LocalOnly.
# In the detail of the cross-trace row, Tab x3 («Leggi il testo completo» of
# the guide, «Dominio ammesso») reaches «Mostra il contesto».
FULL_CONTEXT = ["Tab"] * 3 + ["Return", "wait", "wait"]
FULL_RESULTS = (FULL + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/fullsr.txt", "wait",
                        "Tab", "Return", f"dialog:{SAMPLE_DIR}/badt.txt", "wait"]
                + FULL_PARAMS_START + ["wait", "wait", "wait"] + ["shift-Tab"] * (BACK["risultati"] + FULL_EXTRA) + ["Return", "wait", "wait", "wait"])

# The schema of the plain scenarios. No release embeds it (M-FLUSSI-02, D-03):
# the probes give it to the app as an external bundle and verify in the report
# that it is the one the run used.
SYNTHETIC = Path(__file__).resolve().parents[3] / "bundles/synthetic"


def synthetic_bundle(env):
    """`env` with the repository's SYNTHETIC bundle as the external one,
    whatever the calling shell exports."""
    env["LINTRA_SCHEMA_DIR"], env["LINTRA_REFERENCE_DATA_DIR"] = str(SYNTHETIC / "schemas"), str(SYNTHETIC / "reference-data")
    return env


def require_synthetic(spool):
    """The published report must name SYNTHETIC/v1 as the schema of the run:
    a measure of another flow is not a measure of this workload (T-UR-163).
    Returns the identity for the receipt."""
    reports = sorted(Path(spool).glob("lintra-desktop-run-*/errors.jsonl"))
    if len(reports) != 1:
        raise RuntimeError(f"expected one published report, found {len(reports)}")
    with reports[0].open(encoding="utf-8") as lines:
        first = lines.readline()
    row = json.loads(first) if first else {}
    if (row.get("flow"), row.get("schema_version")) != ("SYNTHETIC", "v1"):
        raise RuntimeError(f"the run used {row.get('flow')}/{row.get('schema_version')}, not SYNTHETIC/v1")
    schema = SYNTHETIC / "schemas/SYNTHETIC/v1/flow.json"
    return {"flow": "SYNTHETIC", "version": "v1", "bundle": "external",
            "sha256": hashlib.sha256(schema.read_bytes()).hexdigest()}


def reference_bundle(root, verified):
    """T-MIG-P6-06: LocalOnly bundle with the synthetic schema and F2
    bound to a reference dataset (keys "AA", "ZZ"), as the Rust detail tests.
    `verified` declares the dataset's real SHA-256; otherwise a wrong one, so
    the run's evidence is degraded and no domain may be listed."""
    raw = json.loads((Path(__file__).resolve().parents[3] / "bundles/synthetic/schemas/SYNTHETIC/v1/flow.json").read_text())
    dataset = json.dumps({"dataset_format_version": 1, "dataset_id": "union-A", "version": "1",
                          "keys_hex": ["4141", "5a5a"]}).encode()
    digest = hashlib.sha256(dataset).hexdigest() if verified else "0" * 64
    raw["reference_data"] = [{"id": "A", "dataset_id": "union-A", "version": "1", "path": "A.json",
                              "sha256": digest, "metadata_attributes": []}]
    # The reference first, then F2's own allowed values ("A", "É"): with degraded
    # evidence the reference yields no violation, but "B" still has an F2
    # diagnostic whose sources include the reference.
    f2 = raw["traces"][0]["fields"][1]
    f2["constraints"] = [{"kind": "reference_data", "datasets": ["A"], "fallback_values": [],
                          "metadata_bindings": []}] + f2["constraints"]
    folder = root / "schemas" / raw["flow_id"] / raw["schema_version"]
    folder.mkdir(parents=True)
    (folder / "flow.json").write_text(json.dumps(raw))
    (root / "reference-data").mkdir()
    (root / "reference-data" / "A.json").write_bytes(dataset)
    return root / "schemas", root / "reference-data"


def verified_reference(root):
    return reference_bundle(root, True)


def degraded_reference(root):
    return reference_bundle(root, False)


# T-MIG-P7-02: content injection. A loopback collector that must stay
# untouched; every hostile string points at it, so a markup injection, a
# CSP bypass or a remote load would show up as a connection.
COLLECTOR_PORT = 49183
HOSTILE = (f'<img src="http://127.0.0.1:{COLLECTOR_PORT}/i" onerror="location=\'http://127.0.0.1:{COLLECTOR_PORT}/x\'">'
           f'<script src="http://127.0.0.1:{COLLECTOR_PORT}/s"></script>')


def hostile_bundle(root):
    """The SYNTHETIC schema with hostile trace and field names (they
    reach grid, detail, guide and messages) and a hostile allowed value of F2
    ("<a>", three bytes) listed in the domain."""
    raw = json.loads((Path(__file__).resolve().parents[3] / "bundles/synthetic/schemas/SYNTHETIC/v1/flow.json").read_text())
    trace = raw["traces"][0]
    trace["name"] = HOSTILE
    for field in trace["fields"]:
        field["name"] = f'{field["id"]} {HOSTILE}'
    trace["fields"][1]["constraints"][0]["values"] = ["A", "É", "<a>"]
    folder = root / "schemas" / raw["flow_id"] / raw["schema_version"]
    folder.mkdir(parents=True)
    (folder / "flow.json").write_text(json.dumps(raw))
    (root / "reference-data").mkdir()
    return root / "schemas", root / "reference-data"


def collector():
    """Loopback TCP listener counting every connection (HTTP or not)."""
    import socket
    import threading
    server = socket.socket()
    server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    server.bind(("127.0.0.1", COLLECTOR_PORT))
    server.listen()
    server.settimeout(0.2)
    state = {"connections": 0, "stop": False}

    def accept():
        while not state["stop"]:
            try:
                connection, _ = server.accept()
            except OSError:
                continue
            state["connections"] += 1
            connection.close()
    thread = threading.Thread(target=accept, daemon=True)
    thread.start()

    def stop():
        state["stop"] = True
        thread.join()
        server.close()
        return state["connections"]
    return stop


# name, logical window size, keys sent to the owned window.
# Tab order: skip link, Analisi, Risultati, Storico, Informazioni, theme radio
# group, «Importa schema», «Aggiorna elenco», flow (STOPS above).
# The session theme of this PC is dark; light is exercised by the explicit
# "Chiaro" choice. 1920x1080 cannot fit the work area beside the panel, so
# the largest scenario uses the whole work area instead.
SCENARIOS = [
    ("analisi-640x480", (640, 480), []),
    ("analisi-1024x768", (1024, 768), []),
    ("analisi-1366x768", (1366, 768), []),
    ("analisi-workarea", None, []),
    ("keyboard-skip-link-1024x768", (1024, 768), ["Tab"]),
    ("keyboard-risultati-1366x768", (1366, 768), ["Tab"] * STOPS["risultati"] + ["Return"]),
    ("keyboard-informazioni-640x480", (640, 480), ["Tab"] * STOPS["informazioni"] + ["Return"]),
    ("keyboard-theme-light-1366x768", (1366, 768), ["Tab"] * STOPS["tema"] + ["Down"]),
    ("keyboard-theme-light-640x480", (640, 480), ["Tab"] * STOPS["tema"] + ["Down"]),
    ("keyboard-theme-dark-1366x768", (1366, 768), ["Tab"] * STOPS["tema"] + ["Down", "Down"]),
    # T-MIG-P5-02: flow, explicit version and trace from the real Rust catalog.
    # "wait" lets Rust capture the schema before the trace field is enabled.
    ("keyboard-selection-1366x768", (1366, 768), SELECT),
    ("keyboard-selection-640x480", (640, 480), SELECT),
    # T-MIG-P5-03: the real native dialog opened by Rust. "dialog:<path>" types
    # the path in the GTK chooser of the owned process; synthetic files only.
    ("keyboard-input-partial-1366x768", (1366, 768), SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/partial.txt", "wait"]),
    ("keyboard-input-whole-640x480", (640, 480), SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/whole.txt", "wait"]),
    ("keyboard-input-cancel-1366x768", (1366, 768), SELECT + ["Tab", "Return", "dialog-cancel", "wait"]),
    # P503-02: after Esc the button keeps focus, so Space alone reopens the
    # dialog (drive_dialog fails if it does not appear) without new Tab.
    ("keyboard-input-cancel-reopen-1366x768", (1366, 768), SELECT + ["Tab", "Return", "dialog-cancel", "wait", "space", "dialog-cancel", "wait"]),
    # T-MIG-P5-04: report formats after the file button; Space unchecks XLSX
    # (default on) and checks CSV (default off), focus left on CSV.
    ("keyboard-reports-1366x768", (1366, 768), SELECT + ["Tab", "Tab", "space", "Tab", "Tab", "space"]),
    ("keyboard-reports-640x480", (640, 480), SELECT + ["Tab", "Tab", "space", "Tab", "Tab", "space"]),
    # T-MIG-P5-05: run screen and the D09 soft budget. The optional fourth
    # item is resource-budget.json, written in the scenario's private
    # XDG_CONFIG_HOME/it.lintra.desktop before launch (absent: unconfigured).
    ("keyboard-run-unconfigured-1366x768", (1366, 768), FILE + START + ["wait", "wait"]),
    ("keyboard-run-unconfigured-640x480", (640, 480), FILE + START + ["wait", "wait"]),
    ("keyboard-budget-invalid-1366x768", (1366, 768), FILE, INVALID_BUDGET),
    ("keyboard-budget-warning-1366x768", (1366, 768), FILE + START, BUDGET),
    ("keyboard-budget-warning-640x480", (640, 480), FILE + START, BUDGET),
    ("keyboard-budget-proceed-1366x768", (1366, 768), FILE + START + ["Tab", "Return", "wait", "wait", "wait"], BUDGET),
    ("keyboard-budget-annulla-1366x768", (1366, 768), FILE + START + ["Return", "wait", "wait"], BUDGET),
    ("keyboard-budget-escape-1366x768", (1366, 768), FILE + START + ["Escape", "wait", "wait"], BUDGET),
    # P505-02: the file is corrected (or removed) while the app runs; the
    # next Avvia reads it again. Invalid → valid shows the warning, invalid →
    # removed runs without a budget. First Avvia is refused while invalid.
    ("keyboard-budget-invalid-fixed-1366x768", (1366, 768),
     FILE + START + ["budget-valid"] + ["Return", "wait", "wait"], INVALID_BUDGET),
    ("keyboard-budget-invalid-removed-1366x768", (1366, 768),
     FILE + START + ["budget-remove"] + ["Return", "wait", "wait"], INVALID_BUDGET),
    # T-MIG-P5-06: operator cancel. "Interrompi analisi" follows "Avvia".
    ("keyboard-run-interrupt-offered-1366x768", (1366, 768), FILE_BIG + START_NOWAIT + ["Tab"]),
    ("keyboard-run-cancelled-1366x768", (1366, 768), FILE_BIG + START_NOWAIT + ["Tab", "Return", "wait", "wait", "wait"]),
    # A completed run publishes a report; a newer run is cancelled: the old
    # report is named as the previous analysis', never as this one's result.
    ("keyboard-run-cancelled-previous-report-1366x768", (1366, 768),
     FILE + START + ["wait", "wait"] + ["shift-Tab"] * 4 + ["Return", f"dialog:{SAMPLE_DIR}/big.txt", "wait"]
     + START_NOWAIT + ["Tab", "Return", "wait", "wait", "wait"]),
    # T-MIG-P5-07: Informazioni. After Return focus is on the h1, so Tab
    # reaches the first license disclosure; Return opens it, Tab focuses its
    # scrollable text. After a completed run, shift-Tab (BACK) from «Avvia
    # analisi» reaches the Informazioni button: report provenance beside the selection's.
    ("keyboard-informazioni-license-1366x768", (1366, 768), ["Tab"] * STOPS["informazioni"] + ["Return", "Tab", "Return", "Tab"]),
    ("keyboard-informazioni-license-640x480", (640, 480), ["Tab"] * STOPS["informazioni"] + ["Return", "Tab", "Return", "Tab"]),
    # T-MIG-P6-01: Risultati with the summary and the virtualised grid.
    ("results-grid-1366x768", (1366, 768), GRID),
    ("results-grid-640x480", (640, 480), GRID),
    ("results-grid-workarea", None, GRID),
    ("results-grid-page-2-1366x768", (1366, 768), GRID + ["Tab"] * 12 + ["Return", "wait"]),
    ("results-grid-scrolled-1366x768", (1366, 768), GRID + ["Tab"] * 9 + ["End", "wait"]),
    # From the section title one shift-Tab reaches the theme group: Scuro.
    ("results-grid-dark-1366x768", (1366, 768), GRID + ["shift-Tab", "Down", "Down", "wait"]),
    ("results-valid-1366x768", (1366, 768), FILE + START + TO_RESULTS),
    # From the section title one shift-Tab reaches the theme group: Chiaro.
    ("results-grid-light-1366x768", (1366, 768), GRID + ["shift-Tab", "Down", "wait"]),
    # T-MIG-P6-02: the five exact filters. Line 42: one match. The code in
    # lower case: no match (exact, case-sensitive). The exact code: every
    # diagnostic, counted as matches. Line 0: refused next to the field, no
    # query. Then «Azzera» (Tab from «Riga») goes back to the whole report.
    # Tab x3 from «Riga» (x7 from «Codice») focuses the grid viewport, scrolling the rows into view.
    ("results-filter-line-1366x768", (1366, 768), GRID + TO_LINE + ["type:42", "Return", "wait", "wait"] + ["Tab"] * 3 + ["wait"]),
    ("results-filter-line-640x480", (640, 480), GRID + TO_LINE + ["type:42", "Return", "wait", "wait"]),
    ("results-filter-code-nomatch-1366x768", (1366, 768), GRID + TO_CODE + ["type:e_record_length", "Return", "wait", "wait"]),
    ("results-filter-code-1366x768", (1366, 768), GRID + TO_CODE + ["type:E_RECORD_LENGTH", "Return", "wait", "wait"] + ["Tab"] * 7 + ["wait"]),
    ("results-filter-line-invalid-1366x768", (1366, 768), GRID + TO_LINE + ["type:0", "Return", "wait"]),
    # T-MIG-P6-03: Tab x9 from the title focuses the grid viewport; Down
    # selects the first row and Rust pins its detail (panel on the right at
    # 1366, under the table at 640). With line 42 there is one row and no
    # pager: Tab from the row reaches «Mostra il contesto» in the panel.
    ("results-detail-1366x768", (1366, 768), GRID + ["Tab"] * 9 + ["Down", "wait", "wait"]),
    # At 640 the panel is under the table: focusing «Mostra il contesto» scrolls it into view.
    ("results-detail-640x480", (640, 480),
     GRID + TO_LINE + ["type:42", "Return", "wait", "wait"] + ["Tab"] * 3 + ["Down", "wait", "wait", "Tab", "wait"]),
    ("results-detail-keys-1366x768", (1366, 768), GRID + ["Tab"] * 9 + ["Down", "Down", "Down", "wait", "wait"]),
    ("results-detail-context-1366x768", (1366, 768),
     GRID + TO_LINE + ["type:42", "Return", "wait", "wait"] + ["Tab"] * 3 + ["Down", "wait", "wait", "Tab", "Return", "wait", "wait"]),
    # Tab x9 reaches the grid, Down selects the first field diagnostic; with
    # three rows there is no pager. In the panel Tab x1 is «Leggi il testo
    # completo» of the message, x2 the one of the guide (both longer than the
    # 256-byte preview), x3 «Mostra il contesto».
    ("results-guide-1366x768", (1366, 768), FIELDS + ["Tab"] * 9 + ["Down", "wait", "wait"]),
    ("results-guide-full-1366x768", (1366, 768), FIELDS + ["Tab"] * 9 + ["Down", "wait", "wait", "Tab", "Tab", "Return", "wait", "wait"]),
    ("results-guide-full-640x480", (640, 480), FIELDS + ["Tab"] * 9 + ["Down", "wait", "wait", "Tab", "Tab", "Return", "wait", "wait"]),
    ("results-guide-context-1366x768", (1366, 768), FIELDS + ["Tab"] * 9 + ["Down", "wait", "wait"] + ["Tab"] * 3 + ["Return", "wait", "wait"]),
    # T-MIG-P6-05: in the panel Tab x3 is «Mostra il dominio»; once Rust lists
    # the declarations the focus is on the section title, so Tab reaches
    # «Consulta i valori» of the first one. Row 2 is F2 (values "A", "É").
    ("results-domain-1366x768", (1366, 768), FIELDS + ["Tab"] * 9 + ["Down", "wait", "wait"] + ["Tab"] * 3 + ["Return", "wait", "wait"]),
    ("results-domain-values-1366x768", (1366, 768),
     FIELDS + ["Tab"] * 9 + ["Down", "Down", "wait", "wait"] + ["Tab"] * 3 + ["Return", "wait", "wait", "Tab", "Return", "wait", "wait"]),
    # T-MIG-P7-02: hostile.txt on the hostile bundle: F1 "<i>" is not
    # numeric, F2 "<b>" is not allowed; names, messages, values and the
    # domain ("<a>") must appear as text, and the collector must see nothing.
    ("injection-results-1366x768", (1366, 768), INJECTION, None, hostile_bundle),
    ("injection-detail-1366x768", (1366, 768), INJECTION + ["Tab"] * 9 + ["Down", "wait", "wait"], None, hostile_bundle),
    ("injection-domain-values-1366x768", (1366, 768),
     INJECTION + ["Tab"] * 9 + ["Down", "Down", "wait", "wait"] + ["Tab"] * 3 + ["Return", "wait", "wait", "Tab", "Return", "wait", "wait"],
     None, hostile_bundle),
    ("results-domain-values-640x480", (640, 480),
     FIELDS + ["Tab"] * 9 + ["Down", "Down", "wait", "wait"] + ["Tab"] * 3 + ["Return", "wait", "wait", "Tab", "Return", "wait", "wait"]),
    # T-MIG-P6-06: fields.txt on a bundle with F2 bound to a reference
    # dataset. Row 2 is F2 ("B"); its declarations are the allowed values (1)
    # and the reference (2): Tab x2 from the section title reaches «Consulta i
    # valori» of the reference, read by a Rust worker. Verified evidence lists
    # "AA", "ZZ" with the digest; degraded evidence lists nothing.
    ("results-reference-1366x768", (1366, 768), REFERENCE, None, verified_reference),
    ("results-reference-640x480", (640, 480), REFERENCE, None, verified_reference),
    ("results-reference-degraded-1366x768", (1366, 768), REFERENCE, None, degraded_reference),
    # T-MIG-P6-08: Down picks JSONL; Tab reaches «Salva report…»; the real
    # native save dialog gets SAMPLE_DIR/r (GTK keeps the proposed ".jsonl").
    # Rust writes r.jsonl and r.jsonl.summary.json: main() records their
    # SHA-256 in the receipt for the comparison with the CLI. Then a closed
    # dialog: nothing written. The card at 640.
    ("results-export-1366x768", (1366, 768),
     EXPORT + ["Down", "wait", "Tab", "Return", f"dialog:{SAMPLE_DIR}/r", "wait", "wait", "wait"]),
    ("results-export-cancel-1366x768", (1366, 768), EXPORT + ["Tab", "Return", "dialog-cancel", "wait"]),
    ("results-export-640x480", (640, 480), EXPORT + ["wait"]),
    ("results-filter-cleared-1366x768", (1366, 768),
     GRID + TO_LINE + ["type:42", "Return", "wait", "wait", "Tab", "Return", "wait", "wait"]),
    # T-MIG-P6-10: Full results; the second row is the cross-trace
    # diagnostic, its context lists S's and T's DATA; the Full report is
    # saved in the proposed XLSX format as rf.xlsx.
    ("results-full-1366x768", (1366, 768), FULL_RESULTS, None, True),
    # Work area: the taller panel shows both context entries (S and T).
    ("results-full-detail-context-workarea", None,
     FULL_RESULTS + ["Tab"] * 9 + ["Down", "Down", "wait", "wait"] + FULL_CONTEXT, None, True),
    ("results-full-export-1366x768", (1366, 768),
     FULL_RESULTS + ["Tab"] * 10 + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/rf", "wait", "wait", "wait"], None, True),
    ("keyboard-informazioni-report-1366x768", (1366, 768), FILE + START + ["wait", "wait"] + ["shift-Tab"] * BACK["informazioni"] + ["Return", "wait"]),
    # T-MIG-P5-09: Full selection on the external bundle (last item True).
    ("full-selection-1366x768", (1366, 768), FULL, None, True),
    ("full-selection-640x480", (640, 480), FULL, None, True),
    # Both files assigned; unit applied on leaving the field; year "20x6"
    # is refused in React (never sent) and announced at the field; the last
    # Tab (no new request: the field is already failed) scrolls it into view.
    ("full-parameter-blocked-1366x768", (1366, 768),
     FULL_ST + ["Tab", "type:a", "Tab", "wait", "type:20x6", "Return", "wait", "Tab"], None, True),
    # Only S assigned, no parameter: Rust refuses the plan at Avvia.
    ("full-prepare-refused-1366x768", (1366, 768), FULL_S + ["Tab", "Tab", "Tab"] + START, None, True),
    # S and T, unit a and year 2026: the run completes in Full.
    ("full-run-completed-1366x768", (1366, 768),
     FULL_ST + ["Tab", "type:a", "Tab", "wait", "type:2026", "Tab", "wait"] + ["Tab"] * 3 + ["Return", "wait", "wait", "wait"], None, True),
    # T-MIG-P5-10: Full monitor. PASS1 of the large S, named from the plan
    # handle in the sample; a later capture of the same run; a cancel in
    # PASS1 with the last phase Rust reported; an invalid bundle (T's DATA
    # differs from S's) whose terminal is Rust's "Violazioni rilevate".
    ("full-monitor-pass1-1366x768", (1366, 768), FULL_BIG + FULL_PARAMS_START + ["wait"], None, True),
    ("full-monitor-later-1366x768", (1366, 768), FULL_BIG + FULL_PARAMS_START + ["wait"] * 6, None, True),
    ("full-run-cancelled-1366x768", (1366, 768), FULL_BIG + FULL_PARAMS_START + ["wait", "Tab", "Return", "wait", "wait", "wait"], None, True),
    ("full-run-invalid-1366x768", (1366, 768),
     FULL + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/fulls.txt", "wait", "Tab", "Return", f"dialog:{SAMPLE_DIR}/badt.txt", "wait"]
     + FULL_PARAMS_START + ["wait", "wait", "wait"], None, True),
]
# 200% scale: logical sizes inside the scaled monitor's work area. The
# minimum window (640x480 logical) and the whole work area cover both sides
# of the breakpoint only if the work area is wider than 960; on a 1920x1080
# output at scale 2 it is not, so both use the top bar. Tab reaches every
# control; the captures show whether any command falls outside the window.
SCALED_SCENARIOS = [
    ("scale2-analisi-640x480", (640, 480), []),
    ("scale2-analisi-workarea", None, []),
    ("scale2-keyboard-skip-link-640x480", (640, 480), ["Tab"]),
    ("scale2-keyboard-risultati-workarea", None, ["Tab"] * STOPS["risultati"] + ["Return"]),
    ("scale2-keyboard-informazioni-640x480", (640, 480), ["Tab"] * STOPS["informazioni"] + ["Return"]),
    ("scale2-keyboard-theme-light-640x480", (640, 480), ["Tab"] * STOPS["tema"] + ["Down"]),
    ("scale2-keyboard-theme-dark-workarea", None, ["Tab"] * STOPS["tema"] + ["Down", "Down"]),
]

# T-MIG-P7-06: the Risultati flows of P6 at the whole work area of a named
# monitor (with SCALED_SCENARIOS): the 1920x1080 and 1920x1200 monitors at
# scale 1, whose work areas are the largest viewports the brief allows
# without commands outside the monitor, and a headless output at scale 2.
WORKAREA_SCENARIOS = [
    ("workarea-analisi", None, []),
    ("workarea-results-grid", None, GRID),
    ("workarea-results-grid-dark", None, GRID + ["shift-Tab", "Down", "Down", "wait"]),
    ("workarea-results-detail", None, GRID + ["Tab"] * 9 + ["Down", "wait", "wait"]),
    ("workarea-results-domain-values", None,
     FIELDS + ["Tab"] * 9 + ["Down", "Down", "wait", "wait"] + ["Tab"] * 3 + ["Return", "wait", "wait", "Tab", "Return", "wait", "wait"]),
    ("workarea-results-export", None, EXPORT + ["wait"]),
    ("workarea-results-full-detail-context", None,
     FULL_RESULTS + ["Tab"] * 9 + ["Down", "Down", "wait", "wait"] + FULL_CONTEXT, None, True),
    ("workarea-informazioni-report", None, FILE + START + ["wait", "wait"] + ["shift-Tab"] * BACK["informazioni"] + ["Return", "wait"]),
]


def hypr(expression):
    result = subprocess.run(["hyprctl", "dispatch", expression], capture_output=True, text=True, timeout=10)
    if result.returncode != 0 or result.stdout.strip() != "ok":
        raise RuntimeError(f"dispatch failed: {expression}: {result.stdout}{result.stderr}")


def monitor_info(name):
    """Named (or focused) monitor; work area in logical pixels minus reserved space."""
    monitors = json.loads(subprocess.run(["hyprctl", "monitors", "-j"], capture_output=True,
                                         text=True, timeout=10, check=True).stdout)
    monitor = next(item for item in monitors if (item["name"] == name if name else item["focused"]))
    scale = monitor["scale"]
    width, height = round(monitor["width"] / scale), round(monitor["height"] / scale)
    left, top, right, bottom = monitor["reserved"]
    return {"name": monitor["name"], "scale": scale, "workspace": monitor["activeWorkspace"]["name"],
            "origin": (monitor["x"] + left, monitor["y"] + top),
            "area": (width - left - right, height - top - bottom)}


def png_size(path):
    """Width/height from the PNG header: physical pixels of the capture."""
    header = path.read_bytes()[16:24]
    return int.from_bytes(header[:4], "big"), int.from_bytes(header[4:], "big")


def owned_dialog(pid, main_address, deadline):
    """A second window of the same process: the native file dialog."""
    while time.monotonic() < deadline:
        clients = json.loads(subprocess.run(["hyprctl", "clients", "-j"], capture_output=True,
                                            text=True, timeout=10, check=True).stdout)
        for client in clients:
            if client["pid"] == pid and client["mapped"] and client["address"] != main_address:
                return client
        time.sleep(0.2)
    raise RuntimeError("native dialog not mapped")


def drive_dialog(pid, main_address, step):
    dialog = owned_dialog(pid, main_address, time.monotonic() + 15)
    target = f'window="address:{dialog["address"]}"'
    hypr(f'hl.dsp.focus({{{target}}})')
    time.sleep(1)
    if step == "dialog-cancel":
        keys = ["Escape"]
    else:
        path = step.removeprefix("dialog:")
        if not all(c.islower() or c.isdigit() or c in "/." for c in path):
            raise RuntimeError("dialog path must be typeable")
        names = {"/": "KP_Divide", ".": "period"}  # keypad slash: same on every layout
        keys = [names.get(c, c) for c in path]
    if step != "dialog-cancel":
        # GTK4 opens in "Recent" with type-to-search; Ctrl+L opens the location field.
        hypr(f'hl.dsp.send_shortcut({{mods="CTRL", key="l", {target}}})')
        time.sleep(0.5)
    for key in keys:
        hypr(f'hl.dsp.send_shortcut({{mods="", key="{key}", {target}}})')
        time.sleep(0.12)
    if step == "dialog-cancel":
        return
    # GTK4 may consume a first Enter to accept the autocompletion: confirm
    # until the dialog window is gone (bounded). The dialog may close between
    # the check and the key, so "window not found" on Enter means accepted.
    for _ in range(3):
        time.sleep(0.5)
        try:
            owned_dialog(pid, main_address, time.monotonic() + 0.5)
            hypr(f'hl.dsp.send_shortcut({{mods="", key="Return", {target}}})')
        except RuntimeError as error:
            if "not mapped" in str(error) or "window not found" in str(error):
                return
            raise
    raise RuntimeError("native dialog did not accept the file")


def owned_window(pid, deadline):
    while time.monotonic() < deadline:
        clients = json.loads(subprocess.run(["hyprctl", "clients", "-j"], capture_output=True,
                                            text=True, timeout=10, check=True).stdout)
        for client in clients:
            if client["pid"] == pid and client["mapped"]:
                return client
        time.sleep(0.2)
    raise RuntimeError("owned window not mapped")


def full_bundle(root):
    """External synthetic bundle for the Full scenarios: the golden schema
    with traces S and T joined on KEY (as tests/support/full_schema.rs) and
    the parameters unit (text, a/b, a join namespace) and year (integer)."""
    raw = json.loads((Path(__file__).resolve().parents[3] / "tests/golden/synthetic/v1/schema.json").read_text())
    trace = raw["traces"][0]
    trace["record_length"] = 6
    field = trace["fields"][0]
    trace["fields"] = [{**json.loads(json.dumps(field)), "id": fid,
                        "physical": {**field["physical"], "start": i * 2 + 1, "length": 2}}
                       for i, fid in enumerate(["PK", "KEY", "DATA"])]
    trace["record_key"]["fields"] = ["PK"]
    raw["traces"] = [{**json.loads(json.dumps(trace)), "id": tid} for tid in ("S", "T")]
    raw["required_capabilities"] = ["local.v1", "expressions.v1", "joins.v1"]
    policy = {"policy": "violation", "error_code": "E_RELATED_RECORD_MISSING",
              "diagnostic": {"code": "SYNTHETIC_MISSING", "message_template": "Missing related record for {rule_id}"}}
    raw["traces"][0]["joins"] = [{"id": "S_T", "target_trace": "T", "source_fields": ["KEY"], "target_fields": ["KEY"],
                                  "cardinality": "zero_or_one", "scope": "current_submission",
                                  "namespace_parameters": ["unit"], "on_missing_record": policy, "on_missing_trace": policy}]
    raw["traces"][0]["rules"] = [{"id": "COMPARE", "when": {"const": True}, "assertions": [{
        "kind": "field_compare", "left": {"ref": {"field": "DATA"}}, "operator": "==",
        "right": {"ref": {"trace": "T", "field": "DATA", "join": "S_T"}}, "value_type": "bytes"}],
        "error_code": "E_CROSS_FIELD", "message_template": "Synthetic {rule_id}: {condition}"}]
    raw["parameters"] = [{"id": "unit", "type": "string", "allowed_values": ["a", "b"]},
                         {"id": "year", "type": "integer", "min": 1, "max": 9999}]
    folder = root / "schemas" / raw["flow_id"] / raw["schema_version"]
    folder.mkdir(parents=True)
    (folder / "flow.json").write_text(json.dumps(raw))
    (root / "reference-data").mkdir()
    return root / "schemas", root / "reference-data"


# What a probe must leave on screen (T-UR-134): role and name of the focused
# control, whether it is chosen, and a text only the action can produce. A
# focus moved elsewhere, another section or an unchanged theme do not match.
HEADING, RADIO = "heading", "radio button"
EXPECTED = [
    ("skip-link", {"role": "link", "name": "Vai al contenuto"}),
    ("keyboard-risultati", {"role": HEADING, "name": "Risultati"}),
    ("informazioni-license", {"name": "Testo della licenza", "text": "IBM Plex"}),
    ("informazioni", {"role": HEADING, "name": "Informazioni"}),
    ("theme-light", {"role": RADIO, "name": "Chiaro", "checked": True}),
    ("theme-dark", {"role": RADIO, "name": "Scuro", "checked": True}),
    ("results-grid-light", {"role": RADIO, "name": "Chiaro", "checked": True}),
    ("results-grid-dark", {"role": RADIO, "name": "Scuro", "checked": True}),
    ("keyboard-selection", {"role": "combo box", "name": "Tracciato", "text": "Scegli il file del tracciato."}),
    ("full-selection", {"role": RADIO, "name": "Flusso completo", "checked": True, "text": "Scegli i file dei tracciati del flusso."}),
]


def expected(name):
    """The evidence a scenario must show, None when its pixels are enough."""
    return next((want for part, want in EXPECTED if part in name), None)


def problem(want, seen):
    """Why the accessibility reading `seen` does not prove `want`, or None.
    An unreadable tree proves nothing: the scenario fails."""
    if seen is None:
        return "no focused control was readable"
    if want.get("role", seen["role"]) != seen["role"] or not seen["name"].startswith(want["name"]):
        return f"focus on {seen['role']} «{seen['name']}», expected {want}"
    if want.get("checked") and not seen["checked"]:
        return f"«{seen['name']}» has the focus but is not chosen"
    if "text" in want and not any(want["text"] in text for text in seen["texts"]):
        return f"«{want['text']}» is not on screen"
    return None


def accessible(pid):
    """Focused control and texts of the owned app, from AT-SPI (python-gobject)."""
    import gi
    gi.require_version("Atspi", "2.0")
    from gi.repository import Atspi
    desktop = Atspi.get_desktop(0)
    desktop.clear_cache()
    apps = [desktop.get_child_at_index(i) for i in range(desktop.get_child_count())]
    stack = [app for app in apps if app is not None and app.get_process_id() == pid]
    focused, texts = None, []
    while stack:
        node = stack.pop()
        states = node.get_state_set()
        name = node.get_name() or ""
        text = node.get_text_iface()
        texts += [name] + ([Atspi.Text.get_text(text, 0, Atspi.Text.get_character_count(text))] if text else [])
        if states.contains(Atspi.StateType.FOCUSED) and node.get_role() not in (Atspi.Role.FRAME, Atspi.Role.DOCUMENT_WEB):
            focused = {"role": node.get_role_name(), "name": name or texts[-1],
                       "checked": states.contains(Atspi.StateType.CHECKED)}
        stack += [child for child in (node.get_child_at_index(i) for i in range(node.get_child_count())) if child is not None]
    return None if focused is None else {**focused, "texts": texts}


def self_test():
    """The verdicts on the probes, without display or app:
    `python3 tests/native_capture.py --self-test`."""
    seen = lambda role, name, checked=False, texts=(): {"role": role, "name": name, "checked": checked, "texts": list(texts)}
    about, dark = expected("keyboard-informazioni-640x480"), expected("keyboard-theme-dark-1366x768")
    assert problem(about, seen(HEADING, "Informazioni")) is None
    # Focus only, the section before it, and nothing readable.
    for wrong in (seen("push button", "Informazioni"), seen(HEADING, "Storico"), None):
        assert problem(about, wrong), wrong
    assert problem(dark, seen(RADIO, "Scuro", True)) is None
    for wrong in (seen(RADIO, "Scuro"), seen(RADIO, "Sistema", True), seen("push button", "Informazioni")):
        assert problem(dark, wrong), wrong
    chosen = expected("keyboard-selection-640x480")
    assert problem(chosen, seen("combo box", "Tracciato", texts=["Scegli il file del tracciato."])) is None
    assert problem(chosen, seen("combo box", "Tracciato", texts=["Scegli il flusso da analizzare."]))
    names = [item[0] for item in SCENARIOS + SCALED_SCENARIOS + WORKAREA_SCENARIOS if item[2]]
    assert all(any(part in name for name in names) for part, _ in EXPECTED)
    assert expected("results-valid-1366x768") is None
    with tempfile.TemporaryDirectory() as temporary:  # T-UR-163
        run = Path(temporary) / "lintra-desktop-run-a"
        run.mkdir()
        report = run / "errors.jsonl"
        report.write_text('{"code":"E","flow":"SYNTHETIC","schema_version":"v1"}\n')
        assert require_synthetic(temporary)["bundle"] == "external"
        for other in ('{"code":"E","flow":"CAD","schema_version":"2024-06.runtime-candidate.1"}\n',
                      '{"code":"E","flow":"SYNTHETIC","schema_version":"v2"}\n', ""):
            report.write_text(other)
            try:
                require_synthetic(temporary)
            except RuntimeError:
                continue
            raise AssertionError(f"accepted {other!r}")
    print("NATIVE_CAPTURE_SELF_TEST_OK")


def scenario(binary, output, monitor_name, name, size, keys, budget=None, full=False):
    with tempfile.TemporaryDirectory(prefix="lintra-desktop-capture-") as temporary:
        env = os.environ.copy()
        env.pop("NO_AT_BRIDGE", None)  # it would hide the accessibility tree
        # A private TMPDIR too: temporaries of an analysis still open when the
        # scenario terminates the app are removed with this directory, instead
        # of piling up in the system /tmp (a tmpfs: RAM) across campaigns.
        for key, folder in [("XDG_DATA_HOME", "data"), ("XDG_CONFIG_HOME", "config"),
                            ("XDG_CACHE_HOME", "cache"), ("TMPDIR", "tmp")]:
            directory = Path(temporary) / folder
            directory.mkdir(mode=0o700)
            env[key] = str(directory)
        # Tauri app_config_dir on Linux: $XDG_CONFIG_HOME/<identifier>.
        if full:  # True: the Full bundle; otherwise a bundle builder (P6-06)
            schemas, references = (full_bundle if full is True else full)(Path(temporary) / "bundle")
            env["LINTRA_SCHEMA_DIR"], env["LINTRA_REFERENCE_DATA_DIR"] = str(schemas), str(references)
        else:
            synthetic_bundle(env)
        config = Path(env["XDG_CONFIG_HOME"]) / "it.lintra.desktop"
        if budget is not None:
            config.mkdir(mode=0o700)
            (config / "resource-budget.json").write_bytes(budget)
        process = subprocess.Popen([str(binary)], env=env, cwd=temporary,
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        try:
            client = owned_window(process.pid, time.monotonic() + 30)
            target = f'window="address:{client["address"]}"'
            monitor = monitor_info(monitor_name)
            (left, top), area = monitor["origin"], monitor["area"]
            size = size or area
            if size[0] > area[0] or size[1] > area[1]:
                raise RuntimeError(f"{size} does not fit the work area {area}")
            hypr(f'hl.dsp.window.float({{action="enable", {target}}})')
            if monitor_name:
                hypr(f'hl.dsp.window.move({{workspace="{monitor["workspace"]}", {target}}})')
            hypr(f'hl.dsp.window.resize({{x={size[0]}, y={size[1]}, {target}}})')
            hypr(f'hl.dsp.window.move({{x={left}, y={top}, {target}}})')
            # Session look (opacity/blur) must not alter the captured pixels.
            for prop in ("opaque", "no_blur"):
                hypr(f'hl.dsp.window.set_prop({{prop="{prop}", value="1", {target}}})')
            hypr(f'hl.dsp.focus({{{target}}})')
            time.sleep(3)  # bootstrap IPC, fonts and two animation frames
            for key in keys:
                if key == "wait":  # a Rust round trip (schema capture, plan) in progress
                    time.sleep(1.5)
                    continue
                if key.startswith("dialog"):
                    drive_dialog(process.pid, client["address"], key)
                    continue
                if key.startswith("type:"):  # characters typed into the focused field
                    hypr(f'hl.dsp.focus({{{target}}})')
                    for char in key.removeprefix("type:"):
                        # P6-02: upper case and "_" for exact filter codes.
                        if char.isascii() and (char.islower() or char.isdigit()):
                            mods, key_name = "", char
                        elif char.isascii() and char.isupper():
                            mods, key_name = "SHIFT", char.lower()
                        elif char == "_":
                            # Hyprland resolves keysyms on the last layout of "us,it"
                            # (minus -> the "/" key) and the window reads us: the
                            # physical keycode of us "-" avoids the lookup.
                            mods, key_name = "SHIFT", "code:20"
                        else:
                            raise RuntimeError("typed text must be [A-Za-z0-9_]")
                        hypr(f'hl.dsp.send_shortcut({{mods="{mods}", key="{key_name}", {target}}})')
                        time.sleep(0.12)
                    continue
                if key == "budget-valid":  # the operator corrects the file
                    (config / "resource-budget.json").write_bytes(BUDGET)
                    continue
                if key == "budget-remove":  # the operator removes the file
                    (config / "resource-budget.json").unlink()
                    continue
                # Re-focus: focus rings are painted only in the active window.
                hypr(f'hl.dsp.focus({{{target}}})')
                # `key_name`, not `name`: `name` is the scenario (image file).
                mods, key_name = ("SHIFT", key.removeprefix("shift-")) if key.startswith("shift-") else ("", key)
                hypr(f'hl.dsp.send_shortcut({{mods="{mods}", key="{key_name}", {target}}})')
                time.sleep(0.4)
            hypr(f'hl.dsp.focus({{{target}}})')
            time.sleep(0.6)
            client = owned_window(process.pid, time.monotonic() + 5)
            if client["pid"] != process.pid:
                raise RuntimeError("window ownership changed")
            (x, y), (w, h) = client["at"], client["size"]
            image = output / f"{name}.png"
            subprocess.run(["grim", "-g", f"{x},{y} {w}x{h}", str(image)], check=True, timeout=15)
            want, seen = expected(name), None
            if want is not None:
                deadline = time.monotonic() + 5  # the tree follows the page
                while (wrong := problem(want, seen := accessible(process.pid))) and time.monotonic() < deadline:
                    time.sleep(0.3)
                if wrong is not None:
                    raise RuntimeError(f"{name}: {wrong}")
            if client["monitor"] != next(m["id"] for m in json.loads(subprocess.run(
                    ["hyprctl", "monitors", "-j"], capture_output=True, text=True, timeout=10,
                    check=True).stdout) if m["name"] == monitor["name"]):
                raise RuntimeError("window is not on the requested monitor")
            return {"name": name, "requested": list(size), "captured": [w, h],
                    "monitor": monitor["name"], "scale": monitor["scale"], "work_area": list(area),
                    "image_pixels": list(png_size(image)), "keys": keys,
                    "evidence": None if seen is None else {key: seen[key] for key in ("role", "name", "checked")},
                    "budget": None if budget is None else budget.decode(), "full_bundle": full if isinstance(full, bool) else full.__name__,
                    "image_sha256": hashlib.sha256(image.read_bytes()).hexdigest()}
        finally:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=10)


def spool_root(temporary):
    """Where the app keeps its run spools in a session whose XDG_DATA_HOME is
    `<temporary>/data` (U-OPS-03): no longer in TMPDIR (T-UR-106)."""
    return Path(temporary) / "data/Lintra/spool"


def active_run_spools(spool):
    """Run spools whose report is still being written: the atomic writer keeps
    `errors.jsonl.part` until publication renames it to `errors.jsonl`, so a
    completed report (spool kept with `errors.jsonl`) is never counted."""
    return sorted(p.name for p in Path(spool).glob("lintra-desktop-run-*")
                  if (p / "errors.jsonl.part").is_file() and not (p / "errors.jsonl").exists())


def close_during_run(binary, output):
    """T-MIG-P5-08, Slint parity "Annulla/chiudi": the owned window is closed
    by the compositor while a 245 MB run is active. The process must exit on
    its own with code 0 (cancel + join, P4-12) and leave no run spool in its
    private data root. A capture just before closing shows the run active."""
    with tempfile.TemporaryDirectory(prefix="lintra-desktop-close-") as temporary:
        env = os.environ.copy()
        for key, folder in [("XDG_DATA_HOME", "data"), ("XDG_CONFIG_HOME", "config"),
                            ("XDG_CACHE_HOME", "cache"), ("TMPDIR", "tmp")]:
            directory = Path(temporary) / folder
            directory.mkdir(mode=0o700)
            env[key] = str(directory)
        synthetic_bundle(env)
        process = subprocess.Popen([str(binary)], env=env, cwd=temporary,
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        try:
            client = owned_window(process.pid, time.monotonic() + 30)
            target = f'window="address:{client["address"]}"'
            monitor = monitor_info(None)
            (left, top) = monitor["origin"]
            hypr(f'hl.dsp.window.float({{action="enable", {target}}})')
            hypr(f'hl.dsp.window.resize({{x=1366, y=768, {target}}})')
            hypr(f'hl.dsp.window.move({{x={left}, y={top}, {target}}})')
            for prop in ("opaque", "no_blur"):
                hypr(f'hl.dsp.window.set_prop({{prop="{prop}", value="1", {target}}})')
            hypr(f'hl.dsp.focus({{{target}}})')
            time.sleep(3)
            for key in FILE_BIG + START_NOWAIT:
                if key == "wait":
                    time.sleep(1.5)
                elif key.startswith("dialog"):
                    drive_dialog(process.pid, client["address"], key)
                else:
                    hypr(f'hl.dsp.focus({{{target}}})')
                    hypr(f'hl.dsp.send_shortcut({{mods="", key="{key}", {target}}})')
                    time.sleep(0.4)
            client = owned_window(process.pid, time.monotonic() + 5)
            (x, y), (w, h) = client["at"], client["size"]
            image = output / "close-during-run-1366x768.png"
            subprocess.run(["grim", "-g", f"{x},{y} {w}x{h}", str(image)], check=True, timeout=15)
            # Checked last before closing: a run completed earlier must fail here.
            spools_running = active_run_spools(spool_root(temporary))
            assert spools_running, "no spool with a pending report: the run was not active when closed"
            closed_at = time.monotonic()
            hypr(f'hl.dsp.window.close({{{target}}})')
            code = process.wait(timeout=60)
            elapsed = round(time.monotonic() - closed_at, 2)
            left_over = sorted(p.name for p in spool_root(temporary).glob("lintra-desktop-run-*"))
            result = {"name": "close-during-run-1366x768", "exit_code": code, "seconds_to_exit": elapsed,
                      "spools_while_running": spools_running, "spools_after_exit": left_over,
                      "image_sha256": hashlib.sha256(image.read_bytes()).hexdigest()}
            assert code == 0 and not left_over, result
            return result
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=10)


def xlsx_cells(path):
    """Rows of each worksheet as text (inline or shared strings), placed by
    the cell reference column; standard library only."""
    import re
    import zipfile
    from xml.etree import ElementTree
    ns = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
    with zipfile.ZipFile(path) as archive:
        names = [sheet.get("name") for sheet in ElementTree.fromstring(archive.read("xl/workbook.xml")).iter(f"{{{ns['m']}}}sheet")]
        shared = []
        if "xl/sharedStrings.xml" in archive.namelist():
            shared = ["".join(t.text or "" for t in si.iter(f"{{{ns['m']}}}t"))
                      for si in ElementTree.fromstring(archive.read("xl/sharedStrings.xml")).findall("m:si", ns)]
        sheets = {}
        for number, name in enumerate(names, start=1):
            rows = []
            for row in ElementTree.fromstring(archive.read(f"xl/worksheets/sheet{number}.xml")).iter(f"{{{ns['m']}}}row"):
                values = []
                for cell in row.findall("m:c", ns):
                    letters = re.match(r"[A-Z]+", cell.get("r")).group(0)
                    index = 0
                    for letter in letters:
                        index = index * 26 + ord(letter) - 64
                    if cell.get("t") == "s":
                        text = shared[int(cell.find("m:v", ns).text)]
                    else:
                        text = "".join(t.text or "" for t in cell.iter(f"{{{ns['m']}}}t"))
                    values += [""] * (index - len(values))
                    values[index - 1] = text
                rows.append(values)
            sheets[name] = rows
    return sheets


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    binary = Path(sys.argv[1]).resolve(strict=True)
    output = Path(sys.argv[2]).resolve()
    output.mkdir(parents=True, exist_ok=True)
    monitor_name = sys.argv[3] if len(sys.argv) > 3 else None
    scenarios = SCALED_SCENARIOS + WORKAREA_SCENARIOS if monitor_name else SCENARIOS
    # LINTRA_CAPTURE_ONLY=<prefix>[,<prefix>]: only those scenarios and the
    # untouched baselines of their sizes (the pixel-change check needs them),
    # to capture new states without repeating the whole campaign.
    only = [prefix for prefix in os.environ.get("LINTRA_CAPTURE_ONLY", "").split(",") if prefix]
    if only:
        chosen = [item for item in scenarios if any(item[0].startswith(prefix) for prefix in only)]
        sizes = {item[1] for item in chosen}
        scenarios = [item for item in scenarios if item in chosen or (not item[2] and item[1] in sizes)]
        assert chosen, f"no scenario matches {only}"
    samples = Path(SAMPLE_DIR)
    samples.mkdir(exist_ok=False)
    try:
        (samples / "partial.txt").write_bytes(b"001A  \n" * 20000)  # 140000 bytes > 64 KiB sample
        (samples / "whole.txt").write_bytes(b"001A  \n001B  \r\n")  # 15 bytes, LF and CRLF
        (samples / "fulls.txt").write_bytes(b"01AAXX\n02BBYY\n")  # Full trace S (PK, KEY, DATA)
        (samples / "fullt.txt").write_bytes(b"01AAXX\n02BBYY\n")  # Full trace T: same KEY/DATA
        (samples / "fullsr.txt").write_bytes(b"01AAXX\n02CCYY\nbad\n")  # P6-10: S with three diagnostics
        (samples / "badt.txt").write_bytes(b"01AAZZ\n02BBYY\n")  # T: DATA of AA differs from S
        (samples / "onet.txt").write_bytes(b"001A  \n")  # T: the record every big.txt row joins
        (samples / "invalid.txt").write_bytes(b"001A\n" * 100_000)  # P6-01: 100 000 length diagnostics
        (samples / "hostile.txt").write_bytes(b"<i><b>\n")  # P7-02: F1 "<i>", F2 "<b>"
        (samples / "fields.txt").write_bytes(b"002B  \n00XA  \n")  # P6-04: field diagnostics (F1, F2)
        with (samples / "big.txt").open("wb") as big:  # 35 M records, 245 MB
            for _ in range(350):
                big.write(b"001A  \n" * 100_000)
        injection = any(item[0].startswith("injection-") for item in scenarios)
        stop = collector() if injection else None
        try:
            results = [scenario(binary, output, monitor_name, *item) for item in scenarios]
        finally:
            connections = stop() if stop else None
        # P6-08: the files the export scenario saved, exactly as Rust wrote them.
        exported = {file.name: {"bytes": file.stat().st_size, "sha256": hashlib.sha256(file.read_bytes()).hexdigest()}
                    for file in sorted(samples.glob("r.*")) + sorted(samples.glob("rf.*"))}
        names = {item[0] for item in scenarios}
        wanted = (["r.jsonl", "r.jsonl.summary.json"] if "results-export-1366x768" in names else []) \
            + (["rf.xlsx", "rf.xlsx.summary.json"] if "results-full-export-1366x768" in names else [])
        if not monitor_name:
            assert sorted(exported) == sorted(wanted), exported
        # P6-10: the cells of the Full XLSX, read back from the workbook Rust wrote.
        workbook = samples / "rf.xlsx"
        if workbook.exists():
            exported["rf.xlsx"]["sheets"] = xlsx_cells(workbook)
        close = None if monitor_name or only else close_during_run(binary, output)
    finally:
        for file in samples.iterdir():
            file.unlink()
        samples.rmdir()
    # A key sequence that changes the view or theme must change the pixels
    # compared with the untouched Analisi capture of the same size.
    baseline = {tuple(item["captured"]): item["image_sha256"] for item in results if not item["keys"]}
    for item in results:
        if item["keys"]:
            assert item["image_sha256"] != baseline.get(tuple(item["captured"])), item["name"]
    # Every scenario has its own image (a lost file would hide a scenario).
    names = [item["name"] for item in results]
    assert len(set(names)) == len(names) and all((output / f"{n}.png").is_file() for n in names), "one image per scenario"
    receipt = {"binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(), "scenarios": results}
    if close is not None:
        receipt["close_during_run"] = close
    if only:
        receipt["only"] = only
    if connections is not None:
        # P7-02: no load, navigation or request reached the loopback collector.
        assert connections == 0, f"collector saw {connections} connection(s)"
        receipt["collector"] = {"port": COLLECTOR_PORT, "connections": connections}
    if not monitor_name:
        receipt["export"] = exported
    (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("NATIVE_SHELL_CAPTURE_DONE", flush=True)


if __name__ == "__main__":
    main()
