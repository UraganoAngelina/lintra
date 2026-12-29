"""check_exports.py reports only what it checked, `python -O` included (T-UR-211, T-UR-212)."""
import csv
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import types
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[2] / "docs" / "verification" / "m-flussi" / "check_exports.py"
LINE = {"context": [], "field": None, "actual": None,
        "record_identity": {"sioc_record_id": None, "fiscal_code": None, "episode_id": None, "technical_ids": {}}}


class Validator:
    """Stands in for jsonschema, which this suite does not install."""

    def __init__(self, accepts_all=False):
        self.accepts_all = accepts_all

    def validate(self, value):
        if not isinstance(value, dict):
            raise ValueError("not an object")

    def is_valid(self, _):
        return self.accepts_all


class ExportOracleTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        fake = types.SimpleNamespace(Draft202012Validator=Validator)
        with patch.dict(sys.modules, {"jsonschema": fake}):
            self.oracle = types.SimpleNamespace(**runpy.run_path(str(SCRIPT)))

    def lines(self, data):
        path = self.root / "errors.jsonl"
        path.write_bytes(data)
        return self.oracle.check_jsonl(Validator(), path, set())

    def test_the_canonical_framing_is_checked_on_the_bytes(self):
        line = json.dumps(LINE).encode()
        separator = json.dumps({**LINE, "message": "a\u2028b\u0085c"}, ensure_ascii=False).encode()
        self.assertEqual([self.lines(data) for data in (b"", line + b"\n", (separator + b"\n") * 2)], [0, 1, 2])
        for data in (line, line + b"\r\n", line + b"\n" + line, line + b"\n\n", b"\n", line + b"\r", b"[]\n", b"{\n"):
            with self.subTest(data[-12:]), self.assertRaises((SystemExit, ValueError)):
                self.lines(data)

    def test_the_malformed_lines_are_counted_only_if_rejected(self):
        self.assertEqual(self.oracle.check_schema_rejects(Validator()), 8)
        with self.assertRaisesRegex(SystemExit, "malformed line accepted"):
            self.oracle.check_schema_rejects(Validator(accepts_all=True))

    def test_an_unexpected_exit_of_the_cli_is_refused(self):
        for number, code in enumerate((0, 2, 1, 101)):
            with self.subTest(code=code), patch.object(
                    subprocess, "run", lambda arguments, **_: subprocess.CompletedProcess(arguments, code)):
                out = self.root / str(number)
                if code in (0, 2):
                    self.assertEqual(self.oracle.export("lintra", out, ["validate"]), out)
                else:
                    with self.assertRaisesRegex(SystemExit, "check failed"):
                        self.oracle.export("lintra", out, ["validate"])

    def test_parity_needs_the_two_sheets_and_the_same_cells(self):
        def table(path, rows):
            with open(path, "w", newline="", encoding="utf-8") as file:
                csv.writer(file).writerows(rows)

        rows = [["code", "message"], ["E_X", "a,\"b\""]]
        cases = {"good": (0, rows, None), "exit": (1, rows, "check failed"), "cells": (0, rows[:1], "check failed"),
                 "sheet": (0, rows, "check failed")}
        for name, (code, converted, reason) in cases.items():
            out = self.root / name
            out.mkdir()
            table(out / "errors.csv", rows)

            def office(arguments, **_):
                (out / "soffice").mkdir()
                table(out / "soffice" / "report-Errori.csv", converted)
                table(out / "soffice" / ("other.csv" if name == "sheet" else "report-Riepilogo.csv"), [])
                return subprocess.CompletedProcess(arguments, code, "", "")

            with self.subTest(name), patch.object(subprocess, "run", office):
                if reason is None:
                    self.assertEqual(self.oracle.check_soffice(out), 1)
                else:
                    with self.assertRaisesRegex(SystemExit, reason):
                        self.oracle.check_soffice(out)

    @unittest.skipIf(sys.flags.optimize, "this is the optimized run")
    def test_the_same_holds_in_optimized_python(self):
        result = subprocess.run([sys.executable, "-O", str(Path(__file__).resolve())], capture_output=True, timeout=60)
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
