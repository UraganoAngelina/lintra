"""T-MIG-P8-07: inventory and checksum rules of apps/lintra-desktop/tests/extracted_smoke.py.

Runs the harness's own self-test (synthetic artifacts, nothing executed) with
the other script tests on Linux and Windows; the real smoke runs by hand on
CachyOS and on the Windows 11 VM.
"""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "extracted_smoke", Path(__file__).parents[2] / "apps" / "lintra-desktop" / "tests" / "extracted_smoke.py")
smoke = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(smoke)


class ExtractedSmokeTests(unittest.TestCase):
    def test_only_the_three_artifact_files_with_matching_digests_are_accepted(self):
        smoke.self_test()


if __name__ == "__main__":
    unittest.main()
