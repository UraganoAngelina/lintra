#!/usr/bin/env python3
"""T-MIG-P9-07: facts behind the "diff final" of G-MIG-9, recomputed from Git.
Usage: python3 final_diff.py <out.json>   (from the repository root)
Exit 1 if a claim of G-MIG-9 does not hold."""
import json, subprocess, sys

BASE, PRODUCT, LOCALONLY = "cb70bee", "39c1ffa", "2edfe80"
SOURCES = ["src", "apps/lintra-desktop/src", "apps/lintra-desktop/src-tauri/src", "apps/lintra-desktop/public",
           "apps/lintra-desktop/index.html", "apps/lintra-desktop/vite.config.ts", "schemas", "bundles", "tests/golden"]

def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout

def names(a, b, *paths):
    # --no-renames: a rename also lists the path it removes (T-UR-228).
    return [line for line in git("diff", "--name-only", "--no-renames", a, b, "--", *paths).splitlines() if line]

head = git("rev-parse", "HEAD").strip()
after_product = names(PRODUCT, "HEAD")
facts = {
    "head": head,
    "commits_base_to_product": int(git("rev-list", "--count", f"{BASE}..{PRODUCT}")),
    "golden_changed_since_base": names(BASE, PRODUCT, "tests/golden"),
    "core_src_files_changed_since_base": names(BASE, PRODUCT, "src"),
    "core_src_commits_since_base": git("log", "--format=%h %s", f"{BASE}..{PRODUCT}", "--", "src").splitlines(),
    "core_tests_changed_since_base": names(BASE, PRODUCT, "tests"),
    "desktop_files_added_since_base": len(names(BASE, PRODUCT, "apps")),
    "product_sources_changed_localonly_to_product": names(LOCALONLY, PRODUCT, *SOURCES),
    "paths_after_product_sha": after_product,
}
not_docs = [p for p in after_product if not (p.startswith("docs/") or ("/" not in p and p.endswith(".md")))]
checks = {
    "golden_unchanged": facts["golden_changed_since_base"] == [],
    "localonly_sources_identical": facts["product_sources_changed_localonly_to_product"] == [],
    "only_docs_after_product": not_docs == [],
}
facts["checks"] = checks
facts["non_doc_paths_after_product"] = not_docs
open(sys.argv[1], "w").write(json.dumps(facts, indent=1) + "\n")
print(json.dumps(checks))
sys.exit(0 if all(checks.values()) else 1)
