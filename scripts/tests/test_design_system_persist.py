"""T-UR-220: the ui-ux-pro-max command names the files it wrote."""

import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SEARCH = Path(__file__).resolve().parents[2] / ".codex/skills/ui-ux-pro-max/scripts/search.py"


class PersistedPaths(unittest.TestCase):
    def persist(self, cwd, *args):
        run = subprocess.run(
            [sys.executable, "-B", str(SEARCH), "SaaS dashboard", "--design-system", "--persist", *args],
            cwd=cwd, capture_output=True, encoding="utf-8", timeout=60,
        )
        self.assertEqual(run.returncode, 0, run.stderr)
        named = [Path(cwd, x) for x in re.findall(r"📄 (.+?) \(", run.stdout)]
        written = [x for x in Path(cwd).rglob("*.md")]
        self.assertEqual({x.resolve() for x in named}, {x.resolve() for x in written})
        guide = re.search(r"check (.+?)\[page\]\.md first", run.stdout).group(1)
        return named, Path(cwd, guide)

    def test_named_paths_are_the_written_ones(self):
        for project, folder in (((), "saas-dashboard"), (("-p", "Clinic Desk"), "clinic-desk")):
            for output in ((), ("-o", "out dir")):
                with self.subTest(project=project, output=output), tempfile.TemporaryDirectory() as cwd:
                    (master, page), pages = self.persist(cwd, *project, *output, "--page", "User Settings")
                    self.assertEqual(master.parent, Path(cwd, *output[1:], "design-system", folder))
                    self.assertEqual(page, pages / "user-settings.md")
                    # The two files point at each other, wherever the folder is.
                    back = re.search(r"Master file \(`(.+?)`\)", page.read_text(encoding="utf-8")).group(1)
                    self.assertEqual((page.parent / back).resolve(), master.resolve())
                    there = re.search(r"first check `(.+?)\[page-name\]\.md`", master.read_text(encoding="utf-8")).group(1)
                    self.assertEqual((master.parent / there).resolve(), page.parent.resolve())

    def test_without_a_page_only_the_master_is_named(self):
        with tempfile.TemporaryDirectory() as cwd:
            named, _ = self.persist(cwd)
            self.assertEqual([x.name for x in named], ["MASTER.md"])


if __name__ == "__main__":
    unittest.main()
