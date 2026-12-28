"""T-MIG-P8-02: rules of scripts/supply_chain.py on synthetic inputs.

No network and no cargo: the graph walk, the license policy, the advisory
exceptions and the OSV client are exercised on hand-made data, so these tests
run with the other script tests on Linux and Windows. The real locks are
checked by `supply_chain.py check` and `advisories` in desktop.yml.
"""
import datetime
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("supply_chain", Path(__file__).parents[1] / "supply_chain.py")
s = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(s)

REGISTRY = s.REGISTRY
TODAY = datetime.date(2026, 12, 2)


def item(name, license_text, scope="required", source=REGISTRY, ecosystem="cargo", version="1.0.0"):
    """A component as build_sbom writes it."""
    return s.component(ecosystem, name, version, license_text, scope, None, {"lintra:source": source})


def provenance(*packages):
    """assets-provenance.json with one cargo notice block naming `packages`."""
    return {"notices": {"blocks": [{"ecosystem": "cargo", "packages": [
        {"name": name, "version": version} for name, version in packages]}]}}


class LicenseExpressionTests(unittest.TestCase):
    def test_or_and_with_and_parentheses(self):
        allowed = s.ALLOWED
        self.assertTrue(s.satisfiable("MIT", allowed))
        self.assertTrue(s.satisfiable("GPL-3.0-only OR MIT", allowed))
        self.assertFalse(s.satisfiable("GPL-3.0-only AND MIT", allowed))
        self.assertTrue(s.satisfiable("(Apache-2.0 OR MIT) AND BSD-3-Clause", allowed))
        self.assertFalse(s.satisfiable("(Apache-2.0 OR MIT) AND GPL-2.0-only", allowed))
        self.assertTrue(s.satisfiable("Apache-2.0 WITH LLVM-exception", allowed))
        self.assertFalse(s.satisfiable("GPL-2.0-only WITH Classpath-exception-2.0", allowed))
        self.assertFalse(s.satisfiable("MPL-2.0", allowed))
        self.assertTrue(s.satisfiable("MPL-2.0", allowed | {"MPL-2.0"}))

    def test_legacy_slash_means_or(self):
        self.assertEqual(s.normalize_license("MIT/Apache-2.0"), "MIT OR Apache-2.0")
        self.assertEqual(s.normalize_license("Apache-2.0 / MIT"), "Apache-2.0 OR MIT")
        self.assertIsNone(s.normalize_license(None))
        self.assertIsNone(s.normalize_license(""))

    def test_malformed_expressions_are_errors(self):
        for expression in ("MIT OR", "(MIT", "MIT)", "OR MIT", "MIT MIT", "MIT WITH"):
            with self.subTest(expression), self.assertRaises(s.PolicyError):
                s.satisfiable(expression, s.ALLOWED)


class GraphTests(unittest.TestCase):
    def metadata(self):
        """root -> a (normal) -> m (proc-macro) -> b; root -> c (build) -> d; a -> d (dev)."""
        def package(name, kind="lib"):
            return {"id": name, "name": name, "targets": [{"kind": [kind]}]}

        def deps(*edges):
            return [{"pkg": target, "dep_kinds": [{"kind": kind}]} for target, kind in edges]

        return {
            "packages": [package("root"), package("a"), package("m", "proc-macro"), package("b"),
                         package("c"), package("d")],
            "resolve": {"root": "root", "nodes": [
                {"id": "root", "deps": deps(("a", None), ("c", "build"))},
                {"id": "a", "deps": deps(("m", None), ("d", "dev"))},
                {"id": "m", "deps": deps(("b", None))},
                {"id": "b", "deps": []},
                {"id": "c", "deps": deps(("d", None))},
                {"id": "d", "deps": []},
            ]},
        }

    def test_linked_stops_at_proc_macros_and_build_dependencies(self):
        linked, build, _ = s.walk(self.metadata())
        self.assertEqual(linked, {"root", "a"})
        # Dev dependencies are neither: they never reach the executable or its build.
        self.assertEqual(build, {"m", "b", "c", "d"})


class LicensePolicyTests(unittest.TestCase):
    def problems(self, *items, notices=provenance()):
        return s.license_problems({"components": list(items)}, notices)

    def test_permissive_and_first_party_pass(self):
        self.assertEqual(self.problems(item("a", "MIT/Apache-2.0"), item("own", None, source="first-party")), [])

    def test_shipped_component_needs_an_allowed_license(self):
        self.assertEqual(self.problems(item("gpl", "GPL-3.0-only")), ["cargo gpl 1.0.0: license GPL-3.0-only not allowed"])
        self.assertEqual(self.problems(item("none", None)), ["cargo none 1.0.0: no license"])
        self.assertEqual(len(self.problems(item("bad", "MIT AND"))), 1)

    def test_build_only_and_dev_components_are_not_restricted(self):
        self.assertEqual(self.problems(item("tool", "GPL-3.0-only", scope="excluded"),
                                       item("dev", None, scope="excluded", ecosystem="npm")), [])

    def test_mpl_needs_registry_source_and_notice(self):
        noticed = provenance(("css", "1.0.0"))
        self.assertEqual(self.problems(item("css", "MPL-2.0"), notices=noticed), [])
        self.assertEqual(self.problems(item("css", "MPL-2.0")),
                         ["cargo css 1.0.0: MPL-2.0 needs a notice block in assets-provenance.json"])
        self.assertEqual(self.problems(item("css", "MPL-2.0", source="git+https://example.invalid/css"), notices=noticed),
                         ["cargo css 1.0.0: MPL-2.0 allowed only for an unmodified registry package"])
        # The notice must name the linked version, not another one.
        self.assertEqual(len(self.problems(item("css", "MPL-2.0", version="2.0.0"), notices=noticed)), 1)
        npm = item("lib", "MPL-2.0", ecosystem="npm", source="https://registry.npmjs.org/lib/-/lib-1.0.0.tgz")
        self.assertEqual(self.problems(npm), ["npm lib 1.0.0: MPL-2.0 needs a notice block in assets-provenance.json"])


class AdvisoryTests(unittest.TestCase):
    QUERIES = [{"package": {"name": "glib", "ecosystem": "crates.io"}, "version": "0.18.5"},
               {"package": {"name": "left-pad", "ecosystem": "npm"}, "version": "1.0.0"}]

    def exception(self, **changes):
        entry = {"id": "RUSTSEC-1", "aliases": ["GHSA-1"], "ecosystem": "crates.io", "package": "glib",
                 "versions": ["0.18.5"], "reason": "not reachable", "review_by": "2027-03-02"}
        entry.update(changes)
        return entry

    def test_clean_and_covered(self):
        self.assertEqual(s.advisory_problems(self.QUERIES, [[], []], [], TODAY), [])
        # Both ids under which osv.dev reports the issue are covered by one entry.
        self.assertEqual(s.advisory_problems(self.QUERIES, [["GHSA-1", "RUSTSEC-1"], []], [self.exception()], TODAY), [])

    def test_uncovered_advisory_fails(self):
        self.assertEqual(s.advisory_problems(self.QUERIES, [[], ["GHSA-2"]], [], TODAY),
                         ["npm left-pad 1.0.0: advisory GHSA-2 without exception"])
        # An exception for another version or ecosystem does not cover it.
        for entry in (self.exception(versions=["0.18.4"]), self.exception(ecosystem="npm")):
            with self.subTest(entry):
                problems = s.advisory_problems(self.QUERIES, [["RUSTSEC-1"], []], [entry], TODAY)
                self.assertIn("crates.io glib 0.18.5: advisory RUSTSEC-1 without exception", problems)

    def test_invalid_expired_or_stale_exceptions_fail(self):
        cases = {
            "expired": self.exception(review_by="2026-12-01"),
            "blank reason": self.exception(reason="  "),
            "null reason": self.exception(reason=None),
            "numeric reason": self.exception(reason=1),
            "reason in a list": self.exception(reason=["not reachable"]),
            "missing reason": {key: value for key, value in self.exception().items() if key != "reason"},
            "no date": self.exception(review_by="soon"),
        }
        for name, entry in cases.items():
            with self.subTest(name):
                problems = s.advisory_problems(self.QUERIES, [["RUSTSEC-1"], []], [entry], TODAY)
                self.assertEqual(len(problems), 2, problems)  # the entry and the now uncovered advisory
                if "reason" in name:
                    self.assertEqual(problems[0], "exception RUSTSEC-1 glib: no reason")
        self.assertEqual(s.advisory_problems(self.QUERIES, [[], []], [self.exception()], TODAY),
                         ["exception RUSTSEC-1 glib: matches no current advisory, remove it"])
        # The review date itself is still valid.
        self.assertEqual(s.advisory_problems(self.QUERIES, [["RUSTSEC-1"], []],
                                             [self.exception(review_by="2026-12-02")], TODAY), [])


class OsvClientTests(unittest.TestCase):
    def opener(self, answer):
        def fake(request, timeout):
            self.sent = json.loads(request.data)
            self.assertEqual(request.full_url, s.OSV)
            return io.BytesIO(json.dumps(answer).encode())
        return fake

    def test_ids_per_query_in_order(self):
        queries = AdvisoryTests.QUERIES
        answer = {"results": [{"vulns": [{"id": "B"}, {"id": "A"}]}, {}]}
        self.assertEqual(s.osv_batch(queries, self.opener(answer)), [["A", "B"], []])
        self.assertEqual(self.sent, {"queries": queries})

    def test_protocol_surprises_fail_closed(self):
        queries = AdvisoryTests.QUERIES
        for answer in ({"results": [{}]}, {}, {"results": [{"next_page_token": "x"}, {}]}):
            with self.subTest(answer), self.assertRaises(s.PolicyError):
                s.osv_batch(queries, self.opener(answer))

    def test_queries_skip_first_party(self):
        sbom = {"components": [item("own", None, source="first-party"), item("serde", "MIT"),
                               item("@scope/x", "MIT", ecosystem="npm")]}
        self.assertEqual(s.osv_queries(sbom), [
            {"package": {"name": "serde", "ecosystem": "crates.io"}, "version": "1.0.0"},
            {"package": {"name": "@scope/x", "ecosystem": "npm"}, "version": "1.0.0"}])


class InventoryTests(unittest.TestCase):
    def test_npm_components_roles_hashes_and_scoped_purls(self):
        lock = {"packages": {
            "": {"version": "1.0.0"},
            "node_modules/@scope/x": {"version": "2.0.0", "license": "MIT", "resolved": "https://registry.npmjs.org/x",
                                      "integrity": "sha512-" + "AAAA" * 22},
            "node_modules/tool": {"version": "3.0.0", "license": "ISC", "dev": True},
        }}
        runtime, dev = s.npm_components(lock)
        self.assertEqual((runtime["purl"], runtime["scope"]), ("pkg:npm/%40scope/x@2.0.0", "required"))
        self.assertEqual(runtime["hashes"][0]["alg"], "SHA-512")
        self.assertEqual(len(runtime["hashes"][0]["content"]), 132)
        self.assertEqual((dev["scope"], dev["properties"][0]["value"]), ("excluded", "dev"))

    def test_sbom_is_deterministic_and_rejects_duplicate_versions(self):
        with tempfile.TemporaryDirectory() as directory:
            lock = Path(directory) / "Cargo.lock"
            lock.write_text('[[package]]\nname = "a"\nversion = "1.0.0"\nsource = "%s"\nchecksum = "ff"\n' % REGISTRY)
            npm = Path(directory) / "package-lock.json"
            npm.write_text("{}")
            metadata = {"packages": [{"id": "root", "name": "root", "version": "0.1.0", "source": None, "license": None,
                                      "manifest_path": str(s.ROOT / "Cargo.toml"), "targets": [{"kind": ["bin"]}]},
                                     {"id": "a", "name": "a", "version": "1.0.0", "source": REGISTRY, "license": "MIT",
                                      "manifest_path": "/registry/a/Cargo.toml", "targets": [{"kind": ["lib"]}]}],
                        "resolve": {"root": "root", "nodes": [{"id": "root", "deps": [{"pkg": "a", "dep_kinds": [{"kind": None}]}]},
                                                              {"id": "a", "deps": []}]}}
            graphs = {"linux": s.walk(metadata), "windows": s.walk(metadata)}
            npm_lock = {"packages": {"": {"version": "0.1.0"},
                                     "node_modules/a": {"version": "1.0.0", "license": "MIT"},
                                     "node_modules/b/node_modules/a": {"version": "1.0.0", "license": "MIT"}}}
            with patch.object(s, "CARGO_LOCK", lock), patch.object(s, "NPM_LOCK", npm):
                first = s.render(s.build_sbom(graphs, {"packages": {"": {"version": "0.1.0"}}}))
                self.assertEqual(first, s.render(s.build_sbom(graphs, {"packages": {"": {"version": "0.1.0"}}})))
                document = json.loads(first)
                crate = next(entry for entry in document["components"] if entry["name"] == "a")
                self.assertEqual(crate["hashes"], [{"alg": "SHA-256", "content": "ff"}])
                self.assertIn({"name": "lintra:linked", "value": "linux,windows"}, crate["properties"])
                with self.assertRaisesRegex(s.PolicyError, "pkg:npm/a@1.0.0"):
                    s.build_sbom(graphs, npm_lock)

    def test_check_reports_a_stale_sbom(self):
        document = {"components": []}
        with tempfile.TemporaryDirectory() as directory:
            sbom = Path(directory) / "sbom.cdx.json"
            sbom.write_bytes(s.render(document))
            prov = Path(directory) / "provenance.json"
            prov.write_text(json.dumps(provenance()))
            with patch.object(s, "SBOM", sbom), patch.object(s, "PROVENANCE", prov), \
                    patch.object(s, "generate", lambda: document):
                self.assertEqual(s.check(), [])
                sbom.write_bytes(s.render({"components": [item("old", "MIT")]}))
                self.assertEqual(len(s.check()), 1)
                # A Windows checkout with CRLF is the same document.
                sbom.write_bytes(s.render(document).replace(b"\n", b"\r\n"))
                self.assertEqual(s.check(), [])


if __name__ == "__main__":
    unittest.main()
