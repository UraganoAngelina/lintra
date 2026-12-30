"""The Program Files manifests of the Windows probes cover hidden files too (T-UR-200)."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
PROBES = ("spikes/tauri-runtime/qualification/windows-desktop-probe.ps1", "apps/lintra-desktop/tests/windows_installer_probe.ps1")
# Started from PowerShell 7, as in CI, Windows PowerShell 5.1 inherits its module path and cannot load its own Get-FileHash.
ENV = {name: value for name, value in os.environ.items() if name.upper() != "PSMODULEPATH"}


@unittest.skipUnless(shutil.which("powershell"), "the probes are written for Windows PowerShell 5.1")
class ManifestTests(unittest.TestCase):
    def test_a_hidden_file_changes_the_manifest(self):
        for probe in PROBES:
            source = (ROOT / probe).read_text(encoding="utf-8")
            function = re.search(r"^    function Get-InstallManifest \{\n.*?^    \}\n", source, re.M | re.S)[0]
            with self.subTest(probe), tempfile.TemporaryDirectory() as temporary:
                folder = Path(temporary) / "nested"
                folder.mkdir()
                (folder / "visible.txt").write_bytes(b"1")

                def manifest():
                    script = f"$installRoot = '{temporary}'\n{function}\nGet-InstallManifest"
                    done = subprocess.run(["powershell", "-NoProfile", "-NonInteractive", "-Command", script],
                                          capture_output=True, text=True, timeout=120, env=ENV)
                    self.assertTrue(done.returncode == 0 and done.stdout, done.stderr)
                    return done.stdout.splitlines()

                def hide(content):
                    hidden = folder / ".hidden"
                    hidden.unlink(missing_ok=True)
                    hidden.write_bytes(content)
                    if os.name == "nt":
                        subprocess.run(["attrib", "+h", str(hidden)], check=True)

                bare = manifest()
                hide(b"1")
                added = manifest()
                self.assertEqual((len(bare), len(added)), (1, 2))
                self.assertEqual(manifest(), added)
                hide(b"2")
                self.assertNotEqual(manifest(), added)


if __name__ == "__main__":
    unittest.main()
