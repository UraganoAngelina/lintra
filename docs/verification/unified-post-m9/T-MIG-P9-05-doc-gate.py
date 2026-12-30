"""QG-8 gate of T-MIG-P9-05: every document that still names Slint is classified.

Usage: python3 T-MIG-P9-05-doc-gate.py <base-commit>   (run from the repository root)

Checks, each fatal:
1. every tracked Markdown or JSON file that mentions Slint or a removed path (outside the
   excluded historical trees) has a classification below, and every classified
   file exists;
2. every relative Markdown link on a line added or changed since <base> resolves
   (links already present at <base> are not this task's: T-P18-04 rule);
3. the files changed since <base> are documentation only: Markdown under docs/,
   Markdown at the repository root, the two named READMEs, plus this script
   and its JSON. Other Markdown can be a runtime input (public/fonts/OFL.md is
   imported by main.tsx; schema and bundle READMEs ship), so it is refused;
4. no changed file links to a path removed in T-MIG-P9-04.
Writes T-MIG-P9-05-doc-inventory.json next to this script.
"""
import json
from pathlib import Path
import re
import subprocess
import sys

PATTERN = r"slint|lintra-ui|ui-package|ui_packaging|ui-prototype"
# Whole trees of records that are history by construction (dossiers, received
# kit sources, task prompts, design reports, proposals, preflight).
EXCLUDED = [
    "docs/verification", "docs/unified-post-m9/history", "docs/unified-post-m9/FONTI",
    "docs/unified-post-m9/PROMPT_ATOMICI", "graphify-out", "apps/lintra-desktop/graphify-out",
    ".agents", ".codex", ".claude", "TASK_PROMPTS", "docs/ui-design-documentation",
    "docs/proposals", "docs/migration/SLINT_TO_TAURI2_PREFLIGHT_REPORT.md",
]
REMOVED = ("ui/", "spikes/ui-prototype", "scripts/ui_package.py",
           ".github/workflows/ui-package.yml", ".github/workflows/ui-results.yml",
           ".github/workflows/ui-spike.yml")

UPDATED = "UPDATED in T-MIG-P9-05"
CLASSES = {
    # Architecture, design, plan and ADR (task title).
    "docs/ARCHITECTURE.md": (UPDATED, "header delta, §39D state, §39 decision marked historical"),
    "docs/DETAILED_DESIGN.md": (UPDATED, "header delta, Milestone J, Addendum B state"),
    "docs/MASTER_IMPLEMENTATION_PLAN.md": (UPDATED, "header, N-24 row, P16 marked historical; DEC/CNF/RSK rows of the original plan are its closed history"),
    "docs/adr/ADR-MIG-001.md": (UPDATED, "outcome section: parity, Full signoff, rollback, cutover, removal"),
    "docs/adr/ADR-MIG-002.md": (UPDATED, "Slint row and G-MIG-1/8 note"),
    "docs/unified-post-m9/MIGRATION_DECISIONS_CURRENT.md": (UPDATED, "residuals of DEC-MIG-01/02 and CNF-MIG-01/02"),
    "docs/CONFLICT_RESOLUTION_MATRIX.md": (UPDATED, "CNF-03 superseded by ADR-MIG-001"),
    # Status.
    "IMPLEMENTATION_STATUS.md": (UPDATED, "documents-to-update section empty for the migration; the rest is the original 140-task log"),
    "MIGRATION_IMPLEMENTATION_STATUS.md": (UPDATED, "dated pointer"),
    "UNIFIED_IMPLEMENTATION_STATUS.md": ("STATUS_AT_CLOSURE", "authoritative register, updated by the closure commit after review"),
    # Current operational documents.
    "README.md": (UPDATED, "structure, workspace guard, key bundle sentence"),
    "docs/INTERNAL_USE.md": (UPDATED, "current GUI and surfaces table"),
    "docs/LOCAL_DATA_INVENTORY.md": (UPDATED, "dated note: Slint rows describe the retired product"),
    "docs/PORTABLE_KEY_BUNDLE.md": (UPDATED, "historical banner; key contract still valid"),
    "docs/MANUAL_DATA_MANAGEMENT.md": (UPDATED, "CLI paths only; Slint retired"),
    "docs/EXPORT_DESTINATIONS.md": (UPDATED, "Slint paragraph marked historical"),
    "docs/KEY_CUSTODY_RECOVERY.md": (UPDATED, "Slint guide marked historical"),
    "docs/PERSISTENCE_OPERATIONS.md": (UPDATED, "Slint retired after cutover"),
    "docs/REPORT_FORMATS.md": (UPDATED, "desktop app exports through Rust writers"),
    "docs/DEPENDENCIES.md": (UPDATED, "dependency removal recorded; earlier Slint entries are dated history"),
    "docs/migration/TAURI_PROCESS_OWNERSHIP.md": (UPDATED, "P2 design note, Slint references historical"),
    "docs/unified-post-m9/MIGRATION_BRIDGE.md": (UPDATED, "Slint retired after cutover"),
    "docs/unified-post-m9/MIGRATION_SCOPE_PARITY.md": (UPDATED, "dated note; matrix kept as used by the P9-01 scorecard"),
    "apps/lintra-desktop/README.md": (UPDATED, "reference GUI, notices, font origin"),
    "spikes/tauri-runtime/README.md": (UPDATED, "icon geometry and fonts origin"),
    "docs/RUNBOOK_RELEASE.md": ("UPDATED in T-MIG-P9-04", "section «Slint archiviato»; rollback sections kept for the archived release"),
    "apps/lintra-desktop/assets-provenance.json": ("UPDATED in T-MIG-P9-04", "archived_source entries point to the tag"),
    # Unchanged, with the reason.
    "AGENTS.md": ("HISTORICAL", "governance and ratification log; the current GUI rule (line «GUI React + TypeScript strict + Tauri 2») is already correct"),
    "docs/adr/ADR-MIG-003.md": (UPDATED, "status line with the WebView security evidence; the Slint sentence (old tests never count as WebView evidence) is still true"),
    "docs/unified-post-m9/MASTER_PLAN_UNIFICATO.md": ("RULE_SATISFIED", "authoritative master; its Slint rules (keep until cutover and rollback) were met, not changed"),
    "docs/unified-post-m9/MIGRATION_RECONCILIATION_2026-11-11.md": ("HISTORICAL", "dated reconciliation"),
    "docs/unified-post-m9/PROMPT_ZERO_AGENT.md": ("RECEIVED_SOURCE", "hash-pinned in SOURCE_MANIFEST.json"),
    "docs/unified-post-m9/RATIFICATION_2026-11-10.md": ("HISTORICAL", "ratification record"),
    "docs/unified-post-m9/SOURCE_MANIFEST.json": ("RECEIVED_SOURCE", "manifest of received sources"),
    "docs/unified-post-m9/DEPENDENCY_GRAPH.json": ("RECEIVED_SOURCE", "task graph; the P9-04 title names Slint"),
    "docs/migration/ipc-v1/DETAIL.md": ("CONTRACT_CONTEXT", "IPC v1 contract; comparison with the old UI"),
    "docs/migration/ipc-v1/EXPORT.md": ("CONTRACT_CONTEXT", "IPC v1 contract; comparison with the old UI"),
    "docs/migration/ipc-v1/FULL.md": ("CONTRACT_CONTEXT", "IPC v1 contract; comparison with the old UI"),
    "docs/migration/ipc-v1/PAGING.md": ("CONTRACT_CONTEXT", "IPC v1 contract; comparison with the old UI"),
    "docs/normative/DECISIONS.md": ("HISTORICAL", "dated normative decision on the first private distribution"),
    "docs/SIOC_CROSS_RUN.md": ("HISTORICAL", "says the profile was not added to the Slint UI; still true"),
    "docs/releases/0.1.1-rc.2.md": ("HISTORICAL", "release notes"),
    "docs/bootstrap/FIRST_TASK_T-P1-01_PROMPT.md": ("HISTORICAL", "bootstrap record"),
    "docs/bootstrap/T-P1-01.md": ("HISTORICAL", "bootstrap record"),
    "docs/bootstrap/VERIFICATION.md": ("HISTORICAL", "bootstrap record"),
    "LINTRA_POST_M9_ENGINEERING_ROADMAP.md": ("HISTORICAL", "dated roadmap"),
    "LINTRA_RETROSPECTIVE_AUDIT_REPORT.md": ("HISTORICAL", "dated audit"),
    "MASTER_AGENT_PROMPT.md": ("HISTORICAL", "versioned copy of the kit master prompt"),
    "TASK_DEPENDENCY_MAP.md": ("HISTORICAL", "original 140-task map"),
    "schemas/cad/components/2024-06.namespace.1/MISSING_TRACES.md": ("HISTORICAL", "dated schema note"),
    ".hallmark/preflight.json": ("TOOL_METADATA", "design-tool preflight targets of the old UI"),
    ".impeccable/design.json": ("TOOL_METADATA", "design-tool source pointer of the old UI"),
}
# Markdown outside docs/ and the root that is documentation, not a product input
# (neither is referenced by tauri.conf.json, vite.config or index.html).
DOC_READMES = {"apps/lintra-desktop/README.md", "spikes/tauri-runtime/README.md"}


def is_documentation(path):
    """Review R2: only these Markdown paths count as documentation."""
    return path.endswith(".md") and (path.startswith("docs/") or "/" not in path
                                     or path in DOC_READMES)


SELF = {"docs/verification/unified-post-m9/T-MIG-P9-05-doc-gate.py",
        "docs/verification/unified-post-m9/T-MIG-P9-05-doc-inventory.json"}


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout


def mentioning():
    spec = [f":!{path}" for path in EXCLUDED]
    # Documents only: Markdown and JSON. Code comments are product files (T-MIG-P9-08 rule).
    out = subprocess.run(["git", "grep", "-l", "-i", "-I", "-E", PATTERN, "--", "*.md", "*.json", *spec],
                         capture_output=True, text=True)
    if out.returncode not in (0, 1):
        raise RuntimeError(out.stderr)
    return set(out.stdout.split())


def links(path, base):
    if path in SELF:
        return
    added = subprocess.run(["git", "diff", "-U0", base, "--", path], check=True,
                           capture_output=True, text=True).stdout
    if not added:  # untracked new file: all of it is new
        added = "\n".join("+" + line for line in Path(path).read_text(encoding="utf-8").splitlines())
    text = "\n".join(line[1:] for line in added.splitlines()
                     if line.startswith("+") and not line.startswith("+++"))
    for target in re.findall(r"\]\(([^)\s]+)\)", text):
        if re.match(r"[a-z]+:", target) or target.startswith("#"):
            continue
        yield target.split("#")[0]


def main(base):
    found = mentioning()
    problems = []
    problems += [f"unclassified: {path}" for path in sorted(found - set(CLASSES))]
    problems += [f"classified file missing: {path}" for path in sorted(CLASSES) if not Path(path).exists()]
    # --no-renames: a rename also lists the path it removes (T-UR-228).
    changed = [line for line in git("diff", "--name-only", "--no-renames", base, "--").split() if line]
    untracked = [line for line in git("ls-files", "--others", "--exclude-standard").split()
                 if line in SELF]
    changed_all = sorted(set(changed) | set(untracked))
    for path in changed_all:
        if not (is_documentation(path) or path in SELF):
            problems.append(f"non-documentation change: {path}")
    broken = []
    for path in changed_all:
        if not path.endswith(".md") or not Path(path).exists():
            continue
        for target in links(path, base):
            resolved = (Path(path).parent / target).resolve()
            relative = resolved.relative_to(Path.cwd().resolve()).as_posix() if resolved.is_relative_to(Path.cwd().resolve()) else str(resolved)
            if not resolved.exists():
                broken.append(f"{path} -> {target}")
            elif relative.startswith(REMOVED):
                broken.append(f"{path} -> removed path {target}")
    problems += [f"broken link: {item}" for item in broken]
    updated_here = sorted(path for path, (kind, _) in CLASSES.items() if kind == UPDATED)
    not_changed = [path for path in updated_here if path not in changed_all]
    problems += [f"classified as updated but unchanged: {path}" for path in not_changed]
    report = {
        "task": "T-MIG-P9-05",
        "base": git("rev-parse", base).strip(),
        "pattern": PATTERN,
        "excluded_historical_trees": EXCLUDED,
        "documents_mentioning": len(found),
        "classification": {path: {"class": CLASSES.get(path, ("UNCLASSIFIED", ""))[0], "note": CLASSES.get(path, ("", ""))[1]}
                           for path in sorted(found)},
        "changed_paths": changed_all,
        "links_checked_in_changed_markdown": sum(1 for p in changed_all if p.endswith(".md") and Path(p).exists() for _ in links(p, base)),
        "documents_to_update": [],
        "problems": problems,
        "result": "PASS" if not problems else "FAIL",
    }
    if problems:
        report["documents_to_update"] = sorted({item.split(": ", 1)[1].split(" ->")[0] for item in problems})
    output = Path(__file__).with_name("T-MIG-P9-05-doc-inventory.json")
    output.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(report["result"], f"{len(found)} documents classified, {len(changed_all)} changed, {len(problems)} problems")
    for problem in problems:
        print(" ", problem)
    return 0 if not problems else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "integration"))
