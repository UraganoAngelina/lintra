#!/usr/bin/env python3
"""U-OPS-09 oracle: checks from the repository that the real-data checklist
(docs/REAL_DATA_CHECKLIST.md) covers every data surface of the local
inventory, that each question names the evidence to keep, that its links
resolve, that the operator documents point to it, and that no product source
names it or the gate (the checklist never blocks the app, demos or technical
gates; a name search, not a semantic analysis).
Every check also runs on a mutated copy of its input, which must fail.

Usage, from the repository root:
  python3 docs/verification/unified-post-m9/U-OPS-09-evidence/checklist_oracle.py <out.json>
Exit 1 if a check fails or a mutation is not caught."""
import json, re, subprocess, sys
from pathlib import Path

CHECKLIST = Path("docs/REAL_DATA_CHECKLIST.md")
INVENTORY = Path("docs/LOCAL_DATA_INVENTORY.md")
POINTERS = [Path("docs/INTERNAL_USE.md"), INVENTORY]
# Every product source the app or the CLI is built from.
SOURCES = ["src", "apps/lintra-desktop/src", "apps/lintra-desktop/src-tauri/src", "apps/lintra-desktop/index.html"]
# Recognizable references to the checklist or the gate, in any naming style
# (REAL_DATA_CHECKLIST, real_data, real-data, realData, G-REAL, dati reali).
# A name search, not a semantic proof that nothing depends on the checklist.
RUNTIME_WORDS = re.compile(r"REAL_DATA_CHECKLIST|G-REAL|real[_-]?data|dati reali", re.IGNORECASE)


def section(text, title):
    """Lines of the `## title` section, up to the next `## `."""
    lines, inside = [], False
    for line in text.splitlines():
        if line.startswith("## "):
            inside = line[3:].strip() == title
            continue
        if inside:
            lines.append(line)
    return lines


def rows(lines):
    """Cells of the body rows of the first Markdown table in `lines`."""
    table = [l for l in lines if l.startswith("|")]
    return [[c.strip() for c in l.strip("|").split("|")] for l in table[2:]]


def inventory_surfaces(inventory):
    # The retired Slint spool is legacy, kept only for rollback.
    return [r[0] for r in rows(inventory.splitlines()) if "Slint" not in r[0]]


def surfaces_covered(checklist, inventory):
    listed = {r[0]: r for r in rows(section(checklist, "Superfici dei dati"))}
    ids = {r[0] for r in rows(section(checklist, "Le domande"))}
    missing = [s for s in inventory_surfaces(inventory) if s not in listed]
    unknown = [s for s, r in listed.items() for i in re.findall(r"R-\d\d", r[2]) if i not in ids]
    return not missing and not unknown and bool(listed), {"missing": missing, "unknown_ids": unknown}


def questions_complete(checklist):
    questions = rows(section(checklist, "Le domande"))
    bad = [r[0] for r in questions if len(r) != 4 or not all(r) or not re.fullmatch(r"R-\d\d", r[0])]
    ids = [r[0] for r in questions]
    return bool(questions) and not bad and len(ids) == len(set(ids)), {"questions": len(questions), "incomplete": bad}


def links_resolve(checklist, base):
    targets = re.findall(r"\]\(([^)#]+)\)", checklist)
    broken = [t for t in targets if not (base / t).exists()]
    return bool(targets) and not broken, {"links": len(targets), "broken": broken}


def pointed_to(texts):
    missing = [str(p) for p, t in texts.items() if "REAL_DATA_CHECKLIST.md" not in t]
    return not missing, {"missing_pointer": missing}


def never_blocks(source_texts):
    hits = sorted({p for p, t in source_texts.items() if RUNTIME_WORDS.search(t)})
    return not hits, {"sources": len(source_texts), "runtime_references": hits}


def source_texts():
    files = subprocess.run(["git", "ls-files", "--", *SOURCES], capture_output=True, text=True, check=True).stdout.split()
    return {f: Path(f).read_text(errors="replace") for f in files if Path(f).is_file()}


def main():
    checklist, inventory = CHECKLIST.read_text(), INVENTORY.read_text()
    sources = source_texts()
    pointers = {p: p.read_text() for p in POINTERS}
    checks = {
        "surfaces_covered": (lambda: surfaces_covered(checklist, inventory),
            # The inventory gains a surface the checklist does not list.
            lambda: surfaces_covered(checklist,
                inventory.replace("| Backup/copie |", "| Nuova superficie | x | y | z |\n| Backup/copie |", 1))),
        "questions_complete": (lambda: questions_complete(checklist),
            # A question without the evidence to keep.
            lambda: questions_complete(re.sub(r"(\| R-01 \|[^\n]*\| )[^|\n]+( \|)\n", r"\1\2\n", checklist, count=1))),
        "links_resolve": (lambda: links_resolve(checklist, CHECKLIST.parent),
            lambda: links_resolve(checklist + "\n[assente](NON_ESISTE.md)\n", CHECKLIST.parent)),
        "operator_docs_point_to_it": (lambda: pointed_to(pointers),
            lambda: pointed_to({**pointers, POINTERS[0]: pointers[POINTERS[0]].replace("REAL_DATA_CHECKLIST.md", "")})),
        "never_blocks_the_app": (lambda: never_blocks(sources),
            # A React gate on the checklist, with no comment naming it.
            lambda: never_blocks({**sources, "apps/lintra-desktop/src/Mutated.tsx": "if (!realDataChecklistSigned) return;"})),
    }
    out, ok = {"head": subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip(),
               "inventory_surfaces": inventory_surfaces(inventory), "checks": {}}, True
    for name, (real, mutated) in checks.items():
        passed, facts = real()
        caught = not mutated()[0]
        out["checks"][name] = {"pass": passed, "mutation_caught": caught, "facts": facts}
        ok &= passed and caught
    out["all_pass"] = ok
    Path(sys.argv[1]).write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n")
    print(json.dumps({k: (v["pass"], v["mutation_caught"]) for k, v in out["checks"].items()}))
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
