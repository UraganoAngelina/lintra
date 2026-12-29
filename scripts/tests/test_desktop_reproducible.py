"""T-MIG-P8-06: rules of scripts/desktop_reproducible.py on synthetic inputs.

No cargo or npm: flag ordering, the byte comparison, the dist digest, the
provenance files and the refusals are exercised on hand-made data, so these
tests run with the other script tests on Linux and Windows. The real gate runs
in both desktop.yml jobs.
"""
import contextlib
import importlib.util
import io
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("desktop_reproducible", Path(__file__).parents[1] / "desktop_reproducible.py")
r = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(r)


class DesktopReproducibleTests(unittest.TestCase):
    def test_clean_directory_alias_comes_after_the_job_flags(self):
        with tempfile.TemporaryDirectory() as temporary:
            clean = Path(temporary) / "clean"
            flags = r.rustflags(" --remap-path-prefix=/w=/lintra  -C link-arg=/Brepro ", clean)
            self.assertEqual(flags[:3], ["--remap-path-prefix=/w=/lintra", "-C", "link-arg=/Brepro"])
            self.assertEqual(flags[3], f"--remap-path-prefix={clean}=/lintra-build")
            self.assertTrue(all(f.endswith("=/lintra-build") for f in flags[3:]))
            self.assertEqual(r.rustflags("", clean)[0], f"--remap-path-prefix={clean}=/lintra-build")

    def test_msvc_flags_must_keep_the_static_crt(self):
        # RUSTFLAGS replaces .cargo/config.toml's MSVC rustflags (review R1).
        r.require_static_crt("x86_64-pc-windows-msvc", ["-C", "target-feature=+crt-static", "-C", "link-arg=/Brepro"])
        r.require_static_crt("x86_64-unknown-linux-gnu", [])
        for flags in ([], ["-C", "link-arg=/Brepro"], ["-C", "target-feature=-crt-static"]):
            with self.subTest(flags=flags), self.assertRaises(ValueError):
                r.require_static_crt("x86_64-pc-windows-msvc", flags)
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            exe = root / "lintra-desktop.exe"
            exe.write_bytes(b"MZ")
            argv = ["--target", "x86_64-pc-windows-msvc", "--artifact", str(exe),
                    "--clean-dir", str(root / "c"), "--output", str(root / "o")]
            with patch.dict(r.os.environ, {"RUSTFLAGS": "-C link-arg=/Brepro"}), \
                    patch.object(r.subprocess, "run") as build, self.assertRaisesRegex(ValueError, "crt-static"):
                r.main(argv)
            build.assert_not_called()
            self.assertFalse((root / "c").exists() or (root / "o").exists())

    def test_comparison_reports_lengths_and_first_offset(self):
        self.assertIsNone(r.first_difference(b"abc", b"abc"))
        self.assertEqual(r.first_difference(b"abcd", b"abXd"), (4, 4, 2))
        self.assertEqual(r.first_difference(b"abc", b"abcde"), (3, 5, 3))
        self.assertEqual(r.first_difference(b"", b"a"), (0, 1, 0))

    def test_dist_digest_covers_paths_and_contents(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            with self.assertRaises(ValueError):
                r.tree_digest(root)
            (root / "assets").mkdir()
            (root / "index.html").write_bytes(b"<html>")
            (root / "assets" / "a.js").write_bytes(b"1")
            first = r.tree_digest(root)
            self.assertEqual(first, r.tree_digest(root))
            (root / "assets" / "a.js").write_bytes(b"2")
            self.assertNotEqual(first, r.tree_digest(root))
            (root / "assets" / "a.js").rename(root / "assets" / "b.js")
            self.assertNotEqual(first, r.tree_digest(root))

    def test_output_holds_the_exact_bytes_with_checksums_and_is_never_overwritten(self):
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / "out"
            files = r.write_output(output, "lintra-desktop", b"\x7fELF", {"binary_sha256": r.digest(b"\x7fELF")})
            self.assertEqual((output / "lintra-desktop").read_bytes(), b"\x7fELF")
            self.assertEqual(json.loads((output / "BUILD.json").read_bytes())["binary_sha256"], r.digest(b"\x7fELF"))
            sums = (output / "SHA256SUMS").read_text().splitlines()
            self.assertEqual([line.split("  ")[1] for line in sums], ["BUILD.json", "lintra-desktop"])
            for line in sums:
                value, name = line.split("  ")
                self.assertEqual(value, r.digest((output / name).read_bytes()))
            self.assertEqual(set(files), {"lintra-desktop", "BUILD.json", "SHA256SUMS"})
            with self.assertRaises(FileExistsError):
                r.write_output(output, "lintra-desktop", b"other", {})
            self.assertEqual((output / "lintra-desktop").read_bytes(), b"\x7fELF")

    def rebuild(self, root, during=lambda: None, rebuilt=b"exe"):
        """main() on a real Git checkout; npm and cargo are reduced to their outputs."""
        target = "x86_64-unknown-linux-gnu"

        def run(command, cwd, env=None):
            if command[0] == "cargo":
                exe = root / "clean" / target / "release" / "lintra-desktop"
                exe.parent.mkdir(parents=True)
                exe.write_bytes(rebuilt)
                during()

        with patch.object(r, "ROOT", root / "repo"), patch.object(r, "DESKTOP", root / "repo"), \
                patch.object(r, "run", run), patch.object(r.shutil, "which", return_value=sys.executable), \
                patch.dict(r.os.environ), contextlib.redirect_stdout(io.StringIO()):
            r.os.environ.pop("GITHUB_SHA", None)
            r.os.environ.update(self.environment)
            r.main(["--target", target, "--artifact", str(root / "lintra-desktop"),
                    "--clean-dir", str(root / "clean"), "--output", str(root / "out")])
        return json.loads((root / "out" / "BUILD.json").read_bytes())

    def checkout(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        root = Path(temporary.name)
        (root / "lintra-desktop").write_bytes(b"exe")
        (root / "repo" / "dist").mkdir(parents=True)
        (root / "repo" / "dist" / "index.html").write_bytes(b"<html>")
        (root / "repo" / ".gitignore").write_bytes(b"dist/\n")
        (root / "repo" / "main.rs").write_bytes(b"fn main() {}\n")
        self.environment = {}
        self.git(root, "init", "-q")
        self.git(root, "add", "-A")
        self.git(root, "commit", "-q", "-m", "sources")
        return root, self.git(root, "rev-parse", "HEAD")

    @staticmethod
    def git(root, *arguments):
        return subprocess.check_output(["git", "-c", "user.name=t", "-c", "user.email=t@invalid", "-c", "commit.gpgsign=false",
                                        "-c", "core.hooksPath=/dev/null", "-C", str(root / "repo"), *arguments], text=True).strip()

    @unittest.skipUnless(shutil.which("cargo") and shutil.which("rustc"), "BUILD.json records the toolchain")
    def test_a_clean_checkout_is_attributed_to_its_commit(self):
        root, head = self.checkout()
        self.environment = {"GITHUB_SHA": head}
        build = self.rebuild(root)
        self.assertEqual((build["source_sha"], build["reproducible"]), (head, True))

    def test_sources_that_no_commit_describes_get_no_receipt(self):
        def edit(root):
            (root / "repo" / "main.rs").write_bytes(b"fn main() { changed() }\n")

        def add(root):
            (root / "repo" / "new").mkdir()
            (root / "repo" / "new" / "module.rs").write_bytes(b"")

        def commit(root):
            edit(root)
            self.git(root, "commit", "-q", "-am", "moved")

        for change in (edit, add):
            with self.subTest(change=change.__name__, when="before"):
                root, _ = self.checkout()
                change(root)
                with self.assertRaisesRegex(ValueError, "not those of a commit"):
                    self.rebuild(root)
                self.assertFalse((root / "clean").exists() or (root / "out").exists())
        for change, reason in ((edit, "not those of a commit"), (commit, "HEAD moved")):
            with self.subTest(change=change.__name__, when="during the rebuild"):
                root, _ = self.checkout()
                with self.assertRaisesRegex((ValueError, RuntimeError), reason):
                    self.rebuild(root, during=lambda: change(root))
                self.assertFalse((root / "out").exists())
        with self.subTest("another commit than the CI's"):
            root, _ = self.checkout()
            self.environment = {"GITHUB_SHA": "0" * 40}
            with self.assertRaisesRegex(ValueError, "GITHUB_SHA"):
                self.rebuild(root)

    def test_different_bytes_keep_the_not_reproducible_verdict(self):
        root, _ = self.checkout()
        with self.assertRaisesRegex(RuntimeError, "reproducibility gate failed: lengths 3/3, first difference at 0x2"):
            self.rebuild(root, rebuilt=b"exX")
        self.assertFalse((root / "out").exists())

    def test_refusals_happen_before_any_build(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            exe = root / "lintra-desktop"
            exe.write_bytes(b"x")
            (root / "exists").mkdir()
            cases = {
                "wrong name for the target": ["--target", "x86_64-pc-windows-msvc", "--artifact", str(exe),
                                              "--clean-dir", str(root / "c"), "--output", str(root / "o")],
                "clean dir exists": ["--target", "x86_64-unknown-linux-gnu", "--artifact", str(exe),
                                     "--clean-dir", str(root / "exists"), "--output", str(root / "o")],
                "output exists": ["--target", "x86_64-unknown-linux-gnu", "--artifact", str(exe),
                                  "--clean-dir", str(root / "c"), "--output", str(root / "exists")],
            }
            with patch.object(r.subprocess, "run") as build:
                for name, argv in cases.items():
                    with self.subTest(name), self.assertRaises(ValueError):
                        r.main(argv)
                build.assert_not_called()
            with self.assertRaises(SystemExit):
                r.main(["--target", "x86_64-pc-windows-gnu", "--artifact", str(exe),
                        "--clean-dir", str(root / "c"), "--output", str(root / "o")])


if __name__ == "__main__":
    unittest.main()
