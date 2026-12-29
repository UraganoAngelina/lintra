"""The desktop runtime probes attest only what they checked, `python -O` included (T-UR-194, T-UR-195).

The scripts run whole, with synthetic processes in place of the application,
bubblewrap and the package manager.
"""
import contextlib
import hashlib
import io
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

REPO = Path(__file__).resolve().parents[2]
NATIVE = REPO / "apps" / "lintra-desktop" / "tests" / "native_smoke.py"
READY = "LINTRA_DESKTOP_READY\n"
LOADER = "app: error while loading shared libraries: libwebkit2gtk-4.1.so.0: file too short\n"


class ProbeTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.exe = self.root / "lintra-desktop"
        self.exe.write_bytes(b"executable")
        self.library = self.root / "hostlibrary"
        self.library.write_bytes(b"library")

    def probe(self, script, *arguments, **patches):
        """The printed text; SystemExit carries the reason of a refusal."""
        resolve, library = Path.resolve, self.library

        def host(path, strict=False):  # The host's WebKit files may be absent.
            return library if "webkit2gtk" in path.as_posix() or path.parent.as_posix() == "/usr/bin" \
                else resolve(path, strict)

        self.printed = io.StringIO()
        with patch.object(sys, "argv", [str(script), str(self.exe), *map(str, arguments)]), \
                patch.object(Path, "resolve", host), patch.multiple(subprocess, **patches), \
                contextlib.redirect_stdout(self.printed):
            runpy.run_path(str(script), run_name="__main__")
        return self.printed.getvalue()

    def refused(self, reason, verdict, *arguments, **patches):
        with self.assertRaisesRegex(SystemExit, reason):
            self.probe(*arguments, **patches)
        self.assertNotIn(verdict, self.printed.getvalue())

    @staticmethod
    def process(code, stdout, effect=lambda: None):
        def run(arguments, **_):
            effect()
            return subprocess.CompletedProcess(arguments, code, stdout, "")
        return run

    def test_the_native_smoke_needs_a_clean_exit_and_one_acknowledgement(self):
        self.assertIn("NATIVE_DESKTOP_SMOKE_PASS", self.probe(NATIVE, run=self.process(0, READY)))
        for code, stdout, reason in ((3, READY, "process failed"), (0, "", "ack"), (0, READY * 2, "ack")):
            with self.subTest(code=code, stdout=stdout):
                self.refused(reason, "SMOKE_PASS", NATIVE, run=self.process(code, stdout))

    @unittest.skipIf(sys.platform == "win32", "the spike smoke works in /tmp")
    def test_the_spike_smoke_is_as_strict(self):
        script = REPO / "spikes" / "tauri-runtime" / "tools" / "native_smoke.py"
        good = 'LINTRA_RUNTIME_RENDER_ACK {"protocol": 1, "width": 918, "height": 498}\n'
        self.assertIn("NATIVE_WAYLAND_SMOKE_PASS", self.probe(script, run=self.process(0, good)))
        for code, stdout, reason in ((3, good, "did not exit"), (0, "", "exactly one"), (0, good * 2, "exactly one"),
                                     (0, good.replace("918", "10"), "unexpected acknowledgment")):
            with self.subTest(code=code, stdout=stdout):
                self.refused(reason, "SMOKE_PASS", script, run=self.process(code, stdout))

    def test_the_missing_library_probe_accepts_only_the_named_loader_failure(self):
        script = REPO / "scripts" / "tauri_runtime_missing_library.py"
        self.assertIn("MISSING_WEBKIT_NEGATIVE_PASS", self.probe(script, run=self.process(127, LOADER)))
        cases = (
            (1, LOADER, lambda: None, "namespace setup"),
            (127, LOADER.replace("webkit2gtk", "other"), lambda: None, "did not name"),
            (127, LOADER + READY, lambda: None, "fallback"),
            (127, LOADER + "LINTRA_RUNTIME_RENDER_ACK {}\n", lambda: None, "fallback"),
            (127, LOADER, lambda: self.library.write_bytes(b"changed"), "library changed"),
        )
        for code, stdout, effect, reason in cases:
            with self.subTest(reason=reason, stdout=stdout):
                self.refused(reason, "NEGATIVE_PASS", script, run=self.process(code, stdout, effect))

    @unittest.skipIf(sys.platform == "win32", "the relocated probe copies to /tmp")
    def test_the_relocated_probe_starts_only_an_identical_copy(self):
        script = REPO / "scripts" / "tauri_runtime_relocated_smoke.py"
        started = []
        self.assertIn("RELOCATED_NATIVE_SMOKE_PASS",
                      self.probe(script, NATIVE, run=self.process(0, "", lambda: started.append(1))))
        with patch("shutil.copy2", lambda source, target: Path(target).write_bytes(b"different")):
            self.refused("copy differs", "SMOKE_PASS", script, NATIVE,
                         run=self.process(0, "", lambda: started.append(2)))
        self.assertEqual(started, [1])

    @unittest.skipUnless(sys.platform == "linux", "the inventory reads /etc/os-release")
    def test_the_runtime_profile_is_created_once(self):
        script = REPO / "scripts" / "tauri_runtime_inventory.py"
        profile = self.root / "profile.json"

        def commands(concurrent=None):
            def output(arguments, **_):
                if arguments[0] == "ldd":
                    return f"\tlibc.so.6 => {self.library} (0x1)\n"
                if arguments[0] == "readelf" and concurrent is not None:
                    profile.write_bytes(concurrent)  # The other collection publishes first.
                if arguments[:2] == ("pacman", "-Qo"):
                    return "".join(f"{path} is owned by webkit 1-1\n" for path in arguments[3:])
                return "Licenses        : MIT\n"
            return output

        report = json.loads(self.probe(script, profile, check_output=commands()))
        self.assertEqual(report["profile_sha256"], hashlib.sha256(profile.read_bytes()).hexdigest())
        self.assertEqual(json.loads(profile.read_bytes())["binary_sha256"], report["binary_sha256"])
        for concurrent in (None, b"the first receipt"):
            with self.subTest(concurrent=concurrent):
                before = concurrent or profile.read_bytes()
                if concurrent:
                    profile.unlink()
                with self.assertRaises(FileExistsError):
                    self.probe(script, profile, check_output=commands(concurrent))
                self.assertEqual(profile.read_bytes(), before)
                self.assertEqual(self.printed.getvalue(), "")

    @unittest.skipIf(sys.flags.optimize, "this is the optimized run")
    def test_the_same_holds_in_optimized_python(self):
        result = subprocess.run([sys.executable, "-O", str(Path(__file__).resolve())],
                                capture_output=True, timeout=60)
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
