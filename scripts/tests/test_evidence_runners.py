"""The oracles and runners of the U-REL-02, U-UI-02, U-PERF-02 and U-CAD-08 evidence (T-UR-221…226)."""
import copy
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "docs/verification/unified-post-m9"
PERF = EVIDENCE / "U-PERF-02-perf"


class RelOracleTests(unittest.TestCase):
    def test_the_evidence_holds_and_the_self_test_refuses_misplaced_records(self):
        """T-UR-221, 222, 223: the misplaced records are the cases of --self-test."""
        for args, marker in (([], "U_REL_02_EVIDENCE_PASS"), (["--self-test"], "SELF_TEST_PASS")):
            done = subprocess.run([sys.executable, "-B", EVIDENCE / "U-REL-02-evidence/check_evidence.py", *args],
                                  capture_output=True, text=True, timeout=60)
            self.assertEqual((done.returncode, done.stdout.strip()), (0, marker), done.stderr)


class FullRowsTests(unittest.TestCase):
    def test_only_the_whole_inventory_passes(self):
        """T-UR-225."""
        sys.path.insert(0, str(EVIDENCE / "U-UI-02-evidence"))
        try:
            from full_rows import full_rows_pass, inventory
        finally:
            sys.path.pop(0)
        p906 = EVIDENCE / "T-MIG-P9-06-evidence"
        card = json.loads((p906 / "linux/native/scorecard.json").read_text(encoding="utf-8"))
        win = json.loads((p906 / "windows-ci/windows-ci-full-tests.json").read_text(encoding="utf-8"))
        expected = inventory((ROOT / "docs/migration/ipc-v1/full-cases.json").read_text(encoding="utf-8"),
                             (ROOT / "apps/lintra-desktop/tests/full_scorecard.py").read_text(encoding="utf-8"))
        self.assertEqual({k: len(v) for k, v in expected.items()}, {"contract": 18, "bridge": 13, "native_linux": 13})
        self.assertTrue(full_rows_pass(card, win, expected))

        def subset(c, w):  # a smaller set, all ok, whose counters agree with it
            w["contract"].popitem()
            w.update(passed=30, expected=30)

        for change in (lambda c, w: c["rows"].update(bridge=[]),
                       lambda c, w: c["rows"].pop("native_linux"),
                       lambda c, w: c["rows"]["contract"].pop(),
                       lambda c, w: c["rows"]["contract"].__setitem__(0, c["rows"]["contract"][1]),
                       lambda c, w: c["rows"]["native_linux"][0].update(status="FAIL"),
                       lambda c, w: w.update(passed=30),
                       lambda c, w: w.update(passed=30, expected=30),
                       lambda c, w: w["bridge"].update({expected["bridge"][0]: False}),
                       subset):
            changed = copy.deepcopy((card, win))
            change(*changed)
            self.assertFalse(full_rows_pass(*changed, expected))


@unittest.skipUnless(sys.platform == "linux", "the campaigns run on the Linux host")
class CampaignTests(unittest.TestCase):
    """T-UR-224: the campaigns whole, with the real manifest check and a bench that only leaves its mark."""

    def campaign(self, script, spoil=""):
        """Exit code, output and number of measures; `spoil` is the scenario after which an input changes."""
        with tempfile.TemporaryDirectory() as home:
            home = Path(home)
            source = (PERF / script).read_text(encoding="utf-8").replace("/home/alberto", str(home))
            value = lambda name: Path(re.search(rf"^{name}=(.*)$", source, re.M)[1].replace("$WT", str(tree)))
            tree = home / "Desktop/LINTRA/lintra-u-perf-02"
            inputs, binary = value("IN"), value("BIN")
            tests = tree / "apps/lintra-desktop/tests"
            for folder in (tests, tree / "bundles/synthetic", binary.parent, home / "bin", home / ".cache/lintra-u-perf-02"):
                folder.mkdir(parents=True, exist_ok=True)
            shutil.copy(ROOT / "apps/lintra-desktop/tests/perf_manifest.py", tests)
            (tests / "perf_direct.py").write_text("")
            for name in ("lintra-cli-base-02d393b", "lintra-cli-bufwriter"):
                (home / ".cache/lintra-u-perf-02" / name).write_text("cli")
            bench = f'''#!/bin/bash
if [ -z "${{LINTRA_PERF_SCENARIO:-}}" ]; then mkdir -p "$LINTRA_PERF_INPUTS_DIR"; echo data > "$LINTRA_PERF_INPUTS_DIR/input"; exit; fi
echo "$LINTRA_PERF_SCENARIO" >> {home}/measures
if [ "$LINTRA_PERF_SCENARIO" = "{spoil}" ]; then chmod -R u+w {inputs}; echo extra > {inputs}/unrelated; fi
'''
            stubs = {binary: bench, home / "bin/df": "#!/bin/bash\necho Avail; echo 99\n", home / "bin/git": "#!/bin/bash\necho sha\n"}
            for path, text in stubs.items():
                path.write_text(text)
                path.chmod(0o755)
            if script.startswith("r3"):
                (inputs / "cad83").mkdir(parents=True)
                (inputs / "cad83/input").write_text("data")
                kept = tree / "docs/verification/unified-post-m9/U-PERF-02-perf"
                (kept / "r3").mkdir(parents=True)
                shutil.copy(PERF / "r3/io_sample.py", kept / "r3")
                subprocess.run([sys.executable, tests / "perf_manifest.py", "write", inputs, kept / "manifest.json"],
                               check=True, capture_output=True)
                if spoil == "before":
                    (inputs / "unrelated").write_text("extra")
            done = subprocess.run(["bash", "-c", source], capture_output=True, text=True, timeout=60,
                                  env={**os.environ, "HOME": str(home), "PATH": f"{home}/bin:{os.environ['PATH']}"})
            if inputs.exists():
                subprocess.run(["chmod", "-R", "u+w", inputs], check=True)
            measures = home / "measures"
            return done, len(measures.read_text().split()) if measures.exists() else 0

    def test_unchanged_inputs_complete_the_campaign(self):
        for script, measures, checks in (("campaign.sh", 9, 4), ("r3/campaign.sh", 6, 2)):
            with self.subTest(script):
                done, ran = self.campaign(script)
                self.assertEqual((done.returncode, ran), (0, measures), done.stderr)
                self.assertEqual(done.stdout.count("PERF_MANIFEST_OK"), checks)
                self.assertIn("CAMPAIGN_DONE", done.stdout)

    def test_a_changed_input_fails_the_campaign(self):
        for script, spoil, measures in (("campaign.sh", "cad83-t2-bridge", 4), ("campaign.sh", "stress-1m", 9),
                                        ("r3/campaign.sh", "before", 0), ("r3/campaign.sh", "cad83-t2-bridge", 6)):
            with self.subTest(script=script, spoil=spoil):
                done, ran = self.campaign(script, spoil)
                self.assertEqual((done.returncode, ran), (1, measures), done.stderr)
                self.assertIn("manifest_mismatch", done.stdout)
                self.assertNotIn("CAMPAIGN_DONE", done.stdout)


@unittest.skipUnless(shutil.which("powershell"), "the runners are written for Windows PowerShell 5.1")
class StepTests(unittest.TestCase):
    def test_a_step_records_its_own_failures(self):
        """T-UR-226."""
        native = lambda code: f"& $py -c \"import sys; print('ran'); sys.stderr.write('note'); sys.exit({code})\""
        steps = [("ok", native(0), "0"), ("cmdlet_after_native", f"{native(0)}; Get-Item nowhere", "1"),
                 ("cmdlet_ok", "(Get-Item .).Name", "0"), ("cmdlet_only", "(Get-Item nowhere).Name", "1"),
                 ("native_hidden", f"{native(3)}; {native(0)}", "3"), ("after_a_failure", "Get-Location", "0"),
                 ("pipeline", "'nowhere' | ForEach-Object { (Get-FileHash $_ -Algorithm SHA256).Hash }", "1"),
                 ("thrown", f"throw 'x'; {native(0)}", "1"), ("missing_command", "no-such-command", "1"),
                 ("splat", "& $py @D", "4")]
        for runner in ("U-CAD-08-evidence/windows/run.ps1", "U-CAD-08-evidence/windows-r2/run2.ps1",
                       "U-PERF-02-perf/windows/run.ps1"):
            with self.subTest(runner), tempfile.TemporaryDirectory() as folder:
                source = (EVIDENCE / runner).read_text(encoding="utf-8")
                step = re.search(r"^function Step.*?^}\n", source, re.M | re.S)[0]
                script = ["$ErrorActionPreference = 'Continue'", f"$ev = '{folder}'", f"$py = '{sys.executable}'",
                          "$codes = Join-Path $ev 'codes.txt'", "$D = @('-c', 'import sys; sys.exit(4)')", step,
                          *(f"Step '{name}' $ev {{ {body} }}" for name, body, _ in steps)]
                path = Path(folder, "steps.ps1")
                path.write_text("\n".join(script), encoding="utf-8-sig")
                done = subprocess.run(["powershell", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", path],
                                      capture_output=True, text=True, timeout=180)
                codes = [line.split()[:2] for line in Path(folder, "codes.txt").read_text(encoding="utf-8-sig").splitlines()]
                self.assertEqual(codes, [[name, code] for name, _, code in steps], done.stderr)
                # What follows a failure is still collected.
                for name in ("thrown", "native_hidden"):
                    raw = Path(folder, f"{name}.log").read_bytes()
                    self.assertIn("ran", raw.decode("utf-16" if raw.startswith(b"\xff\xfe") else "utf-8"))


if __name__ == "__main__":
    unittest.main()
