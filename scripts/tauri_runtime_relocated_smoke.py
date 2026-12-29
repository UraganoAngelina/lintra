"""Run the exact probe outside the checkout with another working directory.

Usage: tauri_runtime_relocated_smoke.py <binary> [<smoke harness>]
The harness defaults to the P1-03 spike's; T-MIG-P8-05 passes the product's
apps/lintra-desktop/tests/native_smoke.py for the real app.
"""
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

exe = Path(sys.argv[1]).resolve(strict=True)
default = Path(__file__).resolve().parents[1] / "spikes/tauri-runtime/tools/native_smoke.py"
smoke = Path(sys.argv[2] if len(sys.argv) > 2 else default).resolve(strict=True)
with tempfile.TemporaryDirectory(prefix="lintra-relocated-probe-", dir="/tmp") as rt:
    copied = Path(rt) / exe.name
    shutil.copy2(exe, copied)
    # Not assert: python -O removes it.
    if hashlib.sha256(copied.read_bytes()).digest() != hashlib.sha256(exe.read_bytes()).digest():
        sys.exit("The relocated copy differs from the executable")
    subprocess.run([sys.executable, str(smoke), str(copied)], cwd=rt, check=True, timeout=50)
    print("RELOCATED_NATIVE_SMOKE_PASS independent_cwd embedded_assets", flush=True)
