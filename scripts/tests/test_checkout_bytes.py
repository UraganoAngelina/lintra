"""The reference tables of the operational profiles keep their bytes (IR-02).

Each flow.json names the SHA-256 of its tables: a Windows checkout that turned
LF into CRLF made COT and HOSPICE unusable from an external folder.
"""

import hashlib
import json
from pathlib import Path
import subprocess
import unittest


ROOT = Path(__file__).resolve().parents[2]


def digests(value):
    """Every `sha256` named anywhere in a schema."""
    if isinstance(value, dict):
        for key, item in value.items():
            if key == "sha256" and isinstance(item, str):
                yield item
            else:
                yield from digests(item)
    elif isinstance(value, list):
        for item in value:
            yield from digests(item)


class CheckoutBytes(unittest.TestCase):
    def checked_out(self, path: str, autocrlf: str) -> bytes:
        return subprocess.run(
            ["git", "-c", f"core.autocrlf={autocrlf}", "cat-file", "--filters", f":{path}"],
            cwd=ROOT, capture_output=True, check=True,
        ).stdout

    def test_membership_tables_match_their_schema_under_any_checkout(self):
        flows = sorted((ROOT / "schemas/operational").glob("*/*/flow.json"))
        self.assertGreaterEqual(len(flows), 8)
        for flow in flows:
            declared = set(digests(json.loads(flow.read_bytes())))
            for table in sorted((flow.parent / "data").glob("*.json")):
                path = table.relative_to(ROOT).as_posix()
                for autocrlf in ("false", "true"):
                    with self.subTest(path=path, autocrlf=autocrlf):
                        found = hashlib.sha256(self.checked_out(path, autocrlf)).hexdigest()
                        self.assertIn(found, declared)


if __name__ == "__main__":
    unittest.main()
