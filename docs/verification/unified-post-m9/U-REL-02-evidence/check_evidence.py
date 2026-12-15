#!/usr/bin/env python3
"""U-REL-02: re-reads the Windows 11 evidence and checks the acceptance.

Usage: python3 check_evidence.py [--self-test]

Reads win11/admin/evidence (records of vmrun.py) and win11/out (results of
stage.ps1 and the SYSTEM data snapshots). Checks, from the files only:
- the installers are the bytes of the CI receipt and install the receipt's
  executable; HKLM versions as expected; no Lintra service;
- Internet unreachable in every snapshot;
- both standard accounts ran every stage in their console session, not
  elevated, with every flow step and dialog done and the app closed (exit 0);
  the other account's data denied once it existed;
- the data of both accounts (archives, backups, key, reports) is identical
  byte for byte from after the first stages through update, reopen,
  uninstall and reinstall to the end;
- after the uninstall nothing of Lintra is left in Program Files or HKLM;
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

    snapshots = {}
    for label in ("s0-clean", "s2-after-first", "s3-after-update", "s4-after-agent-reopen",
                  "s5-after-uninstall", "s6-after-reinstall", "s7-final"):
        code, stdout = record(evidence, f"state-{label}")
        state = json.loads(stdout)
        snapshots[label] = state
        expect(code == 0, f"state {label}: exit")
        expect(all(not p["connected"] for p in state["internet_probes"]), f"state {label}: Internet reachable")
        expect(not as_list(state["lintra_services"]), f"state {label}: Lintra service")
    expect(not data_files(snapshots["s0-clean"]["data"]), "s0: data before the install")
    expect(not as_list(snapshots["s0-clean"]["hklm_uninstall"]), "s0: Lintra installed before the test")
    s5 = snapshots["s5-after-uninstall"]
    expect(not as_list(s5["program_files"]) and not as_list(s5["hklm_uninstall"]) and not s5["installed_exe_sha256"],
           "s5: Lintra left after the uninstall")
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
            expect(result["passed"] is True, f"{account} {stage}: passed")
            expect(flow.get("ok") is True and len(as_list(flow.get("steps"))) == steps, f"{account} {stage}: flow steps")
            expect(result["elevated"] is False and result["console_session"] == result["process_session"],
                   f"{account} {stage}: session")
            expect(result["closed"] == "exit 0" and result["unanswered"] == 0, f"{account} {stage}: close or dialogs")
            expect(result["other_account_listing"] != "allowed", f"{account} {stage}: other account readable")
            version = "0.2.1-rc.1" if (account, stage) == ("lintra-agent", "reopen") else "0.2.0"
            expect(result["exe_file_version"] == version, f"{account} {stage}: executable {result['exe_file_version']}")
            if (account, stage) != ("lintra-agent", "first"):
                expect(result["other_account_listing"] == "denied", f"{account} {stage}: other account not denied")

    code, stdout = record(evidence, "restore-check")
    restored = json.loads(stdout)
    expect(code == 0 and not any(v for k, v in restored.items() if k != "autologon") and not restored["autologon"],
           "restore-check: VM not back to the snapshot")
    return failures


def self_test():
    """The checker fails on a changed byte and on a failed stage."""
    import shutil
    import tempfile
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "e"
        shutil.copytree(HERE, copy, ignore=shutil.ignore_patterns("*.png"))
        assert not check(copy), "unmodified evidence must pass"
        target = copy / "win11" / "admin" / "evidence" / "state-s5-after-uninstall.json"
        text = target.read_text(encoding="utf-8")
        record_data = json.loads(text)
        state = json.loads(record_data["stdout"])
        first = state["data"]["accounts"][0]["data"][0]
        files = as_list(first["files"])
        files[0]["sha256"] = "0" * 64
        first["files"] = files
        record_data["stdout"] = json.dumps(state)
        target.write_text(json.dumps(record_data), encoding="utf-8")
        assert "s5-after-uninstall: data differs from s2" in check(copy), "a changed byte must fail"
        result_path = copy / "win11" / "out" / "lintra-test2-reopen" / "result.json"
        result = json.loads(result_path.read_text(encoding="utf-8-sig"))
        result["passed"] = False
        result_path.write_text(json.dumps(result), encoding="utf-8")
        assert "lintra-test2 reopen: passed" in check(copy), "a failed stage must fail"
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
