"""The oracles and replicas of the T-MIG evidence (T-UR-227…230)."""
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
FINAL = "39c1ffa049e413dccdc2e1aac257fd0d0a34a09c"


class WindowsResultsTests(unittest.TestCase):
    """T-UR-227: complete results count only for the jobs of the revision they claim."""

    logs = EVIDENCE / "T-MIG-P9-06-evidence/windows-ci"
    verify, desktop = logs / "job-145116358872.log.gz", logs / "job-145116291155.log.gz"
    # The two jobs of 2edfe80, also 31/31.
    other = sorted((EVIDENCE / "T-MIG-P9-08-evidence/windows-ci").glob("*.gz"))

    def summary(self, *logs):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder, "out.json")
            done = subprocess.run([sys.executable, "-B", self.logs / "windows_ci_full_tests.py", ROOT, FINAL, out, *logs],
                                  capture_output=True, text=True, timeout=60)
            return done.returncode, json.loads(out.read_text(encoding="utf-8"))

    def test_the_summary_is_the_one_of_the_final_jobs(self):
        code, result = self.summary(self.verify, self.desktop)
        self.assertEqual(code, 0)
        self.assertEqual(result, json.loads((self.logs / "windows-ci-full-tests.json").read_text(encoding="utf-8")))

    def test_other_revisions_and_repeated_jobs_fail(self):
        for logs in (self.other, (self.verify, self.other[1]), (self.verify, self.desktop, self.verify),
                     (self.verify, self.desktop, *self.other)):
            code, result = self.summary(*logs)
            self.assertEqual((code, result["passed"]), (1, 31))

    def test_a_log_without_its_job_fails(self):
        with tempfile.TemporaryDirectory() as folder:
            bare = Path(folder, "bare.log")
            bare.write_text("\n".join(f"test {name} ... ok" for name in self.names()), encoding="utf-8")
            code, result = self.summary(bare)
        self.assertEqual((code, result["passed"]), (1, 31))

    def names(self):
        cases = json.loads((ROOT / "docs/migration/ipc-v1/full-cases.json").read_text(encoding="utf-8"))["cases"]
        source = (ROOT / "apps/lintra-desktop/tests/full_scorecard.py").read_text(encoding="utf-8")
        return [case["test"] for case in cases] + re.findall(r'"([\w:]+)"', source)

    def test_the_oracle_checks_the_attribution(self):
        sys.path.insert(0, str(EVIDENCE / "U-UI-02-evidence"))
        try:
            from full_rows import windows_attributed
        finally:
            sys.path.pop(0)
        win = json.loads((self.logs / "windows-ci-full-tests.json").read_text(encoding="utf-8"))
        runs = json.loads((EVIDENCE / "T-MIG-P9-07-evidence/final-ci-runs.json").read_text(encoding="utf-8"))
        self.assertTrue(windows_attributed(win, FINAL, runs, self.logs))
        self.assertFalse(windows_attributed(win, "2edfe801ff42b017576cebf57bcffb06daf0bdb5", runs, self.logs))
        for change in (lambda w, r: w.pop("jobs"), lambda w, r: w["jobs"].pop(),
                       lambda w, r: w["jobs"][0].update(run="47133309429"),
                       lambda w, r: w["jobs"][0].update(run=None),
                       lambda w, r: w["jobs"][0].update(revision="2edfe801ff42b017576cebf57bcffb06daf0bdb5"),
                       lambda w, r: w["jobs"][0].update(sha256="0" * 64),
                       lambda w, r: w["jobs"].append(w["jobs"][0]),
                       lambda w, r: r[0].update(conclusion="failure")):
            changed = copy.deepcopy((win, runs))
            change(*changed)
            self.assertFalse(windows_attributed(changed[0], FINAL, changed[1], self.logs))


class RenameTests(unittest.TestCase):
    """T-UR-228: a rename counts for the path it removes too."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.repo = Path(folder.name)
        self.env = {**os.environ, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
                    **{f"GIT_{who}_{what}": "test@example.invalid" for who in ("AUTHOR", "COMMITTER") for what in ("NAME", "EMAIL")}}
        for path in ("docs/old.md", "apps/lintra-desktop/public/fonts/OFL.md"):
            (self.repo / path).parent.mkdir(parents=True, exist_ok=True)
            (self.repo / path).write_text(f"{path}\n" * 5, encoding="utf-8")
        self.git("init", "-q")
        self.git("add", ".")
        self.git("commit", "-qm", "base")
        # The revisions final_diff.py compares.
        for name in ("cb70bee", "2edfe80", "39c1ffa"):
            self.git("tag", name)

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, env=self.env, check=True, capture_output=True, text=True).stdout

    def flagged(self, source, target):
        """What the three oracles see after the rename: gate output, final_diff exit code, paths of the scorecard oracle."""
        self.git("mv", source, target)
        self.git("commit", "-qm", "rename")
        self.assertIn("R100", self.git("diff", "--name-status", "39c1ffa", "HEAD"))
        gate = self.repo / "docs/verification/unified-post-m9/T-MIG-P9-05-doc-gate.py"
        gate.parent.mkdir(parents=True)
        shutil.copy(EVIDENCE / gate.name, gate)
        run = lambda *args: subprocess.run([sys.executable, "-B", *args], cwd=self.repo, env=self.env,
                                           capture_output=True, text=True, timeout=60)
        oracle = (EVIDENCE / "U-UI-02-evidence/scorecard_oracle.py").read_text(encoding="utf-8")
        functions = "import subprocess\n" + "".join(re.findall(r"^def (?:git|names)\(.*?\n\n", oracle, re.M | re.S))
        return (run(gate, "39c1ffa").stdout, run(EVIDENCE / "T-MIG-P9-07-evidence/final_diff.py", self.repo / "out.json"),
                run("-c", functions + "print(*names('39c1ffa', 'HEAD'))").stdout.split())

    def test_a_product_input_moved_into_the_documents_is_flagged(self):
        source = "apps/lintra-desktop/public/fonts/OFL.md"
        gate, final, paths = self.flagged(source, "docs/OFL.md")
        self.assertIn(f"non-documentation change: {source}", gate)
        self.assertEqual(final.returncode, 1, final.stderr)
        self.assertIn(source, json.loads((self.repo / "out.json").read_text())["non_doc_paths_after_product"])
        self.assertEqual(paths, [source, "docs/OFL.md"])

    def test_a_rename_between_documents_is_valid_and_its_links_are_checked(self):
        (self.repo / "docs/old.md").write_text("[gone](missing.md)\n" * 5, encoding="utf-8")
        self.git("commit", "-qam", "link")
        self.git("tag", "-f", "39c1ffa")
        gate, final, paths = self.flagged("docs/old.md", "docs/new.md")
        self.assertNotIn("non-documentation change", gate)
        self.assertIn("broken link: docs/new.md -> missing.md", gate)
        self.assertEqual(final.returncode, 0, final.stderr)
        self.assertEqual(paths, ["docs/new.md", "docs/old.md"])


@unittest.skipUnless(sys.platform == "linux", "the replicas run on the Linux host")
class ReplicaTests(unittest.TestCase):
    """T-UR-229: the replicas act only in their own checkout, at their own revision."""

    # Script, worktree, folder of the first command, revision, exit code line.
    REPLICAS = (
        ("T-MIG-P7-07-regression/suite.sh", "lintra-p7-07", ".", "c223a98", "SUITE_DONE"),
        ("T-MIG-P8-05-cachyos-20261203/00-local-ci-replica.sh", "lintra-p8-05", "apps/lintra-desktop", "9afbb6f", "BUILD_SCRIPT_DONE"),
        ("T-MIG-P8-06-local-20261203/00-experiment.sh", "lintra-p8-06", "apps/lintra-desktop", "cc2d837", "REPRO_DONE"),
        ("T-MIG-P8-06-local-20261203/01-linux-job-replica.sh", "lintra-p8-06", "apps/lintra-desktop", "cc2d837", "CI_LINUX_DONE"),
        ("T-MIG-P9-06-evidence/linux/desktop-ci-replica.sh", "lintra-p9-06", "apps/lintra-desktop", FINAL, "BUILD_SCRIPT_DONE"),
    )
    KEPT = ("dist/keep", "target/persistence-transfer/keep", "target/cross-os-bundle/keep", "target/cross-os-jsonl/keep")

    def replica(self, script, tree, folder, head):
        """Exit code, output, folders the commands ran in (relative to the home) and whether the caller's files are whole."""
        with tempfile.TemporaryDirectory() as home:
            home = Path(home).resolve()
            caller, tree = home / "caller", home / "Desktop/LINTRA" / tree
            for path in self.KEPT:
                (caller / path).parent.mkdir(parents=True)
                (caller / path).write_text("mine")
            (home / ".cache/lintra-p8-06-tmp").mkdir(parents=True)
            if head:
                (tree / folder).mkdir(parents=True)
                (tree / "target").mkdir()
            (home / "bin").mkdir()
            for name in ("npm", "cargo", "python3", "git"):
                stub = home / "bin" / name
                stub.write_text(f"#!/bin/bash\necho {head}\n" if name == "git" else f'#!/bin/bash\npwd >> {home}/ran\n')
                stub.chmod(0o755)
            source = (EVIDENCE / script).read_text(encoding="utf-8").replace("/home/alberto", str(home))
            done = subprocess.run(["bash", "-c", source], cwd=caller, capture_output=True, text=True, timeout=60,
                                  env={**os.environ, "HOME": str(home), "PATH": f"{home}/bin:{os.environ['PATH']}"})
            steps = home / ".cache/lintra-p707/suite/steps.txt"
            ran = (home / "ran").read_text().split() if (home / "ran").exists() else []
            return (done.returncode, done.stdout + (steps.read_text() if steps.exists() else ""),
                    all(Path(path).is_relative_to(tree) for path in ran) if ran else None,
                    all((caller / path).exists() for path in self.KEPT))

    def test_a_missing_or_different_checkout_stops_before_any_command(self):
        for script, tree, folder, _, marker in self.REPLICAS:
            for head in (None, "0" * 40):
                with self.subTest(script=script, head=head):
                    code, output, ran, whole = self.replica(script, tree, folder, head)
                    self.assertEqual((code, ran, whole), (1, None, True))
                    self.assertNotIn(marker, output)

    def test_the_expected_checkout_runs_inside_it(self):
        for script, tree, folder, revision, marker in self.REPLICAS:
            with self.subTest(script):
                head = re.search(rf"\b{revision}[0-9a-f]*\b", (EVIDENCE / script).read_text(encoding="utf-8"))[0]
                self.assertEqual(len(head), 40)
                code, output, ran, whole = self.replica(script, tree, folder, head)
                self.assertEqual((code, ran, whole), (0, True, True))
                self.assertIn(marker, output)


@unittest.skipUnless(sys.platform == "linux", "the campaign runs on the Linux host")
class SecondRoundTests(unittest.TestCase):
    """T-UR-230: the second round of T-MIG-P7-08 measures only the inputs of the first."""

    def campaign(self, before="", during=""):
        """Exit code, output and number of measures; `before` changes the corpus from round 1, `during` in the bench."""
        with tempfile.TemporaryDirectory() as home:
            home = Path(home)
            tree, cache = home / "Desktop/LINTRA/lintra-p7-08", home / ".cache"
            app, inputs = tree / "apps/lintra-desktop", cache / "lintra-p708-inputs"
            binary = app / "src-tauri/target/x86_64-unknown-linux-gnu/release/lintra-desktop"
            for folder in (app / "tests", tree / "bundles/synthetic", binary.parent, home / "bin",
                           cache / "lintra-p708/linux", cache / "lintra-p708/linux-r2", home / "round1"):
                folder.mkdir(parents=True)
            binary.write_text("desktop")
            shutil.copy(ROOT / "apps/lintra-desktop/tests/perf_manifest.py", app / "tests")
            (app / "tests/perf_native.py").write_text("")
            for name in ("a", "b"):
                (home / "round1" / name).write_text(name)
            subprocess.run([sys.executable, app / "tests/perf_manifest.py", "write", home / "round1",
                            cache / "lintra-p708/linux/manifest.json"], check=True, capture_output=True)
            artifact = json.dumps({"reason": "compiler-artifact", "executable": str(home / "bench"),
                                   "target": {"name": "lintra-desktop"}, "profile": {"test": True}})
            stubs = {home / "bench": f'''#!/bin/bash
if [ -z "${{LINTRA_PERF_SCENARIO:-}}" ]; then cp -r {home}/round1 "$LINTRA_PERF_INPUTS_DIR"; cd "$LINTRA_PERF_INPUTS_DIR"; {before}
exit; fi
echo "$LINTRA_PERF_SCENARIO" >> {home}/measures
if [ "$LINTRA_PERF_SCENARIO" = stress-1m ]; then chmod -R u+w {inputs}; cd {inputs}; {during or ":"}; fi
''',
                     home / "bin/cargo": f"#!/bin/bash\ncase \"$*\" in *message-format=json*) echo '{artifact}';; *) echo test result: ok;; esac\n",
                     home / "bin/git": "#!/bin/bash\necho sha\n"}
            for path, text in stubs.items():
                path.write_text(text)
                path.chmod(0o755)
            source = (EVIDENCE / "T-MIG-P7-08-evidence/linux-r2/campaign-r2.sh").read_text(encoding="utf-8")
            done = subprocess.run(["bash", "-c", source.replace("/home/alberto", str(home))], capture_output=True, text=True,
                                  timeout=60, env={**os.environ, "HOME": str(home), "PATH": f"{home}/bin:{os.environ['PATH']}"})
            if inputs.exists():
                subprocess.run(["chmod", "-R", "u+w", inputs], check=True)
            measures = home / "measures"
            return done, len(measures.read_text().split()) if measures.exists() else 0

    def test_the_inputs_of_round_one_complete_the_campaign(self):
        done, ran = self.campaign()
        self.assertEqual((done.returncode, ran), (0, 5), done.stderr)
        self.assertIn("inputs identical to the round 1 manifest", done.stdout)
        self.assertIn("CAMPAIGN_P708_R2_DONE", done.stdout)

    def test_different_inputs_stop_before_the_measures(self):
        for before in ("echo c > c", "rm b", "echo x > b"):
            with self.subTest(before):
                done, ran = self.campaign(before)
                self.assertEqual((done.returncode, ran), (1, 0), done.stderr)
                self.assertNotIn("CAMPAIGN_P708_R2_DONE", done.stdout)

    def test_an_input_changed_in_the_bench_fails(self):
        done, ran = self.campaign(during="echo c > c")
        self.assertEqual((done.returncode, ran), (1, 5), done.stderr)
        self.assertNotIn("CAMPAIGN_P708_R2_DONE", done.stdout)


if __name__ == "__main__":
    unittest.main()
