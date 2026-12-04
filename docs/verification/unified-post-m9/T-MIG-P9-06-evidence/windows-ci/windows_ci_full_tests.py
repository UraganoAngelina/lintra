#!/usr/bin/env python3
"""T-MIG-P9-06: Full contract cases and desktop Full bridge tests reported ok
in the Windows MSVC CI job logs of the final SHA (as T-MIG-P9-08 did for 2edfe80).
Usage: windows_ci_full_tests.py <repo root> <out.json> <job log>...
The case list and names come from full_scorecard.py and full-cases.json, so a
renamed or missing test is a FAIL. Exit 0 only when every row is ok."""
import gzip, importlib.util, json, re, sys
from pathlib import Path

root, out, logs = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3:]
spec = importlib.util.spec_from_file_location("sc", root / "apps/lintra-desktop/tests/full_scorecard.py")
sc = importlib.util.module_from_spec(spec); spec.loader.exec_module(sc)
ok = set()
for log in logs:
    raw = Path(log).read_bytes()
    text = (gzip.decompress(raw) if log.endswith(".gz") else raw).decode("utf-8", "replace")
    # gh log lines carry "<job>\t<step>\t<timestamp> " before libtest's own line.
    ok |= {m.group(1) for m in re.finditer(r"test (\S+) \.\.\. ok\r?$", text, re.M)}
cases = json.loads((root / "docs/migration/ipc-v1/full-cases.json").read_text())["cases"]
contract = {c["id"]: any(t.endswith(sc.WINDOWS_COUNTERPART.get(c["id"], c["test"])) for t in ok) for c in cases}
bridge = {name: any(t.endswith(name) for t in ok) for name in sc.FULL}
result = {"contract": contract, "bridge": bridge,
          "passed": sum(contract.values()) + sum(bridge.values()), "expected": len(contract) + len(bridge)}
out.write_text(json.dumps(result, indent=1) + "\n")
print(result["passed"], "/", result["expected"])
sys.exit(0 if result["passed"] == result["expected"] else 1)
