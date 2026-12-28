"""The plan check holds on LF and CRLF checkouts alike and still sees a real change (T-UR-192)."""
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("check_unified_plan", ROOT / "scripts/check_unified_plan.py")
plan = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(plan)
BASE = "docs/unified-post-m9/"
SOURCE = BASE + "DECISION_PACK_UNICO.md"


def git(directory, *arguments):
    settings = ("user.name=test", "user.email=test@invalid", "commit.gpgsign=false", "core.autocrlf=false")
    options = [option for setting in settings for option in ("-c", setting)]
    return subprocess.run(["git", *options, *arguments], cwd=directory, check=True, capture_output=True).stdout


class PlanCheckoutTests(unittest.TestCase):
    def checkouts(self, root):
        """Two clones of the files the check reads, without and with conversion."""
        manifest = json.loads((ROOT / BASE / "SOURCE_MANIFEST.json").read_bytes())
        names = {".gitattributes", "UNIFIED_IMPLEMENTATION_STATUS.md", "IMPLEMENTATION_STATUS.md"}
        names |= {item["decision_path"] for item in manifest["ratified_addenda"]}
        for folder, pattern in ((BASE, "**/*"), ("docs/verification/unified-post-m9", "*.md")):
            names |= {p.relative_to(ROOT).as_posix() for p in (ROOT / folder).glob(pattern) if p.is_file()}
        origin = root / "origin"
        for name in names:
            (origin / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, origin / name)
        git(origin, "init", "-q")
        git(origin, "add", "-A")
        git(origin, "commit", "-q", "-m", "plan")
        for name, conversion in (("lf", "false"), ("crlf", "true")):
            subprocess.run(["git", "clone", "-q", "-c", f"core.autocrlf={conversion}", str(origin), str(root / name)],
                           check=True, capture_output=True)
        return root / "lf", root / "crlf"

    def test_line_ending_conversion_does_not_change_the_sources(self):
        with tempfile.TemporaryDirectory() as temporary:
            lf, crlf = self.checkouts(Path(temporary))
            self.assertIn(b"\r\n", (crlf / "UNIFIED_IMPLEMENTATION_STATUS.md").read_bytes())
            self.assertEqual(plan.check(crlf), plan.check(lf))
            for root in (lf, crlf):
                source = root / SOURCE
                source.write_bytes(source.read_bytes().replace(b"a", b"e", 1))
                with self.assertRaisesRegex(AssertionError, "DECISION_PACK_UNICO"):
                    plan.check(root)


if __name__ == "__main__":
    unittest.main()
