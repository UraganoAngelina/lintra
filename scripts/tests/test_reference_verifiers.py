"""The documented generators and reference verifiers still agree with the versioned files.

They are not part of the build, so nothing else notices when one goes stale
(T-UR-111, T-UR-201..206). Those that need the starter kit or jsonschema stay manual.
"""
import importlib.util
import os
from pathlib import Path, PureWindowsPath
import shutil
import subprocess
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]


class ReferenceVerifierTests(unittest.TestCase):
    def verify(self, *arguments):
        result = subprocess.run([sys.executable, *arguments], cwd=ROOT, env=dict(os.environ, PYTHONUTF8="1"),
                                capture_output=True, text=True, encoding="utf-8", timeout=120)
        self.assertEqual(result.returncode, 0, result.stderr)

    @unittest.skipUnless(shutil.which("rustfmt"), "the generator formats with rustfmt")
    def test_the_raw_schema_model_is_what_its_generator_writes(self):
        self.verify("docs/verification/generate_raw_model.py", "--check")

    def test_the_ipc_references_hold(self):
        for name in ("lifecycle", "progress", "paging", "detail", "parity"):
            with self.subTest(name):
                self.verify(f"docs/migration/ipc-v1/verify_{name}.py")

    def test_the_sioc_oracle_has_the_same_manifest_on_windows_paths(self):
        path = ROOT / "docs/verification/generate_sioc_referential_goldens.py"
        spec = importlib.util.spec_from_file_location("sioc_goldens", path)
        goldens = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(goldens)
        real = goldens.DEST

        class Windows(PureWindowsPath):
            def read_bytes(self):
                return (real / self.relative_to("C:/goldens").as_posix()).read_bytes()

        goldens.DEST = Windows("C:/goldens")
        # main() without --write compares every file, the manifest included.
        with patch.object(sys, "argv", [str(path)]), patch("builtins.print"):
            goldens.main()


if __name__ == "__main__":
    unittest.main()
