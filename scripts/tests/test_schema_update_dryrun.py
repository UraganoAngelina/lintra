"""The dry-run attests only what it checked, `python -O` included (T-UR-184, T-UR-185)."""
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

SPEC = importlib.util.spec_from_file_location(
    "schema_update_dryrun", Path(__file__).parents[1] / "schema_update_dryrun.py")
rehearsal = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(rehearsal)


class Tools:
    """The CLI and the bundler, reduced to what the rehearsal observes."""

    def __init__(self, synthetic=True, fault=None):
        self.synthetic, self.fault, self.validations = synthetic, fault, 0

    def __call__(self, arguments, cwd, **_):
        done = lambda code, err=b"": subprocess.CompletedProcess(arguments, code, b"", err)
        option = lambda name: arguments[arguments.index(name) + 1]
        if arguments[0] == "cargo":
            source, manifest = Path(option("--input")), "MANIFEST.json"
            files = {p.relative_to(source).as_posix(): p.read_bytes()
                     for p in source.rglob("*") if p.is_file()}
            sums = "".join(f"{hashlib.sha256(data).hexdigest()}  {name}\n" for name, data in files.items())
            with zipfile.ZipFile(Path(option("--output-dir")) / "schemas-synthetic-runbook-v2.zip", "w") as out:
                for name in ("schemas/", "reference-data/"):
                    out.writestr(name, b"")
                for name, data in files.items():
                    out.writestr(name, data + b" " if self.fault == "archive" and name != manifest else data)
                out.writestr("SHA256SUMS", sums)
            return done(0)
        if "--version" in arguments:
            return done(0)
        if arguments[1] == "schema":  # The real lint requires the folder.
            return done(0 if "--schema-dir" in arguments else 1)
        if not self.synthetic:
            return done(1, b"unknown flow SYNTHETIC")
        self.validations += 1
        version, value = option("--schema-version"), (cwd / "input.txt").read_bytes()[2:3]
        valid = value in (b"1" if version == "v1" else b"12")
        external = (Path(arguments[0]).parent / "MANIFEST.json").exists()
        # The sixth and last validation repeats the fifth.
        noise = b"!" if self.fault == "jsonl" and self.validations == 6 else b""
        (cwd / option("--errors")).write_bytes(b"" if valid else b"{}" + noise + b"\n")
        (cwd / option("--summary")).write_text(json.dumps({
            "result": "VALID" if valid else "INVALID", "records_processed": 1,
            "total_errors": 0 if valid else 1, "schema_hash": version,
            "bundle_source": "external" if external else "embedded",
            "bundle_version": "synthetic-runbook-v2"}))
        if self.fault == "executable" and self.validations == 6:
            Path(arguments[0]).write_bytes(b"changed")
        return done(0 if valid else 2)


class DryRunTests(unittest.TestCase):
    def rehearse(self, tools):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        (root / "lintra").write_bytes(b"binary")
        self.evidence = root / "work" / "evidence.json"
        with patch.object(rehearsal.subprocess, "run", tools), patch("builtins.print"):
            rehearsal.dryrun(root / "lintra", root / "work")

    def test_a_valid_rehearsal_keeps_the_nominal_evidence(self):
        self.rehearse(Tools())
        evidence = json.loads(self.evidence.read_bytes())
        self.assertEqual(evidence["binary_sha256_before_after"], hashlib.sha256(b"binary").hexdigest())
        for claim in ("v1_jsonl_preserved", "v2_jsonl_deterministic", "new_version_valid_invalid_checked"):
            self.assertIs(evidence[claim], True)

    def test_a_failed_comparison_leaves_no_evidence(self):
        for fault, claim in (("jsonl", "deterministic"), ("executable", "executable unchanged"),
                             ("archive", "digest")):
            with self.subTest(fault=fault):
                with self.assertRaisesRegex(ValueError, claim):
                    self.rehearse(Tools(fault=fault))
                self.assertFalse(self.evidence.exists())

    def test_a_published_release_is_refused_before_the_rehearsal(self):
        tools = Tools(synthetic=False)
        with self.assertRaisesRegex(ValueError, "--features synthetic-bundle"):
            self.rehearse(tools)
        self.assertEqual(tools.validations, 0)
        self.assertFalse(self.evidence.exists())

    @unittest.skipIf(sys.flags.optimize, "this is the optimized run")
    def test_the_same_holds_in_optimized_python(self):
        result = subprocess.run([sys.executable, "-O", str(Path(__file__).resolve())],
                                capture_output=True, timeout=60)
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
