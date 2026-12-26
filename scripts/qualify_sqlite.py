"""Build/run the real bundled SQLite harness and apply existing artifact gates.

The helper is not distributed. Its optimized executable actually calls SQLite,
so dead-code removal in the CLI cannot hide a system SQLite runtime dependency.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess


def source_hash(repo):
    """Bind measurements to stable compilation inputs, including a dirty tree."""
    paths = subprocess.check_output(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"], cwd=repo,
    ).split(b"\0")
    digest = hashlib.sha256()
    # build.rs embeds HEAD, so a commit during the run changes a build input.
    digest.update(subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo).strip() + b"\0")
    for encoded in sorted(set(paths)):
        if not encoded:
            continue
        name = os.fsdecode(encoded)
        if (name in {"Cargo.toml", "Cargo.lock", "build.rs", "rust-toolchain.toml",
                     ".cargo/config.toml", "scripts/qualify_sqlite.py",
                     "xtask/Cargo.toml", "xtask/Cargo.lock"}
                or name.startswith(("src/", "benches/", "bundles/embedded/", "bundles/synthetic/", "xtask/src/"))):
            digest.update(encoded + b"\0")
            digest.update(hashlib.sha256((repo / name).read_bytes()).digest())
    return digest.hexdigest()


def check(report, smoke):
    """Refuse a report that is not the matrix requested, whole (T-UR-144)."""
    mode, volumes = ("smoke", [1000]) if smoke else ("qualification", [10_000, 100_000, 300_000])
    measurements = report.get("measurements") or []
    found = [item.get("identities") for item in measurements]
    if report.get("mode") != mode or found != volumes:
        raise RuntimeError(f"SQLite {mode} requires volumes {volumes}, the report has"
                           f" {report.get('mode')} {found}")
    if not smoke and report.get("optimized") is not True:
        raise RuntimeError("SQLite qualification requires an optimized build")
    for item in measurements:
        values = {**item, **{f"restart.{key}": value for key, value in (item.get("restart") or {}).items()}}
        for name in ("prepare_seconds", "commit_seconds", "lookup_p50_ns", "lookup_p95_ns", "lookup_max_ns",
                     "peak_bytes_total", "database_bytes", "lookup_plan", "indexed_sql_mean_seconds",
                     "unindexed_sql_mean_seconds", "contention_reject_seconds",
                     "contention_retry_commit_seconds", "restart.reopen_seconds", "restart.peak_bytes",
                     "restart.recovered_samples"):
            if values.get(name) in (None, []):
                raise RuntimeError(f"SQLite {mode}: {name} is missing for {item['identities']} identities")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", required=True)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--smoke", action="store_true")
    args = parser.parse_args()
    repo = Path(__file__).resolve().parent.parent
    output = args.output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    before = source_hash(repo)
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repo,
                                     encoding="utf-8").strip()
    dirty = bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=repo))
    build_env = os.environ.copy()
    encoded = build_env.get("CARGO_ENCODED_RUSTFLAGS")
    if encoded is not None:
        flags = encoded.split("\x1f")
    else:
        target_flags = "CARGO_TARGET_" + args.target.upper().replace("-", "_") + "_RUSTFLAGS"
        flags = build_env.get("RUSTFLAGS", build_env.get(target_flags, "")).split()
    # Same required remappings and static MSVC CRT as the shipping release recipe.
    home = Path.home()
    for path, replacement in [(repo, "/lintra"),
                              (Path(os.environ.get("CARGO_HOME", home / ".cargo")), "/cargo"),
                              (Path(os.environ.get("RUSTUP_HOME", home / ".rustup")), "/rustup")]:
        for spelling in {str(path), str(path.resolve())}:
            flags.append(f"--remap-path-prefix={spelling}={replacement}")
    if args.target.endswith("msvc"):
        flags.extend(["-C", "target-feature=+crt-static", "-C", "link-arg=/Brepro"])
    build_env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    command = ["cargo", "bench", "--bench", "persistence", "--no-run", "--locked",
               "--target", args.target, "--message-format=json"]
    if args.offline:
        command.append("--offline")
    result = subprocess.run(command, cwd=repo, env=build_env, check=True,
                            stdout=subprocess.PIPE, encoding="utf-8")
    executable = None
    for line in result.stdout.splitlines():
        message = json.loads(line)
        if (message.get("reason") == "compiler-artifact"
                and message.get("target", {}).get("name") == "persistence"
                and message.get("executable")):
            executable = message["executable"]
    if executable is None:
        raise RuntimeError("Cargo did not identify the SQLite qualification executable")
    verify = ["cargo", "xtask", "verify-artifact", "--target", args.target,
              "--artifact", executable]
    if args.offline:
        verify.append("--offline")
    gate = subprocess.run(verify, cwd=repo, check=True, stdout=subprocess.PIPE,
                          encoding="utf-8")
    print(gate.stdout, end="")
    command = [executable, "--output", str(output)]
    if args.smoke:
        command.append("--smoke")
    subprocess.run(command, cwd=repo, check=True)
    after = source_hash(repo)
    if after != before:
        raise RuntimeError("compilation inputs changed during qualification; repeat on stable source")
    report = json.loads(output.read_text(encoding="utf-8"))
    check(report, args.smoke)
    report["target"] = args.target
    report["rustc"] = subprocess.check_output(["rustc", "-Vv"], cwd=repo,
                                               encoding="utf-8").strip()
    if args.target.endswith("linux-gnu"):
        report["filesystem"] = subprocess.check_output(
            ["stat", "--file-system", "--format=%T", str(repo)], encoding="utf-8",
        ).strip()
    elif args.target.endswith("msvc"):
        # The measured adapter has actually enforced fixed local NTFS via
        # GetVolumeInformationW; this is not inferred just from the OS name.
        report["filesystem"] = "NTFS (verified by adapter)"
    report["artifact_gate"] = gate.stdout.strip()
    report["executable_sha256"] = hashlib.sha256(Path(executable).read_bytes()).hexdigest()
    report["commit"] = commit
    report["working_tree_dirty"] = dirty
    report["source_sha256_before"] = before
    report["source_sha256_after"] = after
    output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
