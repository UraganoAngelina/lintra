"""T-MIG-P7-05: shutdown duration of the product binary (WebKitGTK, Hyprland).

Personal CachyOS evidence, not a CI or release gate. Usage:
  TMPDIR=<disk dir> python3 tests/lifecycle_native.py <binary> <output-dir>
  TMPDIR=<disk dir> python3 tests/lifecycle_native.py --capture <binary> <output-dir>
  python3 tests/lifecycle_native.py --self-test

Each session has private XDG directories under TMPDIR (the run spool lands
in the data one; keep it on disk). The window is closed through the compositor, as the
operator closes it, in three states:
- idle: nothing selected;
- running-1m: 1M records (one E_RECORD_LENGTH each), closed 300 ms after the
  run spool appeared, before the report is published;
- results-300k: 300k records published, results grid shown with a row
  selected.
Measured from the close dispatch: the app process exit and the end of every
descendant (WebKit web and network processes); the exit code, the spools left
in it and stderr are recorded. The compositor call is timed apart.
Before each session MemAvailable must exceed LINTRA_PERF_MIN_AVAILABLE_MIB
(default 1536), else the session is SKIPPED_LOW_MEMORY.
"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
import native_capture as nc  # noqa: E402
import privacy_capture as pc  # noqa: E402
from perf_direct import sha256  # noqa: E402
from perf_native import available_mib, descendants, published, stats  # noqa: E402

SAMPLE_DIR = Path.home() / "lintrap705"
REPEATS = 5
RECORDS = {"running-1m": 1_000_000, "results-300k": 300_000}


def alive(pid):
    try:
        state = (Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0])
    except (OSError, IndexError):
        return False
    return state != "Z"


def wait_gone(pids, started, limit=30.0):
    """ms from `started` until none of `pids` is alive, or None after `limit`."""
    while any(alive(pid) for pid in pids):
        if time.perf_counter() - started > limit:
            return None
        time.sleep(0.002)
    return round((time.perf_counter() - started) * 1000, 1)


def close(process, target):
    tree = [pid for pid in descendants(process.pid) if pid != process.pid]
    started = time.perf_counter()
    nc.hypr(f'hl.dsp.window.close({{{target}}})')
    dispatched = round((time.perf_counter() - started) * 1000, 1)
    out, err = process.communicate(timeout=60)
    exited = round((time.perf_counter() - started) * 1000, 1)
    return {"dispatch_ms": dispatched, "close_to_exit_ms": exited,
            "close_to_tree_gone_ms": wait_gone(tree, started), "descendants": len(tree),
            "exit_code": process.returncode, "stdout_bytes": len(out),
            "stderr_lines": err.decode(errors="replace").splitlines()[:10]}


def private_env(temporary):
    """Private XDG directories and TMPDIR; the SYNTHETIC bundle as external."""
    env = os.environ.copy()
    for key, folder in [("XDG_DATA_HOME", "data"), ("XDG_CONFIG_HOME", "config"),
                        ("XDG_CACHE_HOME", "cache"), ("TMPDIR", "tmp")]:
        directory = Path(temporary) / folder
        directory.mkdir(mode=0o700)
        env[key] = str(directory)
    return nc.synthetic_bundle(env), nc.spool_root(temporary)


def session(binary, scenario, minimum):
    free = available_mib()
    if free is not None and free < minimum:
        return {"status": "SKIPPED_LOW_MEMORY", "available_mib": free}
    with tempfile.TemporaryDirectory(prefix="lintra-lifecycle-native-", dir=os.environ.get("TMPDIR")) as temporary:
        env, tmp = private_env(temporary)
        process, client, target = pc.launch(binary, env, temporary)
        state = {}
        try:
            if scenario != "idle":
                pc.drive(process, client, target, nc.SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/{scenario.replace('-', '')}.txt",
                                                               "wait"] + ["Tab"] * 4)
                nc.hypr(f'hl.dsp.focus({{{target}}})')
                pressed = time.perf_counter()
                nc.hypr(f'hl.dsp.send_shortcut({{mods="", key="Return", {target}}})')
                if scenario == "running-1m":
                    while not list(tmp.glob("lintra-desktop-run-*")):
                        if time.perf_counter() - pressed > 60:
                            raise RuntimeError("run spool not created in 60 s")
                        time.sleep(0.005)
                    time.sleep(0.3)
                else:
                    while not published(tmp):
                        if time.perf_counter() - pressed > 600:
                            raise RuntimeError("run not published in 600 s")
                        time.sleep(0.01)
                    state["schema"] = nc.require_synthetic(tmp)
                    pc.drive(process, client, target, nc.TO_RESULTS + ["Tab"] * 9 + ["Down", "wait"])
                state |= {"spools_at_close": len(list(tmp.glob("lintra-desktop-run-*"))),
                          "published_at_close": bool(published(tmp))}
            result = close(process, target)
        except BaseException:
            pc.reap(process)
            raise
        result.update(state)
        result["status"] = "MEASURED"
        result["spools_after_exit"] = [p.name for p in tmp.glob("lintra-desktop-run-*")]
        return result


def previous_capture(binary, output):
    """Risultati while a newer run is active (the note names the report as an
    earlier analysis's), then after that run publishes (no note). Two runs of
    the same 5M-record file, so the second one is still running when shown."""
    file = SAMPLE_DIR / "capture5m.txt"
    with tempfile.TemporaryDirectory(prefix="lintra-lifecycle-native-", dir=os.environ.get("TMPDIR")) as temporary:
        env, tmp = private_env(temporary)
        process, client, target = pc.launch(binary, env, temporary)
        try:
            pc.drive(process, client, target, nc.SELECT + ["Tab", "Return", f"dialog:{file}", "wait"] + ["Tab"] * 4)
            names = lambda: {p.name for p in published(tmp)}
            started = time.perf_counter()
            pc.drive(process, client, target, ["Return"])
            while not names():
                if time.perf_counter() - started > 600:
                    raise RuntimeError("first run not published in 600 s")
                time.sleep(0.05)
            schema = nc.require_synthetic(tmp)
            first = names()
            # Focus stays on «Avvia analisi». The spool is published before the
            # index scan and the acknowledged terminal: until then the button is
            # disabled and ignores Return, so it is pressed again every 2 s
            # until a new spool shows that the second run started, never after.
            started = time.perf_counter()
            while {p.name for p in tmp.glob("lintra-desktop-run-*")} <= first:
                if time.perf_counter() - started > 120:
                    raise RuntimeError("second run did not start")
                pc.drive(process, client, target, ["Return"])
                deadline = time.perf_counter() + 2
                while time.perf_counter() < deadline and {p.name for p in tmp.glob("lintra-desktop-run-*")} <= first:
                    time.sleep(0.05)
            # While a run is active the form is frozen and leaves the tab order:
            # from «Avvia analisi» 13 Shift+Tab reach «Risultati». Sent quickly
            # so the second run is still active when the view is captured.
            for _ in range(13):
                nc.hypr(f'hl.dsp.send_shortcut({{mods="SHIFT", key="Tab", {target}}})')
                time.sleep(0.12)
            pc.drive(process, client, target, ["Return", "wait"])
            during = {"running": names() == first, "sha256": pc.capture(process, output, "previous-report-during-run-1366x768")}
            # Rust drops the first report's spool when it replaces the published
            # report, on the poll that also returns the new terminal; the spool
            # rename alone comes earlier, before the index scan.
            started = time.perf_counter()
            while any((tmp / name).exists() for name in first):
                if time.perf_counter() - started > 600:
                    raise RuntimeError("second report not published in 600 s")
                time.sleep(0.05)
            time.sleep(3)  # the renderer then reads the new report (250 ms polls)
            after = {"sha256": pc.capture(process, output, "latest-report-after-run-1366x768")}
            out, err = pc.stop(process, 0, target)
        except BaseException:
            pc.reap(process)
            raise
        return {"schema": schema, "during_second_run": during, "after_second_run": after, "exit_code": process.returncode,
                "spools_after_exit": [p.name for p in tmp.glob("lintra-desktop-run-*")],
                "stderr_lines": err.decode(errors="replace").splitlines()[:10]}


def summary(runs):
    measured = [r for r in runs if r["status"] == "MEASURED"]
    return {key: stats([r[key] for r in measured]) for key in ("close_to_exit_ms", "close_to_tree_gone_ms")}


def self_test():
    # wait_gone sees a real process tree end, and gives up on one that does not.
    child = subprocess.Popen(["sleep", "0.3"])
    started = time.perf_counter()
    gone = wait_gone([child.pid], started)
    child.wait()
    # The zombie between exit and wait counts as gone.
    assert gone is not None and 250 <= gone < 2000, gone
    stuck = subprocess.Popen(["sleep", "30"])
    try:
        assert wait_gone([stuck.pid], time.perf_counter(), limit=0.2) is None
    finally:
        stuck.kill()
        stuck.wait()
    assert summary([{"status": "SKIPPED_LOW_MEMORY"}])["close_to_exit_ms"] == {"n": 0, "timeouts": 0}
    print("LIFECYCLE_NATIVE_SELF_TEST_OK")


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    if sys.argv[1] == "--capture":
        binary, output = Path(sys.argv[2]).resolve(strict=True), Path(sys.argv[3]).resolve()
        output.mkdir(parents=True, exist_ok=True)
        SAMPLE_DIR.mkdir(exist_ok=False)
        try:
            (SAMPLE_DIR / "capture5m.txt").write_bytes(b"001A\n" * 5_000_000)
            result = previous_capture(binary, output)
        finally:
            for file in SAMPLE_DIR.iterdir():
                file.unlink()
            SAMPLE_DIR.rmdir()
        assert result["during_second_run"]["running"] and result["exit_code"] == 0 and not result["spools_after_exit"], result
        result["binary_sha256"] = hashlib.sha256(binary.read_bytes()).hexdigest()
        (output / "capture-receipt.json").write_text(json.dumps(result, indent=2) + "\n")
        return print("LIFECYCLE_CAPTURE_DONE", flush=True)
    binary = Path(sys.argv[1]).resolve(strict=True)
    output = Path(sys.argv[2]).resolve()
    output.mkdir(parents=True, exist_ok=True)
    minimum = int(os.environ.get("LINTRA_PERF_MIN_AVAILABLE_MIB", "1536"))
    SAMPLE_DIR.mkdir(exist_ok=False)
    inputs = {}
    try:
        for scenario, count in RECORDS.items():
            path = SAMPLE_DIR / f"{scenario.replace('-', '')}.txt"
            path.write_bytes(b"001A\n" * count)
            inputs[scenario] = {"records": count, "sha256": sha256(path)}
        sessions = {scenario: [session(binary, scenario, minimum) for _ in range(REPEATS)]
                    for scenario in ("idle", "running-1m", "results-300k")}
    finally:
        for file in SAMPLE_DIR.iterdir():
            file.unlink()
        SAMPLE_DIR.rmdir()
    for scenario, runs in sessions.items():
        for run in runs:
            if run["status"] == "MEASURED":
                assert run["exit_code"] == 0 and not run["spools_after_exit"], (scenario, run)
                assert run["close_to_tree_gone_ms"] is not None, (scenario, run)
    receipt = {"binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(), "tmpdir": os.environ.get("TMPDIR"),
               "inputs": inputs, "summary": {s: summary(r) for s, r in sessions.items()}, "sessions": sessions}
    (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("LIFECYCLE_NATIVE_DONE", flush=True)


if __name__ == "__main__":
    main()
