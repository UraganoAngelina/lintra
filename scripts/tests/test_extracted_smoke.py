"""T-MIG-P8-07: inventory and checksum rules of apps/lintra-desktop/tests/extracted_smoke.py.

Runs the harness's own self-test (synthetic artifacts, nothing executed) with
the other script tests on Linux and Windows; the real smoke runs by hand on
CachyOS and on the Windows 11 VM.
"""
import contextlib
import importlib.util
import io
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location(
    "extracted_smoke", Path(__file__).parents[2] / "apps" / "lintra-desktop" / "tests" / "extracted_smoke.py")
smoke = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(smoke)


class ExtractedSmokeTests(unittest.TestCase):
    def test_only_the_three_artifact_files_with_matching_digests_are_accepted(self):
        smoke.self_test()

    def aliases(self, root):
        """The zip, then other spellings of it that this filesystem supports."""
        archive = root / "artifact.zip"
        archive.write_bytes(b"zip")
        (root / "folder").mkdir()
        yield archive, archive
        yield archive, root / "folder" / ".." / "artifact.zip"
        for name, link in (("hard.json", os.link), ("soft.json", os.symlink)):
            with contextlib.suppress(OSError):  # Windows may not allow links.
                link(archive, root / name)
                yield archive, root / name

    def test_the_result_never_replaces_the_zip(self):
        with tempfile.TemporaryDirectory() as temporary:
            for archive, output in self.aliases(Path(temporary)):
                with self.subTest(output=output), self.assertRaisesRegex(ValueError, "artifact itself"):
                    smoke.run(archive, "sha256:" + "0" * 64, output)
                self.assertEqual(archive.read_bytes(), b"zip")
            # An older, separate result is still replaced.
            output = Path(temporary) / "result.json"
            output.write_bytes(b"older")
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(smoke.run(archive, "sha256:" + "0" * 64, output), 1)
            self.assertIn(b"rejected_before_extraction", output.read_bytes())

    @unittest.skipUnless(shutil.which("powershell"), "the harness is written for Windows PowerShell 5.1")
    def test_the_powershell_result_never_replaces_the_zip(self):
        script = Path(smoke.__file__).with_suffix(".ps1")

        def run(archive, output):
            return subprocess.run(["powershell", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", script,
                                   "-Zip", archive, "-ExpectedSha256", "0" * 64, "-Output", output],
                                  capture_output=True, text=True, errors="replace", timeout=120)

        with tempfile.TemporaryDirectory() as temporary:
            for archive, output in self.aliases(Path(temporary)):
                with self.subTest(output=output):
                    result = run(archive, output)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn("-Output is the zip", result.stderr)
                self.assertEqual(archive.read_bytes(), b"zip")
            # A separate result passes this check; what follows needs a console user.
            self.assertNotIn("-Output is the zip", run(archive, Path(temporary) / "result.json").stderr)


if __name__ == "__main__":
    unittest.main()
