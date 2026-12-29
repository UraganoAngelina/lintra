"""Capture only this synthetic probe's window on the personal Hyprland host.

The child GUI is owned and joined by this foreground harness. Other desktop
windows are neither printed nor captured: the compositor copies the surface of
the child's window, not a region of the screen, so a window above it or a focus
change cannot enter the image. Requires already installed hyprctl and grim 1.5
or later (-T); without that capture nothing is saved. Neither is a product
dependency or a portable GUI test runner.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import select
import subprocess
import sys
import tempfile
import time


def hypr_json(command):
    return json.loads(subprocess.check_output(["hyprctl", "-j", command]))


exe = Path(sys.argv[1]).resolve(strict=True)
output = Path(sys.argv[2]).resolve()
if output.exists():
    sys.exit("Do not overwrite capture evidence")
print("binary_sha256", hashlib.sha256(exe.read_bytes()).hexdigest(), flush=True)

with tempfile.TemporaryDirectory(prefix="lintra-native-capture-", dir="/tmp") as rt:
    env = os.environ.copy()
    for variable, dirname in [
        ("XDG_DATA_HOME", "data"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"),
    ]:
        dest = Path(rt) / dirname
        dest.mkdir(mode=0o700)
        env[variable] = str(dest)
    env["GDK_BACKEND"] = "wayland"
    process = subprocess.Popen(
        [str(exe)], env=env, stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT, text=True,
    )
    try:
        deadline = time.monotonic() + 30
        acknowledged = False
        while time.monotonic() < deadline and process.poll() is None:
            ready, _, _ = select.select([process.stdout], [], [], 0.5)
            if not ready:
                continue
            line = process.stdout.readline()
            print(line, end="", flush=True)
            if line.startswith("LINTRA_RUNTIME_RENDER_ACK "):
                acknowledged = True
                break
        # Not assert below: python -O removes it.
        if not acknowledged:
            sys.exit("No actual native render acknowledgment")
        # Filter before reporting anything: never log other application titles.
        clients = [w for w in hypr_json("clients") if w.get("pid") == process.pid]
        if len(clients) != 1:
            sys.exit("Expected one window owned by the probe process")
        window = clients[0]
        width, height = window["size"]
        if (window["title"] != "Lintra · Verifica runtime" or not re.fullmatch(r"0x[0-9a-fA-F]+", window["address"])
                or not re.fullmatch(r"[0-9a-fA-F]+", window.get("stableId", "")) or width < 640 or height < 480):
            sys.exit("The probe's window is not the expected one")
        address = json.dumps("address:" + window["address"])
        # Hyprland 0.57 uses Lua dispatchers; old focuswindow/closewindow syntax
        # is rejected. The validated address confines both calls to our child.
        subprocess.run([
            "hyprctl", "dispatch", f"hl.dsp.focus({{window = {address}}})",
        ], check=True)
        time.sleep(0.4)
        image = subprocess.run(["grim", "-T", window["stableId"], "-"], check=True, stdout=subprocess.PIPE).stdout
        with output.open("xb") as handle:
            handle.write(image)
        print("capture", json.dumps({
            "class": window["class"], "title": window["title"],
            "size": [width, height], "sha256": hashlib.sha256(image).hexdigest(),
        }), flush=True)
        subprocess.run([
            "hyprctl", "dispatch", f"hl.dsp.window.close({{window = {address}}})",
        ], check=True)
        remaining, _ = process.communicate(timeout=10)
        print(remaining, end="", flush=True)
        if process.returncode != 0:
            sys.exit(f"The probe exited with {process.returncode}")
    finally:
        if process.poll() is None:
            process.terminate()
            process.communicate(timeout=10)
