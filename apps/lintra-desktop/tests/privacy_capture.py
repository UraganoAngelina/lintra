"""T-MIG-P7-03: privacy of DOM, logs, temporaries, WebView cache and crash recovery.

Personal CachyOS/Hyprland evidence (WebKitGTK), not a CI or release gate.
Usage: python3 tests/privacy_capture.py <binary> <output-dir>

A synthetic sentinel stands for personal data: it is the value of field F2
of the only record, so Rust reports it as the observed value of an
allowed-values diagnostic and the grid shows it. Each session runs the
product binary with private XDG_DATA_HOME, XDG_CONFIG_HOME, XDG_CACHE_HOME
and TMPDIR (where WebKitGTK and the run spool live), drives only the window
it owns, as tests/native_capture.py, and then searches every file for the
sentinel in ASCII and UTF-16LE:

- closed: the window is closed normally. Expected: exit 0, sentinel shown
  on screen, absent from stdout/stderr, profile, cache, configuration and
  TMPDIR; no run spool left.
- killed: SIGKILL with the report published, then a new launch on the same
  directories. Expected: the spool of the killed run is left (D05: no
  automatic cleanup after a crash), private (owner-only 0700 directory,
  owner uid) and untouched by the next launch, which starts with no report; the
  sentinel is nowhere else.
- dumped: SIGABRT with the report published. systemd-coredump keeps the
  process memory: the dump is searched to record the limitation, not to pass
  a check (the current page is in memory by design).

Writes <session>.png and receipt.json (binary, image and file SHA-256).
"""
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
import native_capture as nc  # noqa: E402

# 20 bytes no product string, test or font file contains.
SENTINEL = "ZQPRIVACYSENTINEL7Q3"
PATTERNS = {"ascii": SENTINEL.encode(), "utf16le": SENTINEL.encode("utf-16-le")}
SAMPLE_DIR = Path.home() / "lintrap703"
# Flow, version, trace and the sentinel file, then Avvia and Risultati, as the
# P6/P7 scenarios (the bundle has the same flow, version and trace).
RUN = (nc.SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/sentinel.txt", "wait"]
       + nc.START + nc.TO_RESULTS)
# The grid viewport, then Down: the detail of the first row; two more Tab
# reach «Leggi il testo completo», which scrolls «Valore letto» into view.
DETAIL = ["Tab"] * 9 + ["Down", "wait", "wait", "Tab", "Tab", "wait"]
# Risultati from the shell (skip link, Analisi, Risultati).
RESULTS_VIEW = ["Tab", "Tab", "Tab", "Return", "wait"]


def sentinel_bundle(root):
    """The embedded SYNTHETIC schema with F2 widened to 20 bytes: the record
    `001` + SENTINEL is valid except for F2, whose allowed value is "A"."""
    raw = json.loads((nc.Path(nc.__file__).resolve().parents[3] / "bundles/embedded/schemas/SYNTHETIC/v1/flow.json").read_text())
    trace = raw["traces"][0]
    trace["record_length"] = 3 + len(SENTINEL)
    f2 = trace["fields"][1]
    f2["physical"]["length"] = len(SENTINEL)
    f2["constraints"][0]["values"] = ["A"]
    folder = root / "schemas" / raw["flow_id"] / raw["schema_version"]
    folder.mkdir(parents=True)
    (folder / "flow.json").write_text(json.dumps(raw))
    (root / "reference-data").mkdir()
    return root / "schemas", root / "reference-data"


def private_home(temporary):
    env = os.environ.copy()
    for key, folder in [("XDG_DATA_HOME", "data"), ("XDG_CONFIG_HOME", "config"),
                        ("XDG_CACHE_HOME", "cache"), ("TMPDIR", "tmp")]:
        directory = Path(temporary) / folder
        directory.mkdir(mode=0o700)
        env[key] = str(directory)
    schemas, references = sentinel_bundle(Path(temporary) / "bundle")
    env["LINTRA_SCHEMA_DIR"], env["LINTRA_REFERENCE_DATA_DIR"] = str(schemas), str(references)
    return env


def launch(binary, env, cwd):
    process = subprocess.Popen([str(binary)], env=env, cwd=cwd,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    client = nc.owned_window(process.pid, time.monotonic() + 30)
    target = f'window="address:{client["address"]}"'
    (left, top) = nc.monitor_info(None)["origin"]
    nc.hypr(f'hl.dsp.window.float({{action="enable", {target}}})')
    nc.hypr(f'hl.dsp.window.resize({{x=1366, y=768, {target}}})')
    nc.hypr(f'hl.dsp.window.move({{x={left}, y={top}, {target}}})')
    for prop in ("opaque", "no_blur"):
        nc.hypr(f'hl.dsp.window.set_prop({{prop="{prop}", value="1", {target}}})')
    nc.hypr(f'hl.dsp.focus({{{target}}})')
    time.sleep(3)  # bootstrap IPC, fonts and two animation frames
    return process, client, target


def drive(process, client, target, keys):
    """Only the keys these sessions use (see native_capture.scenario)."""
    for key in keys:
        if key == "wait":
            time.sleep(1.5)
        elif key.startswith("dialog"):
            nc.drive_dialog(process.pid, client["address"], key)
        else:
            nc.hypr(f'hl.dsp.focus({{{target}}})')
            mods, name = ("SHIFT", key.removeprefix("shift-")) if key.startswith("shift-") else ("", key)
            nc.hypr(f'hl.dsp.send_shortcut({{mods="{mods}", key="{name}", {target}}})')
            time.sleep(0.4)


def capture(process, output, name):
    client = nc.owned_window(process.pid, time.monotonic() + 5)
    if client["pid"] != process.pid:
        raise RuntimeError("window ownership changed")
    (x, y), (w, h) = client["at"], client["size"]
    image = output / f"{name}.png"
    subprocess.run(["grim", "-g", f"{x},{y} {w}x{h}", str(image)], check=True, timeout=15)
    return hashlib.sha256(image.read_bytes()).hexdigest()


def hits(data):
    return {name: data.count(pattern) for name, pattern in PATTERNS.items() if data.count(pattern)}


def scan(root):
    """Every regular file under root: relative path, size and sentinel hits."""
    files = []
    for path in sorted(Path(root).rglob("*")):
        if path.is_file() and not path.is_symlink():
            data = path.read_bytes()
            files.append({"path": str(path.relative_to(root)), "bytes": len(data), "hits": hits(data)})
    return files


def surfaces(temporary):
    """Profile, cache and configuration of the session; TMPDIR apart."""
    return {folder: scan(Path(temporary) / folder) for folder in ("data", "cache", "config")}


def run_spools(temporary):
    spools = []
    for directory in sorted((Path(temporary) / "tmp").glob("lintra-desktop-run-*")):
        info = directory.stat()
        entries = []
        for file in sorted(directory.iterdir()):
            stat = file.stat()
            data = file.read_bytes()
            entries.append({"name": file.name, "mode": oct(stat.st_mode & 0o777), "uid": stat.st_uid,
                            "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(), "hits": hits(data)})
        spools.append({"name": directory.name, "mode": oct(info.st_mode & 0o777), "uid": info.st_uid, "files": entries})
    return spools


def clean(found):
    return all(not item["hits"] for files in found.values() for item in files)


def stop(process, code_expected, target):
    """Close through the compositor (normal exit) and collect the streams."""
    nc.hypr(f'hl.dsp.window.close({{{target}}})')
    out, err = process.communicate(timeout=60)
    assert process.returncode == code_expected, process.returncode
    return out, err


def streams(out, err):
    return {"stdout_bytes": len(out), "stderr_bytes": len(err), "stdout_hits": hits(out), "stderr_hits": hits(err),
            "stderr_lines": err.decode(errors="replace").splitlines()[:20]}


def closed(binary, output):
    with tempfile.TemporaryDirectory(prefix="lintra-desktop-privacy-") as temporary:
        env = private_home(temporary)
        process, client, target = launch(binary, env, temporary)
        try:
            drive(process, client, target, RUN)
            grid = capture(process, output, "closed-results-1366x768")
            drive(process, client, target, DETAIL)
            detail = capture(process, output, "closed-detail-1366x768")
            spools_open = run_spools(temporary)
            out, err = stop(process, 0, target)
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=10)
        found = surfaces(temporary)
        # GTK's chooser records the chosen file (path, not content) in the
        # user's recent files: an OS-side trace recorded as a limitation.
        recent = Path(temporary) / "data" / "recently-used.xbel"
        result = {"exit_code": process.returncode, "images": {"results": grid, "detail": detail},
                  "recent_files_list_input": recent.is_file() and str(SAMPLE_DIR / "sentinel.txt") in recent.read_text(),
                  "spools_while_open": spools_open, "spools_after_exit": run_spools(temporary),
                  "streams": streams(out, err), "surfaces": found, "tmp": scan(Path(temporary) / "tmp")}
        # The run reached the published report while open: its spool holds the sentinel.
        assert any(f["name"] == "errors.jsonl" and f["hits"] for s in spools_open for f in s["files"]), result
        assert not result["spools_after_exit"] and not result["tmp"], result
        assert clean(found) and not result["streams"]["stdout_hits"] and not result["streams"]["stderr_hits"], result
        return result


def killed(binary, output):
    with tempfile.TemporaryDirectory(prefix="lintra-desktop-privacy-") as temporary:
        env = private_home(temporary)
        process, client, target = launch(binary, env, temporary)
        try:
            drive(process, client, target, RUN)
            before = capture(process, output, "killed-results-1366x768")
            process.send_signal(signal.SIGKILL)
            out, err = process.communicate(timeout=30)
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=10)
        left = run_spools(temporary)
        after_kill = surfaces(temporary)
        # Relaunch on the same directories: no report, nothing reused or repaired.
        again, client, target = launch(binary, env, temporary)
        try:
            start = capture(again, output, "restart-analisi-1366x768")
            drive(again, client, target, RESULTS_VIEW)
            view = capture(again, output, "restart-risultati-1366x768")
            out2, err2 = stop(again, 0, target)
        finally:
            if again.poll() is None:
                again.kill()
                again.wait(timeout=10)
        result = {"kill_exit": process.returncode, "images": {"before_kill": before, "restart": start, "restart_results": view},
                  "streams_killed": streams(out, err), "streams_restart": streams(out2, err2),
                  "spools_after_kill": left, "spools_after_restart": run_spools(temporary),
                  "surfaces_after_kill": after_kill, "surfaces_after_restart": surfaces(temporary),
                  "restart_exit": again.returncode}
        uid = os.getuid()
        assert process.returncode == -signal.SIGKILL, result
        assert len(left) == 1 and left[0]["mode"] == "0o700" and left[0]["uid"] == uid, result
        # The files keep the writer's mode: the owner-only directory denies traversal.
        assert all(f["uid"] == uid for f in left[0]["files"]), result
        assert any(f["name"] == "errors.jsonl" and f["hits"] for f in left[0]["files"]), result
        assert result["spools_after_restart"] == left, result  # D05: left as it was for the operator
        assert clean(after_kill) and clean(result["surfaces_after_restart"]), result
        for name in ("streams_killed", "streams_restart"):
            assert not result[name]["stdout_hits"] and not result[name]["stderr_hits"], result
        return result


def dumped(binary, output):
    """SIGABRT: the dump is the process memory. Recorded, not asserted clean."""
    if not Path("/usr/bin/coredumpctl").exists():
        return {"status": "NOT_RUN", "reason": "coredumpctl not available"}
    with tempfile.TemporaryDirectory(prefix="lintra-desktop-privacy-") as temporary:
        env = private_home(temporary)
        process, client, target = launch(binary, env, temporary)
        try:
            drive(process, client, target, RUN)
            capture(process, output, "dumped-results-1366x768")
            pid = process.pid
            process.send_signal(signal.SIGABRT)
            out, err = process.communicate(timeout=60)
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=10)
        dump = Path(temporary) / "core"
        deadline = time.monotonic() + 120
        while time.monotonic() < deadline:
            got = subprocess.run(["coredumpctl", "--no-pager", "-q", "dump", str(pid), "-o", str(dump)],
                                 capture_output=True, timeout=120)
            if got.returncode == 0 and dump.is_file():
                break
            time.sleep(2)
        else:
            return {"status": "NOT_RUN", "reason": "dump not retrievable", "signal_exit": process.returncode}
        data = dump.read_bytes()
        return {"status": "RECORDED", "signal_exit": process.returncode, "dump_bytes": len(data), "dump_hits": hits(data),
                "streams": streams(out, err), "surfaces": surfaces(temporary), "spools": run_spools(temporary),
                "core_pattern": Path("/proc/sys/kernel/core_pattern").read_text().strip()}


def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    output = Path(sys.argv[2]).resolve()
    output.mkdir(parents=True, exist_ok=True)
    SAMPLE_DIR.mkdir(exist_ok=False)
    try:
        (SAMPLE_DIR / "sentinel.txt").write_bytes(f"001{SENTINEL}\n".encode())
        sessions = {"closed": closed(binary, output), "killed": killed(binary, output), "dumped": dumped(binary, output)}
    finally:
        for file in SAMPLE_DIR.iterdir():
            file.unlink()
        SAMPLE_DIR.rmdir()
    receipt = {"binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(), "sentinel": SENTINEL,
               "patterns": sorted(PATTERNS), **sessions}
    (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("PRIVACY_CAPTURE_DONE", flush=True)


if __name__ == "__main__":
    main()
