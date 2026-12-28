"""The CAD generator emits the same bytes on every platform (T-UR-188)."""
import contextlib
import io
import json
from pathlib import Path
import runpy
import shutil
import tempfile
import unittest
from unittest.mock import patch

REPO = Path(__file__).resolve().parents[2]
PROFILE = "schemas/operational/CAD/2024-06.runtime-candidate.1/flow.json"
TRACES = ("A", "B1", "B2", "C", "D")
real_open = io.open


def windows_open(file, mode="r", buffering=-1, encoding=None, errors=None, newline=None, *rest):
    """Text files as Python opens them on an Italian Windows."""
    if "b" not in mode:
        encoding = "cp1252" if encoding in (None, "locale") else encoding
        newline = "\r\n" if newline is None and "r" not in mode else newline
    return real_open(file, mode, buffering, encoding, errors, newline, *rest)


class ComposeCadTests(unittest.TestCase):
    def tree(self, root):
        """A repository and a kit whose legacy flow is derived from the profile."""
        repo = root / "repo"
        shutil.copytree(REPO / "schemas/cad/components", repo / "schemas/cad/components")
        for name in ("scripts/compose_cad_runtime.py", "tests/golden/synthetic/v1/schema.json"):
            (repo / name).parent.mkdir(parents=True)
            shutil.copyfile(REPO / name, repo / name)
        audits = repo / "docs/normative/cad"
        audits.mkdir(parents=True)
        kit = root / "LINTRA_STARTER_KIT_FINAL_20261016/CAD_REVISED_CANDIDATE"
        kit.mkdir(parents=True)
        for trace in TRACES:
            (audits / f"{trace}-fields.json").write_bytes(b'{"provenance": []}')
            (kit / f"trace_{trace.lower()}.json").write_bytes(b"{}")
        flow = json.loads((REPO / PROFILE).read_bytes())
        legacy = [{"trace_id": t["id"], "trace_name": t["name"] + " à",
                   "documented_non_executable_rules": [],
                   "fields": [{**f, "constraints": []} for f in t["fields"]],
                   **{key: t[key] for key in ("record_length", "record_key", "named_conditions")}}
                  for t in flow["traces"]]
        (kit / "flow_schema.json").write_bytes(json.dumps({"traces": legacy}, ensure_ascii=False).encode())
        return repo

    def test_the_profile_bytes_do_not_depend_on_the_platform(self):
        with tempfile.TemporaryDirectory() as temporary:
            repo = self.tree(Path(temporary))
            outputs = []
            for opener in (real_open, windows_open):
                with patch("io.open", opener), contextlib.redirect_stdout(io.StringIO()):
                    runpy.run_path(str(repo / "scripts/compose_cad_runtime.py"))
                outputs.append((repo / PROFILE).read_bytes())
                (repo / PROFILE).unlink()
        self.assertEqual(outputs[0], outputs[1])
        self.assertNotIn(b"\r", outputs[0])
        self.assertTrue(outputs[0].endswith(b"\n}\n"))
        self.assertEqual(json.loads(outputs[0])["traces"][0]["name"][-1], "à")


if __name__ == "__main__":
    unittest.main()
