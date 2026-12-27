"""T-MIG-P7-04: SHA-256 manifest of the measured inputs and schemas.

Usage:
  python3 tests/perf_manifest.py write <inputs-dir> <manifest.json>
  python3 tests/perf_manifest.py check <inputs-dir> <manifest.json>

Covers every file under <inputs-dir> (the CAD-shaped schemas/ and
reference-data/, cad-<pct>/ and stress-*.txt, written once by the ignored test
perf_write_inputs_for_the_direct_call) and the SYNTHETIC bundle files the
stress scenarios use: the CLI and the native desktop read them as an external
bundle, only the Rust test build compiles them in. `check` exits 1 on any added, missing or
changed file: run it before and after each measured path so a receipt can
claim the very bytes listed here. Hashing happens outside every timed span.
"""
import hashlib
import json
from pathlib import Path
import sys

SYNTHETIC = Path(__file__).resolve().parents[3] / "bundles/synthetic"


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as file:
        while block := file.read(1 << 20):
            digest.update(block)
    return digest.hexdigest()


def manifest(inputs):
    files = {}
    for root, prefix in ((inputs, "inputs"), (SYNTHETIC, "synthetic")):
        for path in sorted(p for p in root.rglob("*") if p.is_file()):
            files[f"{prefix}/{path.relative_to(root)}"] = {"bytes": path.stat().st_size, "sha256": sha256(path)}
    return {"format": "lintra.p7-04.input-manifest.v1", "files": files}


def main():
    action, inputs, out = sys.argv[1], Path(sys.argv[2]).resolve(strict=True), Path(sys.argv[3])
    current = manifest(inputs)
    if action == "write":
        out.write_text(json.dumps(current, indent=2) + "\n")
        print(f"PERF_MANIFEST_WRITTEN {len(current['files'])} files", flush=True)
        return
    expected = json.loads(out.read_text())
    if current != expected:
        changed = sorted(set(current["files"]) ^ set(expected["files"])
                         | {k for k in current["files"].keys() & expected["files"].keys()
                            if current["files"][k] != expected["files"][k]})
        print(json.dumps({"manifest_mismatch": changed}), flush=True)
        sys.exit(1)
    print(f"PERF_MANIFEST_OK {len(current['files'])} files", flush=True)


if __name__ == "__main__":
    main()
