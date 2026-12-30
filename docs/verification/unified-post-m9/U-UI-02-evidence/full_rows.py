"""The Full rows the U-UI-02 oracle requires (T-UR-225): the ratified inventory, not just the rows supplied."""
import ast
import hashlib
import json

# Full scenarios of native_capture.py ("full-,results-full-") and the XLSX comparison, as qualified by T-MIG-P9-06.
NATIVE_LINUX = [
    "results-full-1366x768", "results-full-detail-context-workarea", "results-full-export-1366x768",
    "full-selection-1366x768", "full-selection-640x480", "full-parameter-blocked-1366x768",
    "full-prepare-refused-1366x768", "full-run-completed-1366x768", "full-monitor-pass1-1366x768",
    "full-monitor-later-1366x768", "full-run-cancelled-1366x768", "full-run-invalid-1366x768", "full_xlsx_equals_cli",
]

# The two MSVC jobs that run the Full tests.
WINDOWS_JOBS = ("Verify (x86_64-pc-windows-msvc)", "Windows desktop build (not Windows 11 qualification)")


def inventory(cases, scorecard):
    """Row ids from the text of full-cases.json and of full_scorecard.py (its FULL list)."""
    full = next(node.value for node in ast.parse(scorecard).body
                if isinstance(node, ast.Assign) and node.targets[0].id == "FULL")
    return {"contract": [case["id"] for case in json.loads(cases)["cases"]],
            "bridge": ast.literal_eval(full), "native_linux": NATIVE_LINUX}


def full_rows_pass(card, win, expected):
    """Every expected row once and PASS on Linux; the same contract and bridge cases, all ok, on MSVC."""
    windows = {k: dict.fromkeys(expected[k], True) for k in ("contract", "bridge")}
    total = sum(map(len, windows.values()))
    return (all(sorted((r["id"], r["status"]) for r in card["rows"].get(k, [])) == sorted((i, "PASS") for i in ids)
                for k, ids in expected.items())
            and all(win.get(k) == v for k, v in windows.items())
            and win["passed"] == win["expected"] == total)


def windows_attributed(win, revision, runs, logs):
    """T-UR-227: the Windows results come from the two successful jobs of `revision`, read from the archived logs."""
    expected = [(job["name"], str(run["run"]), revision) for run in runs for job in run["jobs"]
                if job["name"] in WINDOWS_JOBS and run["head_sha"] == revision
                and run["conclusion"] == job["conclusion"] == "success"]
    found = [(job["job"], job["run"], job["revision"]) for job in win.get("jobs", [])]
    return (len(expected) == len(WINDOWS_JOBS) and sorted(found, key=str) == sorted(expected)
            and all(hashlib.sha256((logs / job["log"]).read_bytes()).hexdigest() == job["sha256"] for job in win["jobs"]))
