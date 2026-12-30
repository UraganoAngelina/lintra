#!/usr/bin/env python3
"""U-UI-02 oracle: recomputes the LocalOnly/Full/installer scorecard facts and the
"not colleague-ready" state from the repository, without running the product.
Usage: python3 scorecard_oracle.py <out.json>   (from the repository root)
Exit 1 if any check fails."""
import json, re, subprocess, sys
from pathlib import Path

from full_rows import full_rows_pass, inventory, windows_attributed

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
    # --no-renames: a rename also lists the path it removes (T-UR-228).
    return [p for p in git("diff", "--name-only", "--no-renames", a, b, "--", *paths).splitlines() if p]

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
    and card["linux"] == "PASS" and full_rows_pass(card, win, inventory(
        git("show", f"{PRODUCT}:docs/migration/ipc-v1/full-cases.json"),
        git("show", f"{PRODUCT}:apps/lintra-desktop/tests/full_scorecard.py")))
    and windows_attributed(win, PRODUCT, load(V / "T-MIG-P9-07-evidence/final-ci-runs.json"), P906 / "windows-ci"))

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

# 7. CAD handoff map (R1 of the Codex review): every file:line the dossier cites names the
# symbol it claims, the CAD preview row starts from validate_snapshot, and the CLI stays audit-only.
CITES = [
    ("src/application/snapshot_validation.rs", 8, "pub struct HistoricalSnapshotValidationRequest"),
    ("src/application/snapshot_validation.rs", 10, "pub proceed_consent: Option<MissingTraceProceedConsent>"),
    ("src/application/snapshot_validation.rs", 11, "pub origins: Vec<HistoricalOriginAttestation>"),
    ("src/application/snapshot_validation.rs", 28, "pub fn validate_snapshot("),
    ("src/application/snapshot_validation.rs", 53, ".resolve_historical_snapshot("),
    ("src/application/historical_validation.rs", 119, "pub fn confirmation("),
    ("src/application/historical_validation.rs", 140, "pub fn review("),
    ("src/application/historical_validation.rs", 152, "pub fn approve_reviewed("),
    ("src/application/historical_validation.rs", 170, "pub fn history_origins("),
    ("src/application/historical_validation.rs", 225, "pub fn validate("),
    ("src/application/historical_validation.rs", 241, "pub fn validate_text("),
    ("src/application/historical_validation.rs", 288, ".resolve_historical_validation("),
    ("src/schema/historical.rs", 167, "policy.snapshot.is_some()"),
    ("src/cli/historical.rs", 85, "fn initialize("),
    ("src/cli/historical.rs", 98, "fn check("),
    ("src/cli/historical.rs", 276, "service.validate_text("),
    ("src/cli/historical.rs", 432, "fn report_approval("),
    ("tests/cad_history_runtime.rs", 272, ".validate_snapshot("),
    ("tests/cad_history_runtime.rs", 287, "fn approve("),
    ("tests/history_existence.rs", 211, ".validate_snapshot("),
    ("src/application/history_existence.rs", 29, "pub struct HistoricalOriginAttestation"),
    ("src/application/history_existence.rs", 51, "pub fn from_document("),
    ("src/domain/persistence/consent.rs", 10, "pub struct MissingTraceProceedConsent"),
    ("src/application/session.rs", 520, "pub fn absent_traces("),
    ("src/application/session.rs", 530, "pub fn with_proceed_consent("),
    ("src/persistence/key_file.rs", 70, "pub fn load("),
    ("src/persistence/sqlite/mod.rs", 186, "pub fn open("),
    ("src/application/history_audit.rs", 132, "pub struct HistoricalAuditService"),
    ("src/persistence/mod.rs", 303, "pub trait PersistentContextRepository"),
]
bad_cites = [f"{f}:{n}" for f, n, needle in CITES
             if needle not in (Path(f).read_text().splitlines()[n - 1:n] or [""])[0]]
dossier = (V / "U-UI-02.md").read_text()
preview_row = next((l for l in dossier.splitlines() if l.startswith("| Preview snapshot CAD |")), "")
# git grep exits 1 when nothing matches, which is the expected case here.
found = subprocess.run(["git", "grep", "-n", r"\.validate_snapshot(", "--", "src", "apps"],
                       capture_output=True, text=True)
assert found.returncode in (0, 1), found.stderr
producers = [l for l in found.stdout.splitlines()
             if not l.startswith("src/application/snapshot_validation.rs")]
cli = Path("src/cli/historical.rs").read_text()
facts["cad_bad_citations"] = bad_cites
facts["validate_snapshot_production_callers"] = producers
checks["cad_handoff_map"] = (bad_cites == [] and "validate_snapshot" in preview_row
    and "validate_text`" not in preview_row.split("|")[2]
    and producers == [] and "validate_snapshot" not in cli and "validate_text(" in cli)

facts["checks"] = checks
Path(sys.argv[1]).write_text(json.dumps(facts, indent=1) + "\n")
print(json.dumps(checks))
sys.exit(0 if all(checks.values()) else 1)
