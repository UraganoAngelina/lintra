#!/usr/bin/env python3
"""T-MIG-P9-06: Full contract cases and desktop Full bridge tests reported ok
in the Windows MSVC CI job logs of the final SHA (as T-MIG-P9-08 did for 2edfe80).
Usage: windows_ci_full_tests.py <repo root> <revision> <out.json> <job log>...
The case list and names come from full_scorecard.py and full-cases.json, so a
renamed or missing test is a FAIL. Each log is attributed to its job, run and
revision from its own lines (T-UR-227). Exit 0 only when every row is ok and the
logs are the two jobs below, once each, on <revision>."""
import gzip, hashlib, importlib.util, json, re, sys
from pathlib import Path

JOBS = ["Verify (x86_64-pc-windows-msvc)", "Windows desktop build (not Windows 11 qualification)"]

root, revision, out, logs = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3]), sys.argv[4:]
spec = importlib.util.spec_from_file_location("sc", root / "apps/lintra-desktop/tests/full_scorecard.py")
sc = importlib.util.module_from_spec(spec); spec.loader.exec_module(sc)
ok, jobs = set(), []

def only(pattern, text):
    """The single value the log gives for `pattern`, or None when it has none or more than one."""
    found = set(re.findall(pattern, text, re.M))
    return found.pop() if len(found) == 1 else None

for log in logs:
    raw = Path(log).read_bytes()
    text = (gzip.decompress(raw) if log.endswith(".gz") else raw).decode("utf-8", "replace")
    # gh log lines carry "<job>\t<step>\t<timestamp> " before libtest's own line.
    jobs.append({"job": only(r"^([^\t\n]+)\t", text), "run": only(r"/actions/runs/(\d+)", text),
                 # What actions/checkout prints for `git log -1 --format=%H`.
                 "revision": only(r"^[^\t\n]+\t[^\t\n]+\t\S+ ([0-9a-f]{40})\r?$", text),
                 "log": Path(log).name, "sha256": hashlib.sha256(raw).hexdigest()})
    ok |= {m.group(1) for m in re.finditer(r"test (\S+) \.\.\. ok\r?$", text, re.M)}
cases = json.loads((root / "docs/migration/ipc-v1/full-cases.json").read_text())["cases"]
contract = {c["id"]: any(t.endswith(sc.WINDOWS_COUNTERPART.get(c["id"], c["test"])) for t in ok) for c in cases}
bridge = {name: any(t.endswith(name) for t in ok) for name in sc.FULL}
result = {"contract": contract, "bridge": bridge,
          "passed": sum(contract.values()) + sum(bridge.values()), "expected": len(contract) + len(bridge), "jobs": jobs}
out.write_text(json.dumps(result, indent=1) + "\n")
attributed = sorted(str(j["job"]) for j in jobs) == JOBS and all(j["revision"] == revision and j["run"] for j in jobs)
print(result["passed"], "/", result["expected"], "attributed" if attributed else "NOT attributed to the two jobs of " + revision)
sys.exit(0 if attributed and result["passed"] == result["expected"] else 1)
