"""T-MIG-P7-04: native measurements of the product binary (WebKitGTK, Hyprland).

Personal CachyOS evidence, not a CI or release gate. Usage:
  TMPDIR=<disk dir> python3 tests/perf_native.py <binary> <inputs-dir> <manifest.json> <output-dir>
<inputs-dir> is written by the ignored test perf_write_inputs_for_the_direct_call
(stress-300k.txt, stress-1m.txt: one E_RECORD_LENGTH per record) and
<manifest.json> by tests/perf_manifest.py: each file is hashed before it is
copied for the file dialog and the copy must hash the same; the receipt
records both with the embedded schema file the binary compiles in.

One session per stress scenario, private XDG directories and TMPDIR (the run
spool lands there; keep it on disk, a tmpfs /tmp is RAM). Measured:
- run: from the Return on «Avvia analisi» to the published spool
  (errors.jsonl renamed from .part), polled every 10 ms;
- input → first visible change of the window: Home/End in the grid (the
  selection moves between row 1 and 128 and Rust pins its detail) and
  «Pagina 2»/«Pagina 1» in the pager (the first visits are not cached).
  A change is detected by comparing raw grim frames; the resolution is the
  frame time, recorded with the result;
- memory: VmRSS, VmHWM and Pss (smaps_rollup) of the app process and of every
  descendant (WebKit web and network processes), at each stage.
Before each session MemAvailable must exceed LINTRA_PERF_MIN_AVAILABLE_MIB
(default 1536), else the session is SKIPPED_LOW_MEMORY. Frame intervals of
the page (requestAnimationFrame) are not measured: the product carries no
probe, and none is added to the release bundle for this.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
import native_capture as nc  # noqa: E402
import privacy_capture as pc  # noqa: E402
from perf_direct import sha256  # noqa: E402

SAMPLE_DIR = Path.home() / "lintrap704"
SAMPLES = 20
TIMEOUT = 10.0


def available_mib():
    for line in Path("/proc/meminfo").read_text().splitlines():
        if line.startswith("MemAvailable:"):
            return int(line.split()[1]) // 1024
    return None


def descendants(pid):
    """pid and every process below it (WebKit helpers may be grandchildren)."""
    children = {}
    for entry in Path("/proc").iterdir():
        if entry.name.isdigit():
            try:
                ppid = int((entry / "stat").read_text().rsplit(")", 1)[1].split()[1])
            except (OSError, IndexError, ValueError):
                continue
            children.setdefault(ppid, []).append(int(entry.name))
    found, stack = [], [pid]
    while stack:
        current = stack.pop()
        found.append(current)
        stack.extend(children.get(current, []))
    return found


def memory(pid):
    processes = []
    for child in descendants(pid):
        try:
            status = Path(f"/proc/{child}/status").read_text()
            rollup = Path(f"/proc/{child}/smaps_rollup").read_text()
            name = Path(f"/proc/{child}/comm").read_text().strip()
        except OSError:
            continue
        field = lambda text, key: next((int(l.split()[1]) for l in text.splitlines() if l.startswith(key)), None)
        processes.append({"pid": child, "name": name, "rss_kib": field(status, "VmRSS:"),
                          "hwm_kib": field(status, "VmHWM:"), "pss_kib": field(rollup, "Pss:")})
    total = lambda key: sum(p[key] or 0 for p in processes)
    return {"processes": processes, "total_rss_kib": total("rss_kib"), "total_pss_kib": total("pss_kib")}


def frame(client):
    (x, y), (w, h) = client["at"], client["size"]
    return subprocess.run(["grim", "-t", "ppm", "-g", f"{x},{y} {w}x{h}", "-"],
                          capture_output=True, check=True, timeout=15).stdout


def latency(process, target, key):
    """ms from the key dispatch to the first frame that differs; frame time apart."""
    client = nc.owned_window(process.pid, time.monotonic() + 5)
    before = hashlib.sha256(frame(client)).digest()
    mods, name = ("SHIFT", key.removeprefix("shift-")) if key.startswith("shift-") else ("", key)
    nc.hypr(f'hl.dsp.focus({{{target}}})')
    sent = time.perf_counter()
    nc.hypr(f'hl.dsp.send_shortcut({{mods="{mods}", key="{name}", {target}}})')
    frames = []
    while time.perf_counter() - sent < TIMEOUT:
        start = time.perf_counter()
        changed = hashlib.sha256(frame(client)).digest() != before
        frames.append((time.perf_counter() - start) * 1000)
        if changed:
            time.sleep(0.5)  # let loading finish before the next sample
            return round((time.perf_counter() - sent - 0.5) * 1000, 2), round(max(frames), 2)
    return None, round(max(frames), 2)


def stats(samples):
    values = sorted(v for v in samples if v is not None)
    if not values:
        return {"n": 0, "timeouts": len(samples)}
    rank = lambda p: values[max(1, min(len(values), int(-(-len(values) * p // 1)))) - 1]
    return {"n": len(values), "timeouts": len(samples) - len(values), "p50_ms": rank(0.5),
            "p95_ms": rank(0.95), "max_ms": values[-1], "samples_ms": samples}


def published(tmp):
    return [p for p in Path(tmp).glob("lintra-desktop-run-*") if (p / "errors.jsonl").is_file()]


def session(binary, output, name, sample, minimum):
    free = available_mib()
    if free is not None and free < minimum:
        return {"status": "SKIPPED_LOW_MEMORY", "available_mib": free}
    base = os.environ.get("TMPDIR")
    with tempfile.TemporaryDirectory(prefix="lintra-perf-native-", dir=base) as temporary:
        env = os.environ.copy()
        for key, folder in [("XDG_DATA_HOME", "data"), ("XDG_CONFIG_HOME", "config"),
                            ("XDG_CACHE_HOME", "cache"), ("TMPDIR", "tmp")]:
            directory = Path(temporary) / folder
            directory.mkdir(mode=0o700)
            env[key] = str(directory)
        env.pop("LINTRA_SCHEMA_DIR", None)
        env.pop("LINTRA_REFERENCE_DATA_DIR", None)
        tmp = Path(temporary) / "tmp"
        launched = time.perf_counter()
        process, client, target = pc.launch(binary, env, temporary)
        # Up to the end of launch(): window mapped, floated, resized, moved
        # and focused through the compositor, minus its fixed 3 s settle. Not
        # the instant of the first mapped frame (review observation).
        launch_to_setup = round((time.perf_counter() - launched) * 1000 - 3000, 1)
        try:
            idle = memory(process.pid)
            pc.drive(process, client, target, nc.SELECT + ["Tab", "Return", f"dialog:{SAMPLE_DIR}/{sample}", "wait"]
                     + ["Tab"] * 4)
            nc.hypr(f'hl.dsp.focus({{{target}}})')
            pressed = time.perf_counter()
            nc.hypr(f'hl.dsp.send_shortcut({{mods="", key="Return", {target}}})')
            while not published(tmp):
                if time.perf_counter() - pressed > 600:
                    raise RuntimeError("run not published in 600 s")
                time.sleep(0.01)
            run_ms = round((time.perf_counter() - pressed) * 1000, 1)
            after_run = memory(process.pid)
            pc.drive(process, client, target, nc.TO_RESULTS + ["Tab"] * 9 + ["Down", "wait"])
            pc.capture(process, output, f"{name}-results-1366x768")
            selection = [latency(process, target, "End" if i % 2 == 0 else "Home") for i in range(SAMPLES)]
            after_selection = memory(process.pid)
            # Viewport → «Pagina precedente» → «Pagina 1» → «Pagina 2».
            pc.drive(process, client, target, ["Tab"] * 3)
            paging = []
            for i in range(SAMPLES // 2):
                paging.append(latency(process, target, "Return"))  # «Pagina 2», then «Pagina 1»
                pc.drive(process, client, target, ["shift-Tab"] if i % 2 == 0 else ["Tab"])
            pc.capture(process, output, f"{name}-paged-1366x768")
            after_paging = memory(process.pid)
            out, err = pc.stop(process, 0, target)
        except BaseException:
            pc.reap(process)
            raise
        frames = [f for _, f in selection + paging]
        return {"status": "MEASURED", "sample": sample, "exit_code": process.returncode,
                "launch_to_setup_ms": launch_to_setup, "run_to_published_ms": run_ms,
                "selection_input_to_change": stats([v for v, _ in selection]),
                "page_input_to_change": stats([v for v, _ in paging]),
                "frame_capture_ms_max": max(frames) if frames else None,
                "memory": {"idle": idle, "after_run": after_run, "after_selection": after_selection,
                           "after_paging": after_paging},
                "spools_after_exit": [p.name for p in tmp.glob("lintra-desktop-run-*")],
                "stderr_lines": err.decode(errors="replace").splitlines()[:10]}


def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    inputs = Path(sys.argv[2]).resolve(strict=True)
    manifest = json.loads(Path(sys.argv[3]).read_text())
    output = Path(sys.argv[4]).resolve()
    output.mkdir(parents=True, exist_ok=True)
    minimum = int(os.environ.get("LINTRA_PERF_MIN_AVAILABLE_MIB", "1536"))
    schema = "embedded/schemas/SYNTHETIC/v1/flow.json"
    provenance = {schema: sha256(Path(__file__).resolve().parents[3] / "bundles/embedded/schemas/SYNTHETIC/v1/flow.json")}
    assert provenance[schema] == manifest["files"][schema]["sha256"], schema
    SAMPLE_DIR.mkdir(exist_ok=False)
    try:
        for name in ("stress-300k", "stress-1m"):
            key, copy = f"inputs/{name}.txt", SAMPLE_DIR / f"{name.replace('-', '')}.txt"
            provenance[key] = sha256(inputs / f"{name}.txt")
            assert provenance[key] == manifest["files"][key]["sha256"], key
            shutil.copyfile(inputs / f"{name}.txt", copy)
            assert sha256(copy) == provenance[key], f"copy of {key} differs"
        sessions = {name: session(binary, output, name, f"{name.replace('-', '')}.txt", minimum)
                    for name in ("stress-300k", "stress-1m")}
    finally:
        for file in SAMPLE_DIR.iterdir():
            file.unlink()
        SAMPLE_DIR.rmdir()
    for name, result in sessions.items():
        if result["status"] == "MEASURED":
            assert result["exit_code"] == 0 and not result["spools_after_exit"], (name, result)
    receipt = {"binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
               "tmpdir": os.environ.get("TMPDIR"), "input_sha256": provenance, "sessions": sessions}
    (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print("PERF_NATIVE_DONE", flush=True)


if __name__ == "__main__":
    main()
