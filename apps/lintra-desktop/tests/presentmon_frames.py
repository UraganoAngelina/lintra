"""T-MIG-P7-08: frame intervals of the WebView2 sessions of windows_capture.ps1 -Perf.

Usage: python3 tests/presentmon_frames.py <presentmon.csv> <receipt.json>
       python3 tests/presentmon_frames.py --self-test

PresentMon (run elevated in the VM with --date_time, outside the harness)
records every present of the processes it watches. For each -Perf session
of the receipt, the rows of the processes that session listed in its memory
samples (the app and its WebView2 processes) are grouped by swap chain; the
one with most presents is the window's. Its intervals (difference of
consecutive CPU start times) are cut by the stages the harness marked: idle,
run, selection, paging. Prints one JSON object; a session with no present is
NO_PRESENTS, never a measurement.
"""
import csv
import json
import math
import sys
from datetime import datetime
from pathlib import Path


def stats(samples):
    values = sorted(samples)
    if not values:
        return {"n": 0}
    rank = lambda p: values[max(1, min(len(values), math.ceil(len(values) * p))) - 1]  # noqa: E731
    return {"n": len(values), "p50_ms": rank(0.5), "p95_ms": rank(0.95), "max_ms": values[-1]}


def local(text):
    """A local timestamp, ISO 8601 from the harness or PresentMon's date time,
    with up to nine fractional digits; the offset is dropped (both are the
    VM's local clock)."""
    text = text.strip().replace("T", " ")
    if "+" in text[19:]:
        text = text[:19 + text[19:].index("+")]
    whole, _, fraction = text.partition(".")
    return datetime.strptime(whole, "%Y-%m-%d %H:%M:%S").timestamp() * 1000 + (float("0." + fraction) * 1000 if fraction else 0)


def frames(csv_path, receipt):
    with open(csv_path, newline="", encoding="utf-8-sig") as handle:
        rows = list(csv.DictReader(handle))
    time_column = next((c for c in ("CPUStartDateTime", "TimeInDateTime") if rows and c in rows[0]), None)
    result = {"rows": len(rows), "time_column": time_column}
    for session in receipt.get("perf", []):
        name = session["name"]
        pids = {str(p["pid"]) for stage in (session.get("memory") or {}).values() for p in stage["processes"]}
        chains = {}
        for row in rows:
            if time_column and row.get("ProcessID") in pids:
                chains.setdefault((row["ProcessID"], row.get("SwapChainAddress", "")), []).append(local(row[time_column]))
        if not chains:
            result[name] = {"status": "NO_PRESENTS", "pids": sorted(pids)}
            continue
        (pid, chain), times = max(chains.items(), key=lambda item: len(item[1]))
        times.sort()
        entry = {"status": "MEASURED", "pid": pid, "swap_chain": chain, "presents": len(times),
                 "swap_chains": {f"{p}/{c}": len(t) for (p, c), t in chains.items()}}
        for stage, (start, end) in session["marks"].items():
            lo, hi = local(start["local"]), local(end["local"])
            inside = [t for t in times if lo <= t <= hi]
            entry[stage] = {"window_ms": round(hi - lo, 1), "presents": len(inside),
                            **stats([round(b - a, 3) for a, b in zip(inside, inside[1:])])}
        result[name] = entry
    return result


def self_test():
    import tempfile
    with tempfile.TemporaryDirectory() as temporary:
        path = Path(temporary) / "p.csv"
        rows = [["Application", "ProcessID", "SwapChainAddress", "CPUStartDateTime"]]
        rows += [["msedgewebview2.exe", "42", "0xA", f"2026-12-01 10:00:00.{i * 16:03d}000000"] for i in range(50)]
        rows += [["msedgewebview2.exe", "42", "0xB", "2026-12-01 10:00:00.500000000"]]
        rows += [["other.exe", "7", "0xC", f"2026-12-01 10:00:00.{i:03d}000000"] for i in range(90)]
        with path.open("w", newline="") as handle:
            csv.writer(handle).writerows(rows)
        mark = lambda ms: {"local": f"2026-12-01T10:00:00.{ms:03d}0000+01:00"}  # noqa: E731
        receipt = {"perf": [
            {"name": "s", "memory": {"idle": {"processes": [{"pid": 42}]}}, "marks": {"run": [mark(0), mark(320)]}},
            {"name": "none", "memory": {"idle": {"processes": [{"pid": 99}]}}, "marks": {}}]}
        got = frames(path, receipt)
        assert got["s"]["swap_chain"] == "0xA" and got["s"]["presents"] == 50, got
        assert got["s"]["run"]["presents"] == 21 and got["s"]["run"]["p50_ms"] == 16.0, got
        assert got["none"]["status"] == "NO_PRESENTS", got
    print("PRESENTMON_FRAMES_SELF_TEST_PASS")


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    receipt = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8-sig"))
    print(json.dumps(frames(sys.argv[1], receipt), indent=2))


if __name__ == "__main__":
    main()
