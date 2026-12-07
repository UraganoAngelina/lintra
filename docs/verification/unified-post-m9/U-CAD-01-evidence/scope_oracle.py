#!/usr/bin/env python3
"""U-CAD-01 oracle: checks the facts behind the historical Tauri scope.
Usage: python3 scope_oracle.py <out.json>   (from the repository root)
The compile-and-run part is run_probe.sh, whose output scope-probe.json this
script reads; regenerate it when the core changes. Exit 1 if any check fails."""
import json, re, sys
from pathlib import Path

E = Path("docs/verification/unified-post-m9/U-CAD-01-evidence")
APP = Path("apps/lintra-desktop/src-tauri")
facts, checks = {}, {}

def line(path, n):
    lines = Path(path).read_text().splitlines()
    return lines[n - 1] if 0 < n <= len(lines) else ""

# 1. The probe (compiled with the desktop feature set) found the scope as documented.
probe = json.loads((E / "scope-probe.json").read_text())
arch = probe["archive"]
facts["probe"] = {k: probe[k] for k in ("embedded_bundle", "schemas_operational")}
checks["probe_scope"] = (probe["format"] == "lintra.u-cad-01.scope-probe.v1"
    and probe["features"] == "default-features=false, embedded-bundle"
    and all(e["historical_producer"] == "none" for e in probe["embedded_bundle"])
    and {"schema": "CAD/2024-06.runtime-candidate.1", "historical_producer": "snapshot"} in probe["schemas_operational"]
    and arch["create"] and arch["open_after_create"] and arch["open_missing_is_error"]
    and len(arch["empty_namespace_reads"]) == 6 and set(arch["empty_namespace_reads"].values()) == {"ok"}
    and "HistoricalValidationPreview: Send" in probe["send_sync_asserted"]
    and probe["preview_branch_calls"] == ["state", "cancel", "approve_reviewed", "resolve_outcome"])

# 2. The probe's feature set is the one the desktop adapter really uses.
cargo = (APP / "Cargo.toml").read_text()
dep = re.search(r'^lintra = \{[^}]*\}', cargo, re.M)
facts["desktop_lintra_dependency"] = dep.group(0) if dep else None
checks["desktop_feature_set"] = bool(dep) and 'default-features = false' in dep.group(0) and 'features = ["embedded-bundle"]' in dep.group(0)

# 3. Tauri permissions today: one command, one permission, no plugin.
caps = [json.loads(p.read_text()) for p in sorted((APP / "capabilities").glob("*.json"))]
facts["capabilities"] = caps
checks["tauri_permissions_minimal"] = (len(caps) == 1 and caps[0]["permissions"] == ["allow-lintra-ipc"]
    and caps[0]["windows"] == ["main"] and caps[0].get("local") is True
    and 'commands(&["lintra_ipc"])' in (APP / "build.rs").read_text()
    and "tauri-plugin" not in cargo)

# 4. Baseline before U-CAD-02: the adapter touches no historical or persistence API yet.
used = sorted({m for p in (APP / "src").rglob("*.rs") for m in re.findall(
    r"\b(Historical\w+|SQLitePersistenceAdapter|FilePersistenceKeyProvider|PersistentContextRepository|MissingTraceProceedConsent)\b",
    p.read_text())})
facts["historical_symbols_in_adapter"] = used
checks["adapter_has_no_historical_code"] = used == []

# 5. Every file:line the dossier cites still names the symbol it claims.
CITES = [
    ("src/application/snapshot_validation.rs", 8, "pub struct HistoricalSnapshotValidationRequest"),
    ("src/application/snapshot_validation.rs", 28, "pub fn validate_snapshot("),
    ("src/application/historical_validation.rs", 89, "Only a successful audit can construct Preview"),
    ("src/application/historical_validation.rs", 119, "pub fn confirmation("),
    ("src/application/historical_validation.rs", 140, "pub fn review("),
    ("src/application/historical_validation.rs", 152, "pub fn approve_reviewed("),
    ("src/application/historical_validation.rs", 170, "pub fn history_origins("),
    ("src/application/historical_validation.rs", 179, "pub fn state("),
    ("src/application/historical_validation.rs", 182, "pub fn cancel("),
    ("src/application/historical_validation.rs", 201, "pub fn resolve_outcome("),
    ("src/application/historical_validation.rs", 214, "pub fn new("),
    ("src/application/session.rs", 1151, "ApprovalPhase::Approved(receipt) => return Ok(receipt.clone())"),
    ("src/application/session.rs", 1153, "ApprovalPhase::Uncertain =>"),
    ("src/application/session.rs", 1201, "CommitResolution::NotPublished => self.phase = ApprovalPhase::Validated"),
    ("src/persistence/mod.rs", 354, "fn resolve_commit("),
    ("src/cli/historical.rs", 361, "let already_committed = preview.state() == Some(SessionState::ApprovedImmutable)"),
    ("src/cli/historical.rs", 370, "if !args.review || already_committed"),
    ("src/cli/historical.rs", 426, "preview.resolve_outcome()"),
    ("docs/HISTORICAL_CLI.md", 78, "already_committed=true"),
    ("tests/cad_progressives.rs", 896, "fn exact_old_quarter_retry_after_later_updates_does_not_publish_again("),
    ("tests/history_existence.rs", 696, "fn report_abort_cas_and_repeat_approval_preserve_the_exact_unit("),
    ("tests/session_approval.rs", 591, "fn storage_failure_and_ambiguous_commit_require_explicit_read_only_resolution("),
    ("src/application/history_existence.rs", 51, "pub fn from_document("),
    ("src/domain/persistence/consent.rs", 26, "pub fn new("),
    ("src/schema/registry.rs", 115, "pub fn resolve_historical_snapshot("),
    ("src/persistence/key_file.rs", 70, "pub fn load("),
    ("src/persistence/sqlite/mod.rs", 136, "pub fn create("),
    ("src/persistence/sqlite/mod.rs", 186, "pub fn open("),
    ("src/persistence/sqlite/mod.rs", 327, "pub fn protector("),
    ("src/persistence/mod.rs", 303, "pub trait PersistentContextRepository"),
    ("src/cli/historical.rs", 288, "!audit.completed"),
    ("apps/lintra-desktop/src-tauri/src/jobs.rs", 190, "decisions: &mpsc::Receiver<bool>"),
    ("apps/lintra-desktop/src-tauri/src/jobs.rs", 480, "DatasetPreparationPolicy::ContinueWithAvailableEvidence"),
    ("apps/lintra-desktop/src-tauri/src/native_picker.rs", 7, "pub(crate) fn choose("),
    ("apps/lintra-desktop/src-tauri/src/native_picker.rs", 53, "pub(crate) fn save("),
    ("apps/lintra-desktop/src-tauri/src/native_picker.rs", 101, "pub(crate) fn confirm("),
]
facts["bad_citations"] = [f"{f}:{n}" for f, n, needle in CITES if needle not in line(f, n)]
dossier = Path("docs/verification/unified-post-m9/U-CAD-01.md").read_text()
facts["uncited"] = [f"{f}:{n}" for f, n, _ in CITES if f"{Path(f).name}:{n}" not in dossier and f"{f}:{n}" not in dossier]
checks["citations"] = facts["bad_citations"] == [] and facts["uncited"] == []

facts["checks"] = checks
Path(sys.argv[1]).write_text(json.dumps(facts, indent=1) + "\n")
print(json.dumps(checks))
sys.exit(0 if all(checks.values()) else 1)
