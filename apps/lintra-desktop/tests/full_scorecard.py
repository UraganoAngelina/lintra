"""T-MIG-P7-09: Full end-to-end scorecard on one source SHA, Linux and Windows.

Rows come from the ratified sources, nothing new is decided here:
- contract: the 18 cases of docs/migration/ipc-v1/full-cases.json (G-MIG-2),
  each run by its exact Rust test name; a case passes only if that test ran
  and reported ok;
- bridge: the desktop Full tests (FULL rows below): plan, prepare, run, cancel
  in each pass, spool release, results/detail/export parity with the service;
- native: the Full scenarios of native_capture.py on the product binary, plus
  full_xlsx_oracle.py (the Full XLSX the app saved = CLI, cell by cell).
Windows rows are read from the evidence of the Windows 11 VM (--windows DIR,
layout in windows()): the same contract and bridge tests built with MSVC, the
Full scenarios of windows_capture.ps1 on WebView2 and the Full XLSX the app
saved there checked against the CLI. The VM must have built the zip of
`git archive` of this very SHA in a fresh root, every build step must have
exited 0 (exit-codes.txt ending in BUILD_DONE), and the captures must come
from the binary of that build. Without --windows the Windows row is PENDING,
never PASS.

Usage: python3 tests/full_scorecard.py <product binary> <lintra CLI> <out dir> [--windows DIR]
       python3 tests/full_scorecard.py --windows-cases   (cases.ps1 for the VM build)
       python3 tests/full_scorecard.py --self-test
"""
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

DESKTOP = Path(__file__).resolve().parents[1]
ROOT = DESKTOP.parents[1]
TARGET = "x86_64-unknown-linux-gnu"
# Desktop Full tests (module path suffix). A renamed or removed test fails the row.
FULL = [
    "configuration::tests::full_preparation_uses_all_required_inputs_and_never_downgrades_to_local_only",
    "configuration::tests::full_bridge_runs_prepared_flow_once_and_matches_direct_service_outcome",
    "jobs::tests::full_worker_matches_direct_service_outcome_summary_and_canonical_jsonl",
    "jobs::tests::full_cancel_in_each_pass_and_input_failure_never_publish_or_complete",
    "jobs::tests::truncated_full_bundle_is_partial_without_published_report",
    "jobs::full_lifecycle::full_progress_is_one_bounded_sample_per_trace_and_pass",
    "jobs::full_lifecycle::full_cancel_through_ipc_in_each_pass_publishes_nothing_and_leaves_nothing",
    "jobs::full_lifecycle::superseded_closed_and_failed_full_runs_release_every_spool",
    "jobs::full_lifecycle::cancel_of_a_newer_run_keeps_the_previous_report_and_publishes_nothing",
    "exports::tests::local_only_and_full_reports_export_canonical_files_through_the_bridge",
    "exports::tests::full_inputs_are_protected_and_overwrite_is_a_separate_native_choice",
    "exports::golden_parity::full_sioc_referential_goldens_match_through_worker_results_detail_and_export",
    "exports::golden_parity::full_cross_trace_detail_matches_the_spool_and_the_captured_schema",
]
NATIVE = "full-,results-full-"
# Contract cases whose ratified test is Unix-only (`#[cfg(unix)]`): on Windows
# the same case runs its declared counterpart in the same file. native_path:
# non-UTF-8 bytes on Unix, an unpaired UTF-16 surrogate on Windows.
WINDOWS_COUNTERPART = {"native_path": "native_non_unicode_parent_path_and_equals_are_preserved"}
# Full scenarios of windows_capture.ps1 (work area or 640x480 on the VM).
WINDOWS_NATIVE = ["full-selection-workarea", "full-run-completed-workarea", "full-monitor-pass1-workarea",
                  "full-run-cancelled-workarea", "full-run-completed-640x480", "full-parameter-blocked-workarea",
                  "full-prepare-refused-workarea", "full-run-invalid-workarea", "full-monitor-later-workarea",
                  "results-full-workarea", "results-full-detail-context-workarea", "results-full-export-workarea"]
# Steps of windows_full_build.ps1 besides the contract cases (contract\<case id>).
WINDOWS_STEPS = ["desktop-fmt", "bridge", "desktop-clippy", "desktop-build", "core-cli-full-clippy"]


def passed(output):
    """Names of the tests libtest reported ok."""
    return {m.group(1) for m in re.finditer(r"^test (\S+) \.\.\. ok$", output, re.M)}


def run(command, cwd, env=None):
    done = subprocess.run(command, cwd=cwd, env={**os.environ, **(env or {})}, capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


def contract(log):
    cases = json.loads((ROOT / "docs/migration/ipc-v1/full-cases.json").read_text())["cases"]
    rows = []
    for case in cases:
        stem = Path(case["source"]).stem
        code, out = run(["cargo", "test", "--locked", "--target", TARGET, "--test", stem, "--", "--exact", case["test"]], ROOT)
        log.write(f"== {case['id']} exit {code}\n{out}\n")
        ok = code == 0 and case["test"] in passed(out)
        rows.append({"id": case["id"], "test": f"{case['source']}::{case['test']}", "status": "PASS" if ok else "FAIL"})
    return rows


def bridge(log):
    code, out = run(["cargo", "test", "--manifest-path", "src-tauri/Cargo.toml", "--locked", "--release", "--target", TARGET,
                     "--features", "tauri/custom-protocol", "--", "full", "cross_trace"], DESKTOP)
    log.write(f"== bridge exit {code}\n{out}\n")
    ok = passed(out)
    return [{"id": name, "status": "PASS" if code == 0 and any(t.endswith(name) for t in ok) else "FAIL"} for name in FULL]


def native(binary, cli, out, log):
    captures = out / "native"
    code, text = run([sys.executable, "tests/native_capture.py", str(binary), str(captures)], DESKTOP, {"LINTRA_CAPTURE_ONLY": NATIVE})
    log.write(f"== native exit {code}\n{text}\n")
    rows = []
    receipt = json.loads((captures / "receipt.json").read_text()) if code == 0 else {"scenarios": []}
    for item in receipt["scenarios"]:
        if item["keys"]:
            rows.append({"id": item["name"], "status": "PASS", "image_sha256": item["image_sha256"]})
    if code != 0:
        rows.append({"id": "native_capture", "status": "FAIL"})
    code, text = run([sys.executable, "tests/full_xlsx_oracle.py", str(cli), str(captures / "receipt.json")], DESKTOP)
    log.write(f"== xlsx oracle exit {code}\n{text}\n")
    rows.append({"id": "full_xlsx_equals_cli", "status": "PASS" if code == 0 else "FAIL"})
    return rows, receipt.get("binary_sha256")


def text(path):
    """A log as written in the VM: UTF-16 (PowerShell 5.1 redirection) or UTF-8,
    CRLF line ends."""
    data = Path(path).read_bytes()
    decoded = data.decode("utf-16") if data[:2] in (b"\xff\xfe", b"\xfe\xff") else data.decode("utf-8-sig", "replace")
    return decoded.replace("\r\n", "\n")


def exit_codes(directory):
    """Step name -> exit code from exit-codes.txt (windows_full_build.ps1), or {}
    when the file is missing or the build did not end with BUILD_DONE. A step
    whose code is not an integer (cargo never ran) is absent, so it fails."""
    source = directory / "exit-codes.txt"
    lines = [line.strip() for line in text(source).splitlines()] if source.is_file() else []
    if "BUILD_DONE" not in lines:
        return {}
    return {m.group(1): int(m.group(2)) for m in (re.fullmatch(r"([^=\s]+)=(-?\d+)", line) for line in lines) if m}


def windows_evidence(directory, archive_sha256):
    """Rows from DIR, all but the XLSX oracle: manifest.json {archive_sha256,
    fresh_root, exe_sha256, ...}, exit-codes.txt, contract/<case id>.log,
    bridge.log, capture-exit.txt and capture/receipt.json (windows_capture.ps1).
    A row passes only with its exit code 0 and the test reported ok."""
    rows = []
    manifest = json.loads(text(directory / "manifest.json"))
    built = manifest.get("archive_sha256") == archive_sha256 and manifest.get("fresh_root") is True
    rows.append({"id": "windows_built_this_sha", "status": "PASS" if built else "FAIL"})
    codes = exit_codes(directory)
    rows += [{"id": f"exit:{step}", "status": "PASS" if codes.get(step) == 0 else "FAIL"} for step in WINDOWS_STEPS]
    for case in json.loads((ROOT / "docs/migration/ipc-v1/full-cases.json").read_text())["cases"]:
        source = directory / "contract" / f"{case['id']}.log"
        test = WINDOWS_COUNTERPART.get(case["id"], case["test"])
        ok = codes.get(f"contract\\{case['id']}") == 0 and source.is_file() and test in passed(text(source))
        rows.append({"id": f"contract:{case['id']}", "test": test, "status": "PASS" if ok else "FAIL"})
    bridge_ok = passed(text(directory / "bridge.log")) if codes.get("bridge") == 0 and (directory / "bridge.log").is_file() else set()
    rows += [{"id": f"bridge:{name}", "status": "PASS" if any(t.endswith(name) for t in bridge_ok) else "FAIL"} for name in FULL]
    capture_exit = directory / "capture-exit.txt"
    rows.append({"id": "exit:capture", "status": "PASS" if capture_exit.is_file() and text(capture_exit).strip() == "0" else "FAIL"})
    receipt = json.loads(text(directory / "capture/receipt.json"))
    console = receipt.get("passed") is True and receipt.get("elevated") is False and receipt.get("session") == receipt.get("console_session")
    rows.append({"id": "windows_capture_console_non_elevated", "status": "PASS" if console else "FAIL"})
    exe = manifest.get("exe_sha256")
    rows.append({"id": "windows_capture_is_this_build", "status": "PASS" if isinstance(exe, str) and len(exe) == 64 and receipt.get("exe_sha256") == exe else "FAIL"})
    seen = {item["name"]: item for item in receipt.get("scenarios", [])}
    for name in WINDOWS_NATIVE:
        item = seen.get(name, {})
        rows.append({"id": f"native:{name}", "status": "PASS" if item.get("passed") is True and item.get("keys") else "FAIL",
                     "image_sha256": item.get("image_sha256")})
    return rows, receipt.get("exe_sha256")


def windows(directory, cli, sha, log):
    """windows_evidence() against `git archive` of SHA, plus the XLSX oracle on capture/rf.xlsx."""
    archive = subprocess.run(["git", "archive", "--format=zip", sha], cwd=ROOT, capture_output=True, check=True).stdout
    rows, exe = windows_evidence(directory, hashlib.sha256(archive).hexdigest())
    code, out = run([sys.executable, "tests/full_xlsx_oracle.py", str(cli), str(directory / "capture/rf.xlsx")], DESKTOP)
    log.write(f"== windows xlsx oracle exit {code}\n{out}\n")
    rows.append({"id": "full_xlsx_equals_cli", "status": "PASS" if code == 0 else "FAIL"})
    return rows, exe


def windows_cases():
    """The cases.ps1 the VM build runs: id, test file stem, Windows test name."""
    cases = json.loads((ROOT / "docs/migration/ipc-v1/full-cases.json").read_text())["cases"]
    rows = [f"    @('{c['id']}', '{Path(c['source']).stem}', '{WINDOWS_COUNTERPART.get(c['id'], c['test'])}')" for c in cases]
    return "$cases = @(\n" + ",\n".join(rows) + "\n)\n"


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def windows_negatives(temporary):
    """Synthetic VM evidence: the complete set passes; each defect alone fails."""
    import shutil
    archive, exe = "a" * 64, "b" * 64
    cases = json.loads((ROOT / "docs/migration/ipc-v1/full-cases.json").read_text())["cases"]
    good = temporary / "good"
    (good / "contract").mkdir(parents=True)
    (good / "capture").mkdir()
    steps = WINDOWS_STEPS + [f"contract\\{c['id']}" for c in cases]
    (good / "exit-codes.txt").write_text("".join(f"== {s} 10:00:00\n{s}=0\n" for s in steps) + "BUILD_DONE\n")
    (good / "manifest.json").write_text(json.dumps({"archive_sha256": archive, "fresh_root": True, "exe_sha256": exe}))
    for c in cases:
        (good / "contract" / f"{c['id']}.log").write_text(f"test {WINDOWS_COUNTERPART.get(c['id'], c['test'])} ... ok\n")
    (good / "bridge.log").write_text("".join(f"test {name} ... ok\n" for name in FULL))
    (good / "capture-exit.txt").write_text("0\n")
    (good / "capture/receipt.json").write_text(json.dumps({
        "passed": True, "elevated": False, "session": 1, "console_session": 1, "exe_sha256": exe,
        "scenarios": [{"name": n, "passed": True, "keys": ["k"]} for n in WINDOWS_NATIVE]}))

    def status(directory):
        return {row["id"]: row["status"] for row in windows_evidence(directory, archive)[0]}
    assert set(status(good).values()) == {"PASS"}, status(good)

    def edit(name, old, new):
        def apply(directory):
            path = directory / name
            assert path.read_text().count(old) == 1, (name, old)
            path.write_text(path.read_text().replace(old, new))
        return apply
    negatives = {
        # R2: evidence of another build or archive.
        "windows_capture_is_this_build": [edit("capture/receipt.json", exe, "0" * 64),
                                          edit("manifest.json", f'"{exe}"', "null")],
        "windows_built_this_sha": [edit("manifest.json", archive, "c" * 64),
                                   edit("manifest.json", '"fresh_root": true', '"fresh_root": false')],
        # R3: a non-zero, missing or unfinished exit-code receipt.
        "exit:desktop-build": [edit("exit-codes.txt", "desktop-build=0", "desktop-build=101"),
                               edit("exit-codes.txt", "desktop-build=0", "desktop-build="),
                               edit("exit-codes.txt", "BUILD_DONE", "BUILD_FAILED"),
                               lambda d: (d / "exit-codes.txt").unlink()],
        "contract:native_path": [edit("exit-codes.txt", "contract\\native_path=0", "contract\\native_path=101")],
        "bridge:" + FULL[0]: [edit("exit-codes.txt", "bridge=0", "bridge=101")],
        "exit:capture": [edit("capture-exit.txt", "0", "1"), lambda d: (d / "capture-exit.txt").unlink()],
    }
    for row, defects in negatives.items():
        for number, defect in enumerate(defects):
            bad = temporary / f"bad-{row.replace(':', '-')}-{number}"
            shutil.copytree(good, bad)
            defect(bad)
            assert status(bad)[row] == "FAIL", (row, number)


def self_test():
    sample = "test a::b ... ok\ntest a::c ... FAILED\ntest d ... ok\nnot a test ... ok trailing\n"
    assert passed(sample) == {"a::b", "d"}, passed(sample)
    import tempfile
    with tempfile.TemporaryDirectory() as temporary:
        log = Path(temporary) / "log"
        log.write_bytes(sample.replace("\n", "\r\n").encode("utf-16"))  # PowerShell 5.1 redirection
        assert passed(text(log)) == {"a::b", "d"}, "UTF-16 CRLF log"
        windows_negatives(Path(temporary))
    print("SELF_TEST_PASS")
    return 0


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    if sys.argv[1:] == ["--windows-cases"]:
        sys.stdout.write(windows_cases())
        return 0
    arguments = sys.argv[1:]
    vm = None
    if "--windows" in arguments:
        at = arguments.index("--windows")
        vm = Path(arguments[at + 1]).resolve(strict=True)
        del arguments[at:at + 2]
    binary, cli, out = Path(arguments[0]).resolve(strict=True), Path(arguments[1]).resolve(strict=True), Path(arguments[2]).absolute()
    out.mkdir(parents=True, exist_ok=False)
    sha = subprocess.run(["git", "rev-parse", "HEAD"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
    dirty = subprocess.run(["git", "status", "--porcelain"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()
    with (out / "scorecard.log").open("w") as log:
        rows = {"contract": contract(log), "bridge": bridge(log)}
        rows["native_linux"], product = native(binary, cli, out, log)
        if vm:
            rows["windows"], exe = windows(vm, cli, sha, log)
        else:
            rows["windows"], exe = [{"id": "windows_11_msvc_webview2", "status": "PENDING",
                                     "note": "No Windows evidence given (--windows): never counted as PASS"}], None
    linux = "PASS" if not dirty and all(row["status"] == "PASS" for section in ("contract", "bridge", "native_linux") for row in rows[section]) else "FAIL"
    win = "PENDING" if not vm else ("PASS" if all(row["status"] == "PASS" for row in rows["windows"]) else "FAIL")
    overall = "FAIL" if "FAIL" in (linux, win) else ("PASS" if win == "PASS" else "PENDING_WINDOWS")
    card = {"format": "lintra.p7-09.full-scorecard.v1", "source_sha": sha, "worktree_clean": not dirty,
            "product_binary_sha256": product, "windows_exe_sha256": exe, "cli_sha256": digest(cli), "rows": rows,
            "linux": linux, "windows": win, "overall": overall}
    (out / "scorecard.json").write_text(json.dumps(card, indent=2) + "\n")
    print(json.dumps({k: card[k] for k in ("source_sha", "worktree_clean", "linux", "windows", "overall")}))
    return 0 if overall == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
