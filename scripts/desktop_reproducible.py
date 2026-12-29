"""T-MIG-P8-06: reproducibility gate, checksums and CI provenance of the desktop executable.

Usage (from the repository root, after the job built the executable):
  python scripts/desktop_reproducible.py --target TRIPLE --artifact PATH --clean-dir DIR --output DIR

The job has already built the frontend (`npm run build`) and the executable with
its RUSTFLAGS, which map the checkout, cargo, rustup and the adapter's target
directory to fixed aliases. This script then:
0. requires a checkout with no change against HEAD (and HEAD = GITHUB_SHA in
   CI), before and after the rebuild: BUILD.json names that commit as the source;
1. rebuilds the frontend and requires an identical dist/ tree;
2. builds the executable again from an empty CARGO_TARGET_DIR (DIR must not
   exist), with the job's RUSTFLAGS plus an alias that maps that directory to
   the same /lintra-build as the job's target directory;
3. requires the two executables to be byte-identical; a difference fails with
   the lengths and the first differing offset, never normalized away;
4. writes OUTPUT (which must not exist) with the executable, BUILD.json
   (source SHA, target, digests, toolchain, runner) and SHA256SUMS.

Scope of the claim: the executable only, same source SHA, toolchain, runner
image and flags. The NSIS installer and the WebView2 redistributable it embeds
are not claimed byte-identical; they are identified by their digests in the
installer receipt (T-MIG-P8-04).
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
DESKTOP = ROOT / "apps" / "lintra-desktop"
TARGETS = {"x86_64-unknown-linux-gnu": "lintra-desktop", "x86_64-pc-windows-msvc": "lintra-desktop.exe"}
TARGET_ALIAS = "/lintra-build"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def tree_digest(directory):
    """One digest over the sorted relative paths and contents of a tree."""
    entries = sorted(p for p in directory.rglob("*") if p.is_file())
    if not entries:
        raise ValueError(f"empty tree: {directory}")
    listing = "".join(f"{digest(p.read_bytes())}  {p.relative_to(directory).as_posix()}\n" for p in entries)
    return digest(listing.encode())


def alias_flags(directory):
    """Remap the lexical and the resolved form (Windows may expand either)."""
    forms = [str(directory)]
    resolved = str(directory.resolve())
    if resolved not in forms:
        forms.append(resolved)
    return [f"--remap-path-prefix={form}={TARGET_ALIAS}" for form in forms]


def rustflags(inherited, clean_dir):
    """The job's flags plus the clean directory's alias, last so it wins over the checkout's."""
    # shortcut: RUSTFLAGS is split on whitespace like cargo does, so job paths
    # with spaces are unsupported; the CI runners' paths have none.
    return [flag for flag in inherited.split() if flag] + alias_flags(clean_dir)


def require_static_crt(target, flags):
    """RUSTFLAGS replaces .cargo/config.toml's MSVC rustflags, so the job must restate +crt-static.

    Without it both compared builds would link the CRT dynamically and still
    match (T-MIG-P8-06 review R1); fail before any build instead.
    """
    if target.endswith("msvc") and "target-feature=+crt-static" not in flags:
        raise ValueError("MSVC RUSTFLAGS must keep -C target-feature=+crt-static (.cargo/config.toml)")


def first_difference(left, right):
    """None when equal, else (len left, len right, first differing offset)."""
    if left == right:
        return None
    offset = next((i for i, (a, b) in enumerate(zip(left, right)) if a != b), min(len(left), len(right)))
    return len(left), len(right), offset


def run(command, cwd, env=None):
    print("+ " + " ".join(command), flush=True)
    subprocess.run(command, cwd=cwd, env=env, check=True)


def version(command):
    return subprocess.check_output(command, text=True).strip()


def source_sha():
    """The commit the checkout really holds; refuse sources that no SHA describes."""
    git = ["git", "-C", str(ROOT)]
    changes = version([*git, "status", "--porcelain", "--untracked-files=all"])
    if changes:
        raise ValueError(f"the sources are not those of a commit; commit them first:\n{changes}")
    head = version([*git, "rev-parse", "HEAD"])
    expected = os.environ.get("GITHUB_SHA") or head
    if head != expected:
        raise ValueError(f"the checkout is at {head}, not at GITHUB_SHA {expected}")
    return head


def write_output(output, binary_name, data, build):
    """BUILD.json and SHA256SUMS next to the exact compared bytes; never overwrite."""
    files = {binary_name: data, "BUILD.json": (json.dumps(build, indent=2, sort_keys=True) + "\n").encode()}
    files["SHA256SUMS"] = "".join(f"{digest(v)}  {k}\n" for k, v in sorted(files.items())).encode()
    output.mkdir(parents=True, exist_ok=False)
    for name, value in files.items():
        with (output / name).open("xb") as handle:
            handle.write(value)
    return files


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--target", required=True, choices=sorted(TARGETS))
    parser.add_argument("--artifact", required=True, type=Path)
    parser.add_argument("--clean-dir", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args(argv)
    artifact = args.artifact.resolve(strict=True)
    if artifact.name != TARGETS[args.target]:
        raise ValueError("artifact name does not match the target")
    if args.clean_dir.exists() or args.output.exists():
        raise ValueError("clean build directory and output must not exist")
    require_static_crt(args.target, os.environ.get("RUSTFLAGS", "").split())
    source = source_sha()
    shipped = artifact.read_bytes()

    dist = DESKTOP / "dist"
    dist_before = tree_digest(dist)
    npm = shutil.which("npm")
    if npm is None:
        raise RuntimeError("npm not found")
    run([npm, "run", "build"], DESKTOP)
    dist_after = tree_digest(dist)
    if dist_after != dist_before:
        raise RuntimeError(f"frontend rebuild differs: dist {dist_before} != {dist_after}")
    print(f"frontend_reproducible=true dist_sha256={dist_after}", flush=True)

    args.clean_dir.mkdir(parents=True)
    env = dict(os.environ, CARGO_TARGET_DIR=str(args.clean_dir),
               CARGO_ENCODED_RUSTFLAGS="\x1f".join(rustflags(os.environ.get("RUSTFLAGS", ""), args.clean_dir)))
    env.pop("RUSTFLAGS", None)
    run(["cargo", "build", "--manifest-path", "src-tauri/Cargo.toml", "--locked", "--release",
         "--target", args.target, "--features", "tauri/custom-protocol"], DESKTOP, env)
    rebuilt = (args.clean_dir / args.target / "release" / TARGETS[args.target]).read_bytes()
    difference = first_difference(shipped, rebuilt)
    if difference:
        raise RuntimeError("clean desktop rebuild differs; reproducibility gate failed: "
                           "lengths %d/%d, first difference at %#x" % difference)
    print(f"reproducible=true target={args.target} binary_sha256={digest(shipped)}", flush=True)

    if source_sha() != source:
        raise RuntimeError("HEAD moved during the rebuild")
    build = {
        "product": "desktop",
        "source_sha": source,
        "target": args.target,
        "binary_sha256": digest(shipped),
        "dist_sha256": dist_after,
        "reproducible": True,
        "claim": "executable only: a clean rebuild of the same source SHA with the same toolchain, "
                 "runner image and flags is byte-identical; installers and the WebView2 "
                 "redistributable are not claimed byte-identical",
        "rustc": version(["rustc", "--version"]),
        "cargo": version(["cargo", "--version"]),
        "node": version([shutil.which("node") or "node", "--version"]),
        "native_os": sys.platform,
        "python": platform.python_version(),
        "ci_run": {key: os.environ.get(key) for key in (
            "GITHUB_REPOSITORY", "GITHUB_WORKFLOW", "GITHUB_RUN_ID", "GITHUB_RUN_ATTEMPT",
            "GITHUB_REF", "RUNNER_OS", "ImageOS", "ImageVersion")},
    }
    write_output(args.output, TARGETS[args.target], shipped, build)
    print(f"desktop_provenance={args.output}", flush=True)


if __name__ == "__main__":
    main()
