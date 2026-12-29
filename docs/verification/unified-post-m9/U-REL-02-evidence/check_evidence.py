#!/usr/bin/env python3
"""U-REL-02: re-reads the Windows 11 evidence and checks the acceptance.

Usage: python3 check_evidence.py [--self-test]

Reads win11/admin/evidence (records of vmrun.py) and win11/out (results of
stage.ps1 and the SYSTEM data snapshots). Checks, from the files only:
- the installers are the bytes of the CI receipt and install the receipt's
  executable; HKLM versions as expected; no Lintra service;
- every snapshot, its data included, carries the label of its phase and the
  installation that phase had;
- Internet unreachable in every snapshot;
- both standard accounts ran every stage, as the result itself declares, with
  the receipt's executable, in their console session, not elevated, with every flow step and dialog done and the app closed (exit 0);
  the other account's data denied once it existed;
- the data of both accounts (archives, backups, key, reports) is identical
  byte for byte from after the first stages through update, reopen,
  uninstall and reinstall to the end;
- the uninstaller ended with 0 and nothing of Lintra is left in Program Files,
  HKLM, the common Start menu or the public desktop;
- the VM came back to the snapshot (restore-check).
Prints U_REL_02_EVIDENCE_PASS or the failed checks, exit 1.
"""
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
RECEIPT = {
    "Lintra_0.2.0_x64-setup.exe": ("1cb9f407f6e0688eae3762a08f25bae7e428a7fae09362a96304e32aae72e1b6",
                                   "54e922c1b5fa31fe139b7c7542e785a26cf7ac80de15a30d03a3f567131e0513", "0.2.0"),
    "Lintra_0.2.1-rc.1_x64-setup.exe": ("4ee84cd80ae4011516e96f2cead0986b4192a9f172b415d139fb98ca59cdc258",
                                        "286155b614d0d79113cd8494a01cfabb57670b133ac4e40d878f9618790a2a4e", "0.2.1-rc.1"),
}
# The installation every snapshot must show: none, or that of this installer.
INSTALLED = {
    "s0-clean": None, "s2-after-first": "Lintra_0.2.0_x64-setup.exe",
    "s3-after-update": "Lintra_0.2.1-rc.1_x64-setup.exe", "s4-after-agent-reopen": "Lintra_0.2.1-rc.1_x64-setup.exe",
    "s5-after-uninstall": None, "s6-after-reinstall": "Lintra_0.2.0_x64-setup.exe", "s7-final": "Lintra_0.2.0_x64-setup.exe",
}
FIRST_STEPS = 9
REOPEN_STEPS = 7


def as_list(value):
    """PowerShell 5 writes a one-item array as the item and an empty one as {}."""
    if isinstance(value, list):
        return value
    return [value] if value else []


def record(evidence, name):
    data = json.loads((evidence / f"{name}.json").read_text(encoding="utf-8"))
    return data["exit_code"], data["stdout"]


def data_files(snapshot):
    files = {}
    for account in snapshot["accounts"]:
        for root in account["data"]:
            for item in as_list(root["files"]):
                files[(account["account"], root["root"], item["path"])] = item["sha256"]
    return files


def check(base):
    evidence, out = base / "win11" / "admin" / "evidence", base / "win11" / "out"
    failures = []

    def expect(condition, what):
        if not condition:
            failures.append(what)

    for name, setup in (("install-0.2.0", "Lintra_0.2.0_x64-setup.exe"),
                        ("update-0.2.1-rc.1", "Lintra_0.2.1-rc.1_x64-setup.exe"),
                        ("reinstall-0.2.0", "Lintra_0.2.0_x64-setup.exe")):
        code, stdout = record(evidence, name)
        run = json.loads(stdout)
        installer, exe, version = RECEIPT[setup]
        expect(code == 0 and run["exit_code"] == 0, f"{name}: exit")
        expect(run["sha256"] == installer, f"{name}: installer bytes")
        expect(run["installed_exe_sha256"] == exe, f"{name}: installed executable")
        expect(run["hklm_version"] == version, f"{name}: HKLM version")

    code, stdout = record(evidence, "uninstall")
    run = json.loads(stdout)
    expect(code == 0 and run["launcher_exit"] == 0, "uninstall: launcher exit")
    expect(run["exe_removed"] is True and run["install_dir_exists"] is False, "uninstall: folder left")
    expect(run["hklm_removed"] is True, "uninstall: HKLM entry left")
    expect(not as_list(run["start_menu"]) and not as_list(run["public_desktop"]), "uninstall: link left")

    snapshots = {}
    for label, setup in INSTALLED.items():
        code, stdout = record(evidence, f"state-{label}")
        state = json.loads(stdout)
        snapshots[label] = state
        expect(code == 0, f"state {label}: exit")
        expect(state["label"] == label, f"state {label}: label")
        expect(state["data"]["label"] == label, f"state {label}: data label")
        _, exe, version = RECEIPT[setup] if setup else (None, None, None)
        expect(state["installed_exe_sha256"] == exe, f"state {label}: installed executable")
        expect([x["DisplayVersion"] for x in as_list(state["hklm_uninstall"])] == ([version] if setup else []),
               f"state {label}: HKLM version")
        expect(all(not p["connected"] for p in state["internet_probes"]), f"state {label}: Internet reachable")
        expect(not as_list(state["lintra_services"]), f"state {label}: Lintra service")
    expect(not data_files(snapshots["s0-clean"]["data"]), "s0: data before the install")
    s5 = snapshots["s5-after-uninstall"]
    expect(not as_list(s5["program_files"]), "s5: Lintra left after the uninstall")
    expect(not as_list(s5["start_menu"]), "s5: Start menu link left")

    reference = data_files(snapshots["s2-after-first"]["data"])
    accounts = {account for account, _, _ in reference}
    expect(accounts == {"lintra-agent", "lintra-test2"}, "s2: both accounts have data")
    for account in accounts:
        roots = {root for a, root, _ in reference if a == account}
        expect(roots == {"archives", "backups", "key", "reports"}, f"s2: {account} roots {sorted(roots)}")
        archives = [p for a, r, p in reference if a == account and r == "archives"]
        expect(len(archives) == 2, f"s2: {account} original and restored archive")
    for label in ("s3-after-update", "s4-after-agent-reopen", "s5-after-uninstall", "s6-after-reinstall", "s7-final"):
        expect(data_files(snapshots[label]["data"]) == reference, f"{label}: data differs from s2")

    for account in ("lintra-agent", "lintra-test2"):
        for stage, steps in (("first", FIRST_STEPS), ("reopen", REOPEN_STEPS)):
            result = json.loads((out / f"{account}-{stage}" / "result.json").read_text(encoding="utf-8-sig"))
            flow = result.get("flow") or {}
            expect(result["account"] == account, f"{account} {stage}: account")
            expect(result["stage"] == stage, f"{account} {stage}: stage")
            expect(result["passed"] is True, f"{account} {stage}: passed")
            expect(flow.get("ok") is True and len(as_list(flow.get("steps"))) == steps, f"{account} {stage}: flow steps")
            expect(result["elevated"] is False and result["console_session"] == result["process_session"],
                   f"{account} {stage}: session")
            expect(result["closed"] == "exit 0" and result["unanswered"] == 0, f"{account} {stage}: close or dialogs")
            expect(result["other_account_listing"] != "allowed", f"{account} {stage}: other account readable")
            updated = (account, stage) == ("lintra-agent", "reopen")
            _, exe, version = RECEIPT["Lintra_0.2.1-rc.1_x64-setup.exe" if updated else "Lintra_0.2.0_x64-setup.exe"]
            expect(result["exe_sha256"] == exe, f"{account} {stage}: executable bytes")
            expect(result["exe_file_version"] == version, f"{account} {stage}: executable {result['exe_file_version']}")
            if (account, stage) != ("lintra-agent", "first"):
                expect(result["other_account_listing"] == "denied", f"{account} {stage}: other account not denied")

    code, stdout = record(evidence, "restore-check")
    restored = json.loads(stdout)
    expect(code == 0 and not any(v for k, v in restored.items() if k != "autologon") and not restored["autologon"],
           "restore-check: VM not back to the snapshot")
    return failures


def self_test():
    """The checker fails on a changed byte, a failed stage and every record put in another's place."""
    import shutil
    import tempfile

    def state(label, change):
        return f"win11/admin/evidence/state-{label}.json", change

    def session(name, **values):
        return f"win11/out/{name}/result.json", lambda result: result.update(values)

    def uninstall(**values):
        return "win11/admin/evidence/uninstall.json", lambda run: run.update(values)

    def changed_byte(snapshot):
        root = snapshot["data"]["accounts"][0]["data"][0]
        root["files"] = as_list(root["files"])
        root["files"][0]["sha256"] = "0" * 64

    def replaced_by(label):
        def change(snapshot):
            snapshot.clear()
            snapshot.update(json.loads(record(HERE / "win11" / "admin" / "evidence", f"state-{label}")[1]))
        return change

    cases = [
        (state("s5-after-uninstall", changed_byte), "s5-after-uninstall: data differs from s2"),
        (session("lintra-test2-reopen", passed=False), "lintra-test2 reopen: passed"),
        (session("lintra-test2-first", account="lintra-agent"), "lintra-test2 first: account"),
        (session("lintra-test2-reopen", stage="first"), "lintra-test2 reopen: stage"),
        (session("lintra-agent-reopen", exe_sha256="0" * 64), "lintra-agent reopen: executable bytes"),
        (state("s3-after-update", replaced_by("s2-after-first")), "state s3-after-update: label"),
        (state("s4-after-agent-reopen", replaced_by("s3-after-update")), "state s4-after-agent-reopen: label"),
        (state("s6-after-reinstall", lambda x: x["data"].update(label="s7-final")), "state s6-after-reinstall: data label"),
        (state("s4-after-agent-reopen", lambda x: x.update(installed_exe_sha256="0" * 64)),
         "state s4-after-agent-reopen: installed executable"),
        (state("s7-final", lambda x: x.update(hklm_uninstall=[])), "state s7-final: HKLM version"),
        (uninstall(launcher_exit=1), "uninstall: launcher exit"),
        (uninstall(install_dir_exists=True), "uninstall: folder left"),
        (uninstall(public_desktop=["C:\\Users\\Public\\Desktop\\Lintra.lnk"]), "uninstall: link left"),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "e"
        shutil.copytree(HERE, copy, ignore=shutil.ignore_patterns("*.png"))
        assert not check(copy), "unmodified evidence must pass"
        for (name, change), failure in cases:
            target = copy / name
            original = target.read_bytes()
            outer = json.loads(original.decode("utf-8-sig"))
            inner = json.loads(outer["stdout"]) if "stdout" in outer else outer
            change(inner)
            if "stdout" in outer:
                outer["stdout"] = json.dumps(inner)
            target.write_text(json.dumps(outer), encoding="utf-8")
            assert failure in check(copy), failure
            target.write_bytes(original)
    print("SELF_TEST_PASS")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    failed = check(HERE)
    for item in failed:
        print("FAIL", item)
    print("U_REL_02_EVIDENCE_PASS" if not failed else "U_REL_02_EVIDENCE_FAIL")
    sys.exit(1 if failed else 0)
