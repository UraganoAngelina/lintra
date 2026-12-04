"""Check the resolved Cargo graph of the products: no Slint anywhere.

T-MIG-P9-04 removed the Slint desktop adapter (archived in the tags
ui-v0.1.1-rc.1 and slint-legacy-final). The workspace has the core/CLI
package only; neither its resolved graph nor the separate lock of the Tauri
desktop app may contain a Slint package. An unresolved graph is an error,
never evidence that GUI packages are absent.
"""
import json
from pathlib import Path
import re
import subprocess

DESKTOP_LOCK = Path(__file__).resolve().parents[1] / "apps/lintra-desktop/src-tauri/Cargo.lock"


def decode_metadata(output):
    """Cargo emits UTF-8 JSON regardless of the Windows console code page."""
    return json.loads(output.decode("utf-8"))


def is_slint(name):
    return name == "slint" or name.startswith(("slint-", "i-slint-"))


def check(metadata):
    packages = {p["id"]: p for p in metadata["packages"]}
    members = {packages[key]["name"]: key for key in metadata["workspace_members"]}
    if set(members) != {"lintra"}:
        raise ValueError("expected exactly the core/CLI workspace member")
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    pending, visited = [members["lintra"]], set()
    while pending:
        key = pending.pop()
        if key in visited:
            continue
        visited.add(key)
        pending.extend(nodes[key]["dependencies"])
    for package in packages.values():
        if is_slint(package["name"]):
            raise ValueError(f"Slint package in the product graph: {package['name']}")


def check_desktop_lock(text):
    """The Tauri app has its own lock: every [[package]] name is checked."""
    names = re.findall(r'^name = "([^"]+)"$', text, re.M)
    if not names:
        raise ValueError("desktop lock lists no packages")
    slint = sorted({name for name in names if is_slint(name)})
    if slint:
        raise ValueError(f"Slint package in the desktop lock: {', '.join(slint)}")


if __name__ == "__main__":
    # Qualify the actual native build graph. Unfiltered metadata also downloads
    # unrelated Apple/Android packages; Linux and MSVC each run this guard in CI.
    compiler = subprocess.run(
        ["rustc", "-vV"], check=True, capture_output=True, text=True, encoding="utf-8",
    ).stdout
    host = next(line.removeprefix("host: ") for line in compiler.splitlines()
                if line.startswith("host: "))
    result = subprocess.run(
        ["cargo", "metadata", "--locked", "--all-features", "--format-version", "1",
         "--filter-platform", host],
        check=True, stdout=subprocess.PIPE,
    )
    check(decode_metadata(result.stdout))
    check_desktop_lock(DESKTOP_LOCK.read_text(encoding="utf-8"))
    print("workspace members verified; no Slint package in the core/CLI graph or the desktop lock")
