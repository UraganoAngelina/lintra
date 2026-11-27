"""T-MIG-P7-04: the direct call (CLI) on the very inputs the bridge measured.

Usage: python3 tests/perf_direct.py <lintra-cli> <inputs-dir> <out.json>
<inputs-dir> is written by the ignored test perf_write_inputs_for_the_direct_call;
TMPDIR and the output files should be on disk (a tmpfs /tmp is RAM).

Each run is a separate child: os.wait4 gives that child's own peak RSS
(ru_maxrss) and the wall time is measured around it. The summary's
total_errors must equal the oracle and the exit code must be the documented
one (0 valid, 2 invalid), or the run is not a measurement. Before each run
MemAvailable must exceed LINTRA_PERF_MIN_AVAILABLE_MIB (default 1536).
"""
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


def run(command, out_dir):
    errors, summary = Path(out_dir) / "errors.jsonl", Path(out_dir) / "summary.json"
    started = time.perf_counter()
    child = subprocess.Popen(command + ["--errors", str(errors), "--summary", str(summary)],
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    _, status, usage = os.wait4(child.pid, 0)
    elapsed = (time.perf_counter() - started) * 1000
    child.returncode = os.waitstatus_to_exitcode(status)
    total = json.loads(summary.read_text())["total_errors"]
    errors.unlink()
    summary.unlink()
    return child.returncode, elapsed, usage.ru_maxrss, total


def main():
    cli, inputs, out = Path(sys.argv[1]).resolve(strict=True), Path(sys.argv[2]).resolve(strict=True), Path(sys.argv[3])
    minimum = int(os.environ.get("LINTRA_PERF_MIN_AVAILABLE_MIB", "1536"))
    common = ["--encoding", "utf8"]
    # The release CLI has no embedded bundle: the same SYNTHETIC schema files
    # the desktop embeds, given as an external bundle.
    embedded = Path(__file__).resolve().parents[3] / "bundles/embedded"
    synthetic = ["--schema-dir", str(embedded / "schemas"), "--reference-data-dir", str(embedded / "reference-data")]
    scenarios = {
        "stress-300k": (["validate", "--flow", "SYNTHETIC", "--schema-version", "v1", "--trace", "T1",
                         "--input", str(inputs / "stress-300k.txt")] + synthetic, 300_000),
        "stress-1m": (["validate", "--flow", "SYNTHETIC", "--schema-version", "v1", "--trace", "T1",
                       "--input", str(inputs / "stress-1m.txt")] + synthetic, 1_000_000),
    }
    for name, expected in [("cad-0", 0), ("cad-1", 1882), ("cad-100", 187_926)]:
        scenarios[name.replace("cad", "cad-shape")] = (
            ["validate-flow", "--flow", "CADSHAPE", "--schema-version", "v1",
             "--schema-dir", str(inputs / "schemas"), "--reference-data-dir", str(inputs / "reference-data")]
            + [arg for trace in CAD for arg in ("--trace-input", f"{trace}={inputs / name / (trace + '.txt')}")],
            expected)
    results = {}
    with tempfile.TemporaryDirectory(prefix="lintra-perf-direct-") as temporary:
        for name, (args, expected) in scenarios.items():
            walls, peaks = [], []
            for repeat in range(REPEATS):
                free = available_mib()
                if free is not None and free < minimum:
                    results[name] = {"status": "SKIPPED_LOW_MEMORY", "at": repeat, "available_mib": free}
                    break
                code, wall, peak, total = run([str(cli)] + args + common, temporary)
                assert code == (0 if expected == 0 else 2), (name, code)
                assert total == expected, (name, total, expected)
                walls.append(round(wall, 3))
                peaks.append(peak)
            else:
                results[name] = {"status": "MEASURED", "expected_diagnostics": expected,
                                 "wall_ms": stats(walls), "max_rss_kib": stats(peaks)}
    version = subprocess.run([str(cli), "--version"], capture_output=True, text=True, check=True).stdout.strip()
    out.write_text(json.dumps({"cli": version, "tmpdir": tempfile.gettempdir(), "scenarios": results}, indent=2) + "\n")
    print("PERF_DIRECT_DONE", flush=True)


if __name__ == "__main__":
    main()
