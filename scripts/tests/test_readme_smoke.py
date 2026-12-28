"""The README probe must never publish its receipt over one of its inputs (T-UR-186)."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

SCRIPT = Path(__file__).parents[1] / "readme_smoke.py"
SPEC = importlib.util.spec_from_file_location("readme_smoke", SCRIPT)
probe = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(probe)


def fake_cli(arguments, cwd, **_):
    """The results the probe expects from the shell and from the real CLI."""
    done = lambda code, out=b"": subprocess.CompletedProcess(arguments, code, out, b"")
    if "--version" in arguments:
        return done(0, b"lintra 1.2.3 (commit unavailable)\n")
    if "-Command" in arguments:
        return done(0, b"5.1.0\n")
    if "--input" in arguments:
        name = arguments[arguments.index("--input") + 1].removesuffix(".txt")
        if name != "invalid":
            return done(1)
        (cwd / "invalid.jsonl").write_bytes(b"{}\n")
        (cwd / "invalid.json").write_text('{"result": "INVALID", "total_errors": 1}')
        return done(2)
    if "--unknown-option" in arguments:
        return done(1)
    (cwd / "input.txt").write_bytes(probe.SIOC_RECORD + b"\r\n")
    (cwd / "errors.jsonl").write_bytes(b"")
    (cwd / "summary.json").write_text(json.dumps({
        "result": "VALID", "records_processed": 1, "total_errors": 0,
        "validation_mode": "local_only", "bundle_source": "embedded"}))
    with zipfile.ZipFile(cwd / "report.xlsx", "w") as book:
        book.writestr("xl/workbook.xml", '<a xmlns="x"><sheet name="Riepilogo"/><sheet name="Errori"/></a>')
    return done(0)


class ReadmeSmokeTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.binary = self.root / "lintra"
        self.binary.write_bytes(b"binary")
        self.readme = self.root / "README.md"
        self.readme.write_text("".join(
            f"<!-- lintra-quickstart:{shell} -->\n```sh\ntrue\n```\n<!-- /lintra-quickstart -->\n"
            for shell in ("bash", "powershell")))
        self.log = self.root / "build.log"
        self.log.write_text(f"artifact={self.binary}\n", encoding="utf-8")

    def run_probe(self, output):
        arguments = [str(SCRIPT), "--build-log", str(self.log), "--readme", str(self.readme),
                     "--output", str(output)]
        with patch.object(sys, "argv", arguments), patch.object(probe.subprocess, "run", fake_cli), \
                patch("builtins.print"):
            probe.main()

    def test_a_destination_that_is_an_input_is_refused_and_keeps_its_bytes(self):
        for source in (self.binary, self.readme, self.log):
            before = source.read_bytes()
            linked = self.root / f"{source.name}.link"
            os.link(source, linked)
            (self.root / "sub").mkdir(exist_ok=True)
            for output in (source, self.root / "sub" / ".." / source.name, linked):
                with self.subTest(output=output):
                    with self.assertRaisesRegex(ValueError, "input of the probe"):
                        self.run_probe(output)
                    self.assertEqual(source.read_bytes(), before)

    def test_a_distinct_destination_is_written_even_over_an_older_receipt(self):
        output = self.root / "receipt.json"
        output.write_text("older")
        self.run_probe(output)
        self.assertEqual(len(json.loads(output.read_bytes())["cases"]), 6)
        self.assertEqual(self.binary.read_bytes(), b"binary")


if __name__ == "__main__":
    unittest.main()
