"""T-MIG-P8-01: the dual CI (Rust core + TypeScript desktop) cannot be lowered.

Reads the two workflow files as text (no YAML dependency on the runner):
- ci.yml (core) and desktop.yml (desktop) run on the same events: push to
  main and to the default branch work/p1-foundations, every pull request, and
  by hand; desktop.yml has no path filter, since the adapter compiles the core
  crate and the embedded bundle;
- each desktop job, Linux and Windows MSVC, keeps every gate: locked frontend
  install, strict TypeScript lint, frontend tests, typed build, Rust fmt, test,
  Clippy with -D warnings and build of the adapter on its target, and the
  native smoke; the Linux job also runs the supply-chain gate of T-MIG-P8-02
  (SBOM and license check, osv.dev advisories) and, since T-MIG-P8-03, builds
  without build-host paths and verifies the executable with the desktop
  policy of xtask;
- since T-MIG-P8-06 both desktop jobs map the target directory to a fixed
  alias (Windows also maps the build-host paths, restates the static CRT of
  .cargo/config.toml that RUSTFLAGS would drop, and links with /Brepro),
  rebuild the executable cleanly with scripts/desktop_reproducible.py and
  upload only its verified output (executable, BUILD.json, SHA256SUMS).
A removed step or event fails this test, which ci.yml runs with the other
script tests.
"""
from pathlib import Path
import re
import unittest

WORKFLOWS = Path(__file__).resolve().parents[2] / ".github" / "workflows"
EVENTS = ("push", "pull_request", "workflow_dispatch")
BRANCHES = ("main", "work/p1-foundations")
TARGETS = {"windows": "x86_64-pc-windows-msvc", "linux": "x86_64-unknown-linux-gnu"}
SUPPLY_CHAIN = ("scripts/supply_chain.py check", "scripts/supply_chain.py advisories")
DESKTOP_ARTIFACT = (
    "--remap-path-prefix=$GITHUB_WORKSPACE=/lintra",
    "cargo xtask verify-artifact --product desktop --target x86_64-unknown-linux-gnu"
    " --artifact apps/lintra-desktop/src-tauri/target/x86_64-unknown-linux-gnu/release/lintra-desktop",
)
REPRODUCIBLE = {
    "linux": (
        "--remap-path-prefix=$GITHUB_WORKSPACE/apps/lintra-desktop/src-tauri/target=/lintra-build",
        "scripts/desktop_reproducible.py --target x86_64-unknown-linux-gnu",
        "path: ${{ runner.temp }}/desktop-linux/",
    ),
    "windows": (
        "--remap-path-prefix=$($env:GITHUB_WORKSPACE)=/lintra",
        "--remap-path-prefix=$target=/lintra-build -C target-feature=+crt-static -C link-arg=/Brepro",
        "scripts/desktop_reproducible.py --target x86_64-pc-windows-msvc",
        "path: ${{ runner.temp }}/desktop-windows/",
    ),
}


def triggers(text):
    """The `on:` block, up to the next top-level key."""
    match = re.search(r"^on:\n(.*?)(?=^\S)", text, re.M | re.S)
    if not match:
        raise AssertionError("no on: block")
    return match.group(1)


def job(text, name):
    """The body of a top-level job, up to the next job or the end."""
    match = re.search(rf"^  {name}:\n(.*?)(?=^  \S|\Z)", text, re.M | re.S)
    if not match:
        raise AssertionError(f"no job {name}")
    return match.group(1)


def gates(body, target):
    """The gate commands a desktop job must still run, missing ones listed."""
    required = [
        "npm ci --ignore-scripts",
        "npm run lint",
        "npm test",
        "npm run build",
        "cargo fmt --manifest-path src-tauri/Cargo.toml -- --check",
        f"cargo test --manifest-path src-tauri/Cargo.toml --locked --release --target {target}",
        f"cargo clippy --manifest-path src-tauri/Cargo.toml --locked --release --all-targets --target {target}",
        f"cargo build --manifest-path src-tauri/Cargo.toml --locked --release --target {target}",
        "tests/native_smoke.py",
    ]
    missing = [command for command in required if command not in body]
    if not re.search(r"cargo clippy [^\n]*-- -D warnings", body):
        missing.append("clippy -D warnings")
    return missing


def check(core, desktop):
    """Problems of the two workflow texts; empty when the dual CI holds."""
    problems = []
    for name, text in (("ci.yml", core), ("desktop.yml", desktop)):
        block = triggers(text)
        problems += [f"{name}: no {event} trigger" for event in EVENTS if not re.search(rf"^  {event}:", block, re.M)]
        push = re.search(r"^  push:\n((?:    .*\n)*)", block, re.M)
        listed = push.group(1) if push else ""
        problems += [f"{name}: push does not cover {branch}" for branch in BRANCHES if branch not in listed]
        if re.search(r"^    (paths|paths-ignore|branches-ignore):", block, re.M):
            problems.append(f"{name}: event filter skips changes")
    for name, target in TARGETS.items():
        body = job(desktop, name)
        problems += [f"desktop.yml {name}: missing {gate}" for gate in gates(body, target)]
        if name == "linux":
            problems += [f"desktop.yml linux: missing {gate}" for gate in SUPPLY_CHAIN + DESKTOP_ARTIFACT if gate not in body]
        problems += [f"desktop.yml {name}: missing {gate}" for gate in REPRODUCIBLE[name] if gate not in body]
        if "continue-on-error: true" in body:
            problems.append(f"desktop.yml {name}: continue-on-error")
    return problems


def ntfs_problems(text):
    """Why the SQLite qualification would not run on NTFS on Windows (T-UR-190)."""
    required = {
        "Windows workdir": "target: x86_64-pc-windows-msvc\n(?: +#.*\n)* +workdir: 'N:.lintra'\n",
        "default directory": r"    defaults:\n      run:\n        working-directory: \$\{\{ matrix\.workdir \|\| github\.workspace \}\}\n",
        "copy before every cargo and python step": r"actions/checkout@(?:(?!cargo |python scripts).)*"
        r"if: runner\.os == 'Windows'\n(?:(?!- ).)*working-directory: \$\{\{ github\.workspace \}\}\n"
        r" +run: \./scripts/ci_ntfs_volume\.ps1 -Source \$env:GITHUB_WORKSPACE -Destination '\$\{\{ matrix\.workdir \}\}'\n",
        "evidence path": r"path: \$\{\{ matrix\.workdir \|\| github\.workspace \}\}/target/sqlite-qualification\.json",
    }
    problems = [name for name, pattern in required.items() if not re.search(pattern, text, re.S if "every" in name else 0)]
    if len(re.findall("working-directory:", text)) != 2 or "continue-on-error" in text:
        problems.append("a step leaves the NTFS copy or tolerates its failure")
    return problems


class CiGateTests(unittest.TestCase):
    def test_sqlite_qualification_runs_on_ntfs(self):
        text = (WORKFLOWS / "sqlite.yml").read_text(encoding="utf-8")
        self.assertEqual(ntfs_problems(text), [])
        copy = text[text.index("      - name: Copy the checkout"):text.index("      - uses: actions/setup-python")]
        for name, changed in {
            "no workdir": text.replace("            workdir: 'N:\\lintra'\n", ""),
            "no default": re.sub(r"    defaults:\n.*\n.*\n", "", text),
            "no copy": text.replace(copy, ""),
            "copy after the tests": text.replace(copy, "").replace("      - name: Measure", copy + "      - name: Measure"),
            "evidence from the workspace": text.replace("path: ${{ matrix.workdir || github.workspace }}/", "path: "),
            "tests in the workspace": text.replace("        run: cargo test", "        working-directory: .\n        run: cargo test"),
        }.items():
            with self.subTest(name):
                self.assertNotEqual(changed, text, "the mutation did not apply")
                self.assertTrue(ntfs_problems(changed))

    def setUp(self):
        self.core = (WORKFLOWS / "ci.yml").read_text(encoding="utf-8")
        self.desktop = (WORKFLOWS / "desktop.yml").read_text(encoding="utf-8")

    def test_current_workflows_keep_the_dual_gate(self):
        self.assertEqual(check(self.core, self.desktop), [])

    def test_each_lowering_is_caught(self):
        lowered = {
            "desktop path filter": (self.core, self.desktop.replace("  pull_request:\n", "  pull_request:\n    paths:\n      - apps/lintra-desktop/**\n", 1)),
            "desktop without pull requests": (self.core, self.desktop.replace("  pull_request:\n", "", 1)),
            "core push only on main": (self.core.replace("branches: [main, work/p1-foundations]", "branches: [main]", 1), self.desktop),
            "windows lint removed": (self.core, self.desktop.replace("npm run lint", "echo skipped", 1)),
            "linux clippy warnings allowed": (self.core, self.desktop[:self.desktop.index("  linux:")]
                                              + self.desktop[self.desktop.index("  linux:"):].replace("-- -D warnings", "", 1)),
            "windows target changed": (self.core, self.desktop.replace("--target x86_64-pc-windows-msvc", "--target x86_64-pc-windows-gnu")),
            "supply-chain advisories removed": (self.core, self.desktop.replace("python3 ../../scripts/supply_chain.py advisories\n", "", 1)),
            "desktop artifact verifier removed": (self.core, self.desktop.replace("cargo xtask verify-artifact --product desktop", "true", 1)),
            "desktop verified with the CLI policy": (self.core, self.desktop.replace("--product desktop", "--product cli", 1)),
            "host paths kept": (self.core, self.desktop.replace("--remap-path-prefix=$GITHUB_WORKSPACE=/lintra ", "", 1)),
            "linux smoke removed": (self.core, self.desktop.replace("xvfb-run -a python3 tests/native_smoke.py", "true", 1)),
            "linux reproducibility gate removed": (self.core, self.desktop.replace("python3 scripts/desktop_reproducible.py", "true", 1)),
            "windows reproducibility gate removed": (self.core, self.desktop.replace("python scripts/desktop_reproducible.py", "echo skipped", 1)),
            "linux target directory not aliased": (self.core, self.desktop.replace(" --remap-path-prefix=$GITHUB_WORKSPACE/apps/lintra-desktop/src-tauri/target=/lintra-build", "", 1)),
            "windows link time kept": (self.core, self.desktop.replace(" -C link-arg=/Brepro", "", 1)),
            "windows CRT linked dynamically": (self.core, self.desktop.replace(" -C target-feature=+crt-static", "", 1)),
            "windows host paths kept": (self.core, self.desktop.replace("--remap-path-prefix=$($env:GITHUB_WORKSPACE)=/lintra ", "", 1)),
            "linux uploads the unverified build": (self.core, self.desktop.replace("path: ${{ runner.temp }}/desktop-linux/", "path: apps/lintra-desktop/src-tauri/target/x86_64-unknown-linux-gnu/release/lintra-desktop", 1)),
            "windows uploads the unverified build": (self.core, self.desktop.replace("path: ${{ runner.temp }}/desktop-windows/", "path: apps/lintra-desktop/src-tauri/target/x86_64-pc-windows-msvc/release/lintra-desktop.exe", 1)),
            "failures tolerated": (self.core, self.desktop.replace("    runs-on: ubuntu-24.04\n", "    runs-on: ubuntu-24.04\n    continue-on-error: true\n", 1)),
        }
        for name, (core, desktop) in lowered.items():
            with self.subTest(name):
                self.assertNotEqual(core + desktop, self.core + self.desktop, "the mutation did not apply")
                self.assertTrue(check(core, desktop), name)


if __name__ == "__main__":
    unittest.main()
