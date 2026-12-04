#!/usr/bin/env python3
"""U-UI-02 oracle: recomputes the LocalOnly/Full/installer scorecard facts and the
"not colleague-ready" state from the repository, without running the product.
Usage: python3 scorecard_oracle.py <out.json>   (from the repository root)
Exit 1 if any check fails."""
import json, re, subprocess, sys
from pathlib import Path

PRODUCT = "39c1ffa049e413dccdc2e1aac257fd0d0a34a09c"
LOCALONLY = "2edfe80"
V = Path("docs/verification/unified-post-m9")
P906 = V / "T-MIG-P9-06-evidence"
# Same source set as T-MIG-P9-07-evidence/final_diff.py.
SOURCES = ["src", "apps/lintra-desktop/src", "apps/lintra-desktop/src-tauri/src", "apps/lintra-desktop/public",
           "apps/lintra-desktop/index.html", "apps/lintra-desktop/vite.config.ts", "schemas", "bundles", "tests/golden"]
# Words that would mark a historical/CAD operation on the desktop bridge.
CAD_WORDS = re.compile(r"hist|archive|snapshot|approv|namespace|cad|origin|consent|commit")

def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout

def names(a, b, *paths):
    return [p for p in git("diff", "--name-only", a, b, "--", *paths).splitlines() if p]

def load(path):
    return json.loads(Path(path).read_text())

facts, checks = {"head": git("rev-parse", "HEAD").strip()}, {}

# 1. Full scorecard on the final SHA (Linux native) and Full tests of the Windows CI.
card = load(P906 / "linux/native/scorecard.json")
rows = {k: [r["status"] for r in card["rows"][k]] for k in ("contract", "bridge", "native_linux")}
win = load(P906 / "windows-ci/windows-ci-full-tests.json")
facts["full_rows"] = {k: len(v) for k, v in rows.items()}
facts["windows_ci_full_tests"] = f'{win["passed"]}/{win["expected"]}'
checks["full_scorecard_final_sha"] = (card["source_sha"] == PRODUCT and card["worktree_clean"] is True
    and card["linux"] == "PASS" and all(s == "PASS" for v in rows.values() for s in v)
    and win["passed"] == win["expected"] > 0
    and all(all(win[k].values()) for k in ("contract", "bridge")))

# 2. LocalOnly signoff (P9-01, 2edfe80) still describes the product sources.
facts["sources_changed_localonly_to_product"] = names(LOCALONLY, PRODUCT, *SOURCES)
checks["localonly_sources_identical"] = facts["sources_changed_localonly_to_product"] == []

# 3. The qualified installer is the one installed offline in the Windows 11 VM.
receipt = load(P906 / "installer-receipt.json")["installers"][0]
sums = dict(reversed(l.split(None, 1)) for l in (P906 / "SHA256SUMS-artifacts").read_text().splitlines() if l.strip())
vm = (P906 / "win11/records/06-install-rc5.json").read_text()
facts["installer_sha256"] = receipt["sha256"]
checks["installer_digest_consistent"] = (receipt["sha256"] == sums.get("./installer/" + receipt["installer"])
    and receipt["sha256"] in vm and receipt["installer"].endswith("0.1.1-rc.5_x64-setup.exe"))

# 4. Nothing outside documentation changed after the qualified SHA.
after = names(PRODUCT, "HEAD")
facts["non_doc_paths_after_product"] = [p for p in after if not (p.startswith("docs/") or ("/" not in p and p.endswith(".md")))]
checks["product_unchanged_since_final"] = facts["non_doc_paths_after_product"] == []

# 5. The desktop bridge offers no historical/CAD operation yet (handoff starting point).
# Client side: the typed RequestPayloads map; Rust side: every string match arm of the adapter
# (operations and lifecycle states, spread over several modules).
ts = Path("apps/lintra-desktop/src/ipc.ts").read_text()
block = ts[ts.index("type RequestPayloads"):ts.index("type Operation = keyof RequestPayloads")]
client_ops = sorted(set(re.findall(r"^\s+([a-z_]+): \{ schemaVersion: 1", block, re.M)))
arms = set()
for rs in Path("apps/lintra-desktop/src-tauri/src").rglob("*.rs"):
    for line in rs.read_text().splitlines():
        if re.match(r'\s*"[a-z_]+"( \| "[a-z_]+")* *(if [^=]*)?=>', line):
            arms.update(re.findall(r'"([a-z_]+)"', line.split("=>")[0]))
facts["ipc_client_operations"] = client_ops
facts["rust_match_arms"] = sorted(arms)
checks["ipc_has_no_historical_operation"] = (len(client_ops) > 0 and set(client_ops) <= arms
    and not any(CAD_WORDS.search(o) for o in set(client_ops) | arms))

# 6. Not colleague-ready: CAD and release gates open, CAD tasks not started.
status = Path("UNIFIED_IMPLEMENTATION_STATUS.md").read_text()
open_gates = re.search(r"^G-OPS0/1/2, G-SIOC1, G-CADUI0\.\.3, G-PERF e G-REL:\s*\nNOT_VERIFIED\.", status, re.M)
cad = {m[0]: m[1] for m in re.findall(r"^\| (U-CAD-0\d) \|[^|]*\| ([A-Z_]+) \|", status, re.M)}
facts["cad_tasks"] = cad
checks["not_colleague_ready"] = (bool(open_gates) and re.search(r"^G-MIG-9 PASS:", status, re.M) is not None
    and len(cad) == 9 and all(s == "NOT_STARTED" for s in cad.values()))

facts["checks"] = checks
Path(sys.argv[1]).write_text(json.dumps(facts, indent=1) + "\n")
print(json.dumps(checks))
sys.exit(0 if all(checks.values()) else 1)
