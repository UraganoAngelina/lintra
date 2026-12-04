"""Guard regressions: any Slint package, an extra member or a broken graph fails."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "workspace_guard", Path(__file__).parents[1] / "check_workspace.py"
)
guard = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(guard)


class WorkspaceTests(unittest.TestCase):
    def test_cargo_utf8_metadata_is_independent_of_windows_console_encoding(self):
        graph = self.graph()
        graph["packages"][1]["description"] = "Café ā"
        data = json.dumps(graph, ensure_ascii=False).encode("utf-8")
        with self.assertRaises(UnicodeDecodeError):
            data.decode("cp1252")
        decoded = guard.decode_metadata(data)
        self.assertEqual(decoded, graph)
        guard.check(decoded)
        with self.assertRaises(UnicodeDecodeError):
            guard.decode_metadata(b"\x81")

    def graph(self):
        return {
            "packages": [{"id": name, "name": name} for name in ("lintra", "helper")],
            "workspace_members": ["lintra"],
            "resolve": {"nodes": [
                {"id": "lintra", "dependencies": ["helper"]},
                {"id": "helper", "dependencies": []},
            ]},
        }

    def test_core_only_graph_passes(self):
        guard.check(self.graph())

    def test_any_slint_package_fails_even_if_unreachable(self):
        for name in ("slint", "slint-build", "i-slint-core"):
            graph = self.graph()
            graph["packages"].append({"id": name, "name": name})
            graph["resolve"]["nodes"].append({"id": name, "dependencies": []})
            with self.assertRaisesRegex(ValueError, "Slint package"):
                guard.check(graph)
            graph["resolve"]["nodes"][1]["dependencies"] = [name]
            with self.assertRaisesRegex(ValueError, "Slint package"):
                guard.check(graph)

    def test_a_second_workspace_member_fails(self):
        graph = self.graph()
        graph["packages"].append({"id": "lintra-ui", "name": "lintra-ui"})
        graph["workspace_members"].append("lintra-ui")
        with self.assertRaisesRegex(ValueError, "workspace member"):
            guard.check(graph)

    def test_unresolved_or_dangling_graph_is_not_success(self):
        broken = copy.deepcopy(self.graph())
        broken["resolve"] = None
        with self.assertRaises(TypeError):
            guard.check(broken)
        dangling = self.graph()
        dangling["resolve"]["nodes"][0]["dependencies"] = ["missing"]
        with self.assertRaises(KeyError):
            guard.check(dangling)

    def test_desktop_lock(self):
        clean = '[[package]]\nname = "tauri"\nversion = "2"\n\n[[package]]\nname = "lintra"\n'
        guard.check_desktop_lock(clean)
        with self.assertRaisesRegex(ValueError, "i-slint-core"):
            guard.check_desktop_lock(clean + '\n[[package]]\nname = "i-slint-core"\n')
        with self.assertRaisesRegex(ValueError, "no packages"):
            guard.check_desktop_lock("")


if __name__ == "__main__":
    unittest.main()
