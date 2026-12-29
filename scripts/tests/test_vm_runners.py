"""The M-FLUSSI runners of the Windows 11 VM, whole, with virsh, ssh, scp and sleep replaced (T-UR-207, 208, 209)."""
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

EVIDENCE = Path(__file__).resolve().parents[2] / "docs" / "verification" / "m-flussi" / "evidence"
SPOOL = "/home/alberto/Desktop/LINTRA/m-flussi-evidence"
RUNNERS = {  # name: script, bench folder, round, installed copies, collected outputs
    "r1": ("mf05/win11-r1/admin/run-r1.sh", "mf05-win11", "r1", "installed-r1", "out-r1"),
    "r2": ("mf05/win11-r2/admin/run-r2.sh", "mf05-win11", "r2", "installed-r2", "out-r2"),
    "07": ("mf07/win11/admin/run-07.sh", "mf07-win11", "r07", "installed", "out"),
}
# One program under three names. $FAULT names what goes wrong, $VM holds the remote folders.
FAKE = r'''#!%s -IS
import base64, hashlib, json, os, pathlib, re, shutil, sys
me, args, fault = pathlib.Path(sys.argv[0]).name, sys.argv[1:], os.environ["FAULT"]
vm = pathlib.Path(os.environ["VM"]); out = vm / "out"; calls = vm / "calls"
with calls.open("a") as log: print(me, *args[:4], file=log)
if me == "virsh":
    if "snapshot-revert" in args:
        sys.exit(fault == "revert" and calls.read_text().count("snapshot-revert") > 1)
    if "domstate" in args:
        state = "running" if fault == "still-on" else "shut off"
        print(state if os.environ.get("LC_ALL") == "C" else "stato tradotto", end="\n\n")
elif me == "scp" and args[-2].startswith("lintra-win-admin:"):
    if args[-2].endswith(".exe"):
        if fault == "exe-copy": sys.exit(1)
        pathlib.Path(args[-1]).write_bytes(b"cut" if fault == "exe-cut" else b"installed")
    else:
        if fault == "out-copy": sys.exit(1)
        shutil.copytree(out, args[-1], dirs_exist_ok=True)
        if fault == "out-partial": next(pathlib.Path(args[-1]).glob("*/result.json")).unlink()
elif me == "ssh" and args[-1] == "echo up":
    print("up")
elif me == "ssh" and "-EncodedCommand" in args[-1]:
    script = base64.b64decode(args[-1].split()[-1]).decode("utf-16-le")
    stage = re.search(r"folder = 'C:\\LintraMF05\\out\\(.+?)'", script)
    label = re.search(r"label = '(.+?)'", script)
    if "admin_tools" in script:
        if fault == "restore-error": sys.exit(1)
        print(json.dumps({"lintra_installed": fault == "leftover", "tasks": 0, "autologon": None}))
    elif "installed_exe_sha256" in script and not label:
        print(json.dumps({"installed_exe_sha256": hashlib.sha256(b"installed").hexdigest()}))
    elif label:
        out.mkdir(exist_ok=True); (out / f"data-{label[1]}.json").write_text("{}")
    elif stage:
        if fault == "no-result": sys.exit(1)
        (out / stage[1]).mkdir(parents=True)
        for name in ("result.json", "page.png"): (out / stage[1] / name).write_text("{}")
        sys.exit(fault == "check")
'''


@unittest.skipUnless(sys.platform == "linux", "the runners drive libvirt from the Linux host")
class VmRunnerTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()

    def bench(self, name, fault=""):
        """A spool as the campaign had it, and a caller folder with a namesake of the evidence folder."""
        script, folder, self.round, self.installed, self.out = RUNNERS[name]
        root = Path(tempfile.mkdtemp(dir=self.root))
        self.spool, self.caller, self.vm = root / "spool" / folder, root / "caller", root / "vm"
        self.admin = self.spool / "admin"
        shutil.copytree(EVIDENCE / "mf05/win11-r1/admin", self.admin, ignore=shutil.ignore_patterns("evidence"))
        shutil.copy(EVIDENCE / "mf05/win11-r2/admin/vmrun.py", self.admin)
        (self.admin / "logon07.template.ps1").write_text("__USER__ __EXPECTED__")
        (self.admin / "r").mkdir()
        (self.spool / "deploy").mkdir()
        (self.spool / "deploy" / "data.ps1").write_text("x")
        self.vm.mkdir()
        self.old, self.mine = (parent / f"evidence-{self.round}" / "old.json" for parent in (self.admin, self.caller))
        for path in (self.old, self.mine):
            path.parent.mkdir(parents=True)
            path.write_text("{}")
        text = (EVIDENCE / script).read_text(encoding="utf-8")
        self.assertIn(SPOOL, text)
        self.script = root / "run.sh"
        self.script.write_text(text.replace(SPOOL, str(root / "spool")), encoding="utf-8")
        (root / "bin").mkdir()
        for tool in ("virsh", "ssh", "scp", "sleep"):
            (root / "bin" / tool).write_text("#!/bin/sh\n" if tool == "sleep" else FAKE % sys.executable)
            (root / "bin" / tool).chmod(0o755)
        self.environment = {**os.environ, "PATH": f"{root / 'bin'}:{os.environ['PATH']}", "FAULT": fault,
                            "VM": str(self.vm), "LC_ALL": "C.UTF-8"}

    def launch(self):
        done = subprocess.run(["bash", str(self.script), "installers", "0" * 64], cwd=self.caller, text=True,
                              env=self.environment, capture_output=True, timeout=120)
        self.assertTrue(self.mine.is_file(), "the caller's namesake folder was touched")
        self.text = done.stdout + done.stderr
        return done.returncode

    def calls(self):
        log = self.vm / "calls"
        return log.read_text() if log.exists() else ""

    def test_a_good_run_ends_with_zero_and_cleans_only_the_spool(self):
        for name in RUNNERS:
            with self.subTest(name):
                self.bench(name)
                self.assertEqual(self.launch(), 0, self.text)
                self.assertFalse(self.old.exists())
                self.assertTrue(list((self.spool / self.out).glob("*/result.json")))

    def test_without_the_spool_nothing_is_cleaned_or_started(self):
        for name in RUNNERS:
            for case in ("absent", "closed"):
                if case == "closed" and os.geteuid() == 0:
                    continue  # root enters any folder
                with self.subTest(name, case=case):
                    self.bench(name)
                    if case == "absent":
                        shutil.rmtree(self.admin)
                    else:
                        self.admin.chmod(0)
                        self.addCleanup(self.admin.chmod, 0o700)
                    self.assertNotEqual(self.launch(), 0)
                    self.assertIn("not available", self.text)
                    self.assertEqual(self.calls(), "")

    def test_a_failed_or_partial_collection_never_passes(self):
        for name in RUNNERS:
            for fault in ("exe-copy", "exe-cut", "out-copy", "out-partial"):
                with self.subTest(name, fault=fault):
                    self.bench(name, fault)
                    self.assertNotEqual(self.launch(), 0, self.text)
                    self.assertIn("not co", self.text)  # not copied, not collected
                    if name == "07":
                        self.assertRegex(self.text, r"collected=1 restored=0 off=0")

    def test_files_of_an_earlier_attempt_stop_the_run_before_it_starts(self):
        for name in RUNNERS:
            for kind in ("installed", "out"):
                with self.subTest(name, kind=kind):
                    self.bench(name)
                    earlier = self.spool / getattr(self, kind) / "earlier"
                    earlier.parent.mkdir()
                    earlier.write_text("x")
                    self.assertNotEqual(self.launch(), 0)
                    self.assertIn("earlier attempt", self.text)
                    self.assertEqual((self.calls(), earlier.exists(), self.old.exists()), ("", True, True))

    def test_mf07_reports_the_check_and_the_restore_apart(self):
        for fault, outcome in {"": "status=0 collected=0 restored=0 off=0",
                               "check": "status=1 collected=0 restored=0 off=0",
                               "no-result": "status=1 collected=1 restored=0 off=0",
                               "revert": "status=0 collected=0 restored=1 off=1",
                               "restore-error": "status=0 collected=0 restored=1 off=0",
                               "leftover": "status=0 collected=0 restored=1 off=0",
                               "still-on": "status=0 collected=0 restored=0 off=1"}.items():
            with self.subTest(fault=fault):
                self.bench("07", fault)
                self.assertEqual(self.launch(), int("1" in outcome), self.text)
                self.assertIn(outcome, (self.admin / "evidence-r07" / "outcome.out").read_text())
                self.assertEqual(self.calls().count("snapshot-revert"), 2)

    def test_the_manifests_of_the_benches_hold(self):
        for script, *_ in RUNNERS.values():
            folder = (EVIDENCE / script).parents[1]
            for line in (folder / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
                digest, name = line.split("  ", 1)
                self.assertEqual(hashlib.sha256((folder / name).read_bytes()).hexdigest(), digest, folder / name)


@unittest.skipUnless(shutil.which("powershell"), "the stage is written for Windows PowerShell 5.1")
class StageTests(unittest.TestCase):
    def test_only_a_denial_proves_that_the_accounts_are_apart(self):
        """T-UR-210: a missing folder is no proof, and only the first stage may meet one."""
        source = (EVIDENCE / "mf05/win11-r1/bench/stage.ps1").read_text(encoding="utf-8")
        function = re.search(r"^function Get-OtherListing.*?^}\n", source, re.M | re.S)[0]
        accepted = re.search(r"\$result\.other_account_listing (-in [^)]*?) -and", source)[1]
        cases = {"": "allowed", "throw [UnauthorizedAccessException]::new('x')": "denied",
                 "throw [Management.Automation.ItemNotFoundException]::new('x')": None,
                 "throw [IO.IOException]::new('x')": "IOException"}
        script, expected = [function], []
        for body, listing in cases.items():
            script.append(f"function Get-ChildItem {{ {body} }}")
            for stage in ("first", "other"):
                script.append(f"$l = Get-OtherListing 'x' '{stage}'; \"$l $($l {accepted})\"")
                value = listing or ("not_applicable" if stage == "first" else "missing")
                expected.append(f"{value} {value in ('denied', 'not_applicable')}")
        done = subprocess.run(["powershell", "-NoProfile", "-NonInteractive", "-Command", "\n".join(script)],
                              capture_output=True, text=True, timeout=120)
        self.assertEqual(done.stdout.splitlines(), expected, done.stderr)


if __name__ == "__main__":
    unittest.main()
