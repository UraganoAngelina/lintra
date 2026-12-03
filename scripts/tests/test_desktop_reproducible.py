"""T-MIG-P8-06: rules of scripts/desktop_reproducible.py on synthetic inputs.

No cargo or npm: flag ordering, the byte comparison, the dist digest, the
provenance files and the refusals are exercised on hand-made data, so these
tests run with the other script tests on Linux and Windows. The real gate runs
in both desktop.yml jobs.
"""
import importlib.util
import json
from pathlib import Path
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
                    patch.object(r.subprocess, "run") as build, self.assertRaises(ValueError):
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
