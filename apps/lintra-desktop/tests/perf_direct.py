"""T-MIG-P7-04: the direct call (CLI) on the very inputs the bridge measured.

Usage: python3 tests/perf_direct.py <lintra-cli> <inputs-dir> <manifest.json> <out.json>
       python3 tests/perf_direct.py --self-test
<inputs-dir> is written by the ignored test perf_write_inputs_for_the_direct_call
and <manifest.json> by tests/perf_manifest.py; before each scenario the files it
reads are hashed (outside the timed runs) and must match the manifest, and the
receipt records them with the compiled schema_hash of every summary.
TMPDIR and the output files should be on disk (a tmpfs /tmp is RAM).

Each run is a separate child: os.wait4 gives that child's own peak RSS
(ru_maxrss) and the wall time is measured around it. The summary's
total_errors must equal the oracle and the exit code must be the documented
one (0 valid, 2 invalid), or the run is not a measurement. Before each run
MemAvailable must exceed LINTRA_PERF_MIN_AVAILABLE_MIB (default 1536).
"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

REPEATS = 5
CAD = ["A", "B1", "C", "D"]


def available_mib():
    for line in Path("/proc/meminfo").read_text().splitlines():
        if line.startswith("MemAvailable:"):
            return int(line.split()[1]) // 1024
    return None


def stats(samples):
    ordered = sorted(samples)
    rank = lambda p: ordered[max(1, min(len(ordered), int(-(-len(ordered) * p // 1)))) - 1]
    return {"n": len(ordered), "min": ordered[0], "p50": rank(0.5), "p95": rank(0.95), "max": ordered[-1], "samples": samples}


def reap(child):
    """Terminate and collect a child this benchmark owns; kill after 10 s."""
    if child.returncode is None:
        child.terminate()
        try:
            child.wait(timeout=10)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait(timeout=10)


def run(command, out_dir):
    errors, summary = Path(out_dir) / "errors.jsonl", Path(out_dir) / "summary.json"
    started = time.perf_counter()
    child = subprocess.Popen(command + ["--errors", str(errors), "--summary", str(summary)],
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        _, status, usage = os.wait4(child.pid, 0)
    except BaseException:
        # Review R1: an interrupted driver must not leave the validator
        # running and writing its spool after it exits.
        reap(child)
        raise
    elapsed = (time.perf_counter() - started) * 1000
    child.returncode = os.waitstatus_to_exitcode(status)
    report = json.loads(summary.read_text())
    errors.unlink()
    summary.unlink()
    return child.returncode, elapsed, usage.ru_maxrss, report["total_errors"], report["schema_hash"]


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as file:
        while block := file.read(1 << 20):
            digest.update(block)
    return digest.hexdigest()


def provenance(files, manifest):
    """{manifest key: sha256} of the files a scenario reads, each checked."""
    hashes = {}
    for key, path in files.items():
        hashes[key] = sha256(path)
        assert manifest["files"][key]["sha256"] == hashes[key], f"{key} differs from the manifest"
    return hashes


def self_test():
    """An interrupted wait reaps a real child: terminated, or killed when it
    ignores SIGTERM. The child touches a file once ready (its handler set),
    and only then the patched wait4 raises the interrupt."""
    import signal
    from unittest import mock
    started = []
    real = subprocess.Popen

    def popen(*args, **kwargs):
        started.append(real(*args, **kwargs))
        return started[-1]
    with tempfile.TemporaryDirectory() as temporary:
        ready = Path(temporary) / "ready"
        child = ("import pathlib, signal, sys, time\n"
                 "if sys.argv[1] == 'ignore': signal.signal(signal.SIGTERM, signal.SIG_IGN)\n"
                 f"pathlib.Path({str(ready)!r}).touch()\n"
                 "time.sleep(60)\n")

        def interrupted_wait(pid, options):
            deadline = time.monotonic() + 10
            while not ready.exists():
                assert time.monotonic() < deadline, "child never became ready"
                time.sleep(0.01)
            raise KeyboardInterrupt
        for mode, expected in (("default", -signal.SIGTERM), ("ignore", -signal.SIGKILL)):
            ready.unlink(missing_ok=True)
            with mock.patch.object(subprocess, "Popen", popen), \
                    mock.patch.object(os, "wait4", interrupted_wait):
                try:
                    run([sys.executable, "-c", child, mode], temporary)
                except KeyboardInterrupt:
                    pass
                else:
                    raise AssertionError("the interrupt must propagate")
            # Reaped before the interrupt left run(): not running, collected.
            assert started[-1].returncode == expected, (mode, started[-1].returncode)
    print("PERF_DIRECT_SELF_TEST_PASS", flush=True)


def main():
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return
    cli, inputs = Path(sys.argv[1]).resolve(strict=True), Path(sys.argv[2]).resolve(strict=True)
    manifest, out = json.loads(Path(sys.argv[3]).read_text()), Path(sys.argv[4])
    minimum = int(os.environ.get("LINTRA_PERF_MIN_AVAILABLE_MIB", "1536"))
    common = ["--encoding", "utf8"]
    # The release CLI has no embedded bundle: the same SYNTHETIC schema files
    # the desktop embeds, given as an external bundle.
    embedded = Path(__file__).resolve().parents[3] / "bundles/synthetic"
    synthetic = ["--schema-dir", str(embedded / "schemas"), "--reference-data-dir", str(embedded / "reference-data")]
    synthetic_schema = {"embedded/schemas/SYNTHETIC/v1/flow.json": embedded / "schemas/SYNTHETIC/v1/flow.json"}
    scenarios = {}
    for name, expected in [("stress-300k", 300_000), ("stress-1m", 1_000_000)]:
        scenarios[name] = (["validate", "--flow", "SYNTHETIC", "--schema-version", "v1", "--trace", "T1",
                            "--input", str(inputs / f"{name}.txt")] + synthetic, expected,
                           {f"inputs/{name}.txt": inputs / f"{name}.txt", **synthetic_schema})
    for name, expected in [("cad-0", 0), ("cad-1", 1882), ("cad-100", 187_926)]:
        scenarios[name.replace("cad", "cad-shape")] = (
            ["validate-flow", "--flow", "CADSHAPE", "--schema-version", "v1",
             "--schema-dir", str(inputs / "schemas"), "--reference-data-dir", str(inputs / "reference-data")]
            + [arg for trace in CAD for arg in ("--trace-input", f"{trace}={inputs / name / (trace + '.txt')}")],
            expected,
            {**{f"inputs/{name}/{t}.txt": inputs / name / f"{t}.txt" for t in CAD},
             "inputs/schemas/CADSHAPE/v1/flow.json": inputs / "schemas/CADSHAPE/v1/flow.json"})
    results = {}
    with tempfile.TemporaryDirectory(prefix="lintra-perf-direct-") as temporary:
        for name, (args, expected, files) in scenarios.items():
            hashes = provenance(files, manifest)  # before the timed runs
            walls, peaks, schema_hashes = [], [], set()
            for repeat in range(REPEATS):
                free = available_mib()
                if free is not None and free < minimum:
                    results[name] = {"status": "SKIPPED_LOW_MEMORY", "at": repeat, "available_mib": free}
                    break
                code, wall, peak, total, schema_hash = run([str(cli)] + args + common, temporary)
                schema_hashes.add(schema_hash)
                assert code == (0 if expected == 0 else 2), (name, code)
                assert total == expected, (name, total, expected)
                walls.append(round(wall, 3))
                peaks.append(peak)
            else:
                assert len(schema_hashes) == 1, (name, schema_hashes)
                results[name] = {"status": "MEASURED", "expected_diagnostics": expected,
                                 "input_sha256": hashes, "schema_hash": schema_hashes.pop(),
                                 "wall_ms": stats(walls), "max_rss_kib": stats(peaks)}
    version = subprocess.run([str(cli), "--version"], capture_output=True, text=True, check=True).stdout.strip()
    out.write_text(json.dumps({"cli": version, "tmpdir": tempfile.gettempdir(), "scenarios": results}, indent=2) + "\n")
    print("PERF_DIRECT_DONE", flush=True)


if __name__ == "__main__":
    main()
