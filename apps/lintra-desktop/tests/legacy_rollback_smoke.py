"""T-MIG-P9-02: rollback to the qualified Slint release beside the Tauri app (CachyOS).

Usage: python legacy_rollback_smoke.py <lintra-ui archive .tar.gz> <archive sha256> <lintra-desktop> <result.json>

Personal evidence on the CachyOS desktop, not a CI gate. The archive is the
versioned legacy release qualified in T-P16-08 (lintra-ui 0.1.1-rc.1); its
digest comes from docs/verification/T-P16-08-qualified-archives.json. Steps,
each recorded in result.json:
1. the archive digest equals the qualified one, otherwise nothing is extracted;
2. it is extracted into a new empty folder: exactly the five qualified names,
   regular files only, SHA256SUMS matching every other file and BUILD.json
   naming the same executable digest;
3. `--version` reports BUILD.json's version and source commit;
4. the Tauri app's per-user data (private XDG roots with a synthetic
   resource-budget.json and a sentinel) is hashed; the Tauri app is started
   normally and stays alive while the legacy app runs `--packaging-check`
   and `--packaging-startup-check` (native window and event loop) with the
   same XDG roots: both must succeed, the Tauri process must still be running;
5. afterwards the Tauri data has the same files and hashes, the legacy app
   added nothing under the XDG roots, and the Tauri `--smoke-test` (roll
   forward) prints LINTRA_DESKTOP_READY and exits 0.
Every started process is ended and the folders are removed; the process exits
non-zero if any expectation fails.
"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import time

NAMES = {"BUILD.json", "LICENSE-IBM-PLEX-OFL.txt", "LICENSE-SLINT-ROYALTY-FREE-2.0.md", "SHA256SUMS", "lintra-ui"}


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def tree(root):
    """Relative path -> sha256 of every regular file under root."""
    return {str(p.relative_to(root)): sha256(p) for p in sorted(Path(root).rglob("*")) if p.is_file()}


def main():
    archive, expected, desktop, output = Path(sys.argv[1]), sys.argv[2].lower(), Path(sys.argv[3]).resolve(strict=True), Path(sys.argv[4])
    result = {"archive": archive.name, "passed": False}
    tauri = None
    try:
        result["archive_sha256"] = sha256(archive)
        if result["archive_sha256"] != expected:
            raise AssertionError("archive digest differs from the qualified one: not extracted")
        with tempfile.TemporaryDirectory(prefix="lintra-p9-02-legacy-") as temporary:
            temporary = Path(temporary)
            legacy = temporary / "lintra-ui-0.1.1-rc.1"
            legacy.mkdir()
            with tarfile.open(archive) as tar:
                members = tar.getmembers()
                if {m.name for m in members} != NAMES or not all(m.isreg() for m in members):
                    raise AssertionError(f"unexpected archive entries: {[m.name for m in members]}")
                tar.extractall(legacy, filter="data")
            sums = dict(line.split()[::-1] for line in (legacy / "SHA256SUMS").read_text().splitlines())
            build = json.loads((legacy / "BUILD.json").read_text())
            exe = legacy / "lintra-ui"
            if set(sums) != NAMES - {"SHA256SUMS"} or any(sha256(legacy / n) != d for n, d in sums.items()):
                raise AssertionError("SHA256SUMS does not match the extracted files")
            result["legacy"] = {"executable_sha256": sha256(exe), "build": build}
            if build.get("binary_sha256", sums["lintra-ui"]) != sums["lintra-ui"]:
                raise AssertionError("BUILD.json names another executable")
            version = subprocess.run([str(exe), "--version"], capture_output=True, text=True, timeout=30)
            result["legacy"]["version"] = version.stdout.strip()
            if version.returncode != 0 or version.stdout.strip() != f"lintra-ui {build['version']} (commit {build['source_sha']})":
                raise AssertionError(f"--version does not match BUILD.json: {version.stdout!r}")

            env = os.environ.copy()
            roots = {}
            for key, name in [("XDG_DATA_HOME", "data"), ("XDG_CONFIG_HOME", "config"), ("XDG_CACHE_HOME", "cache")]:
                roots[name] = temporary / name
                roots[name].mkdir(mode=0o700)
                env[key] = str(roots[name])
            config = roots["config"] / "it.lintra.desktop"
            config.mkdir()
            (config / "resource-budget.json").write_text(
                '{ "version": 1, "measurement_source": "Qualifica sintetica T-MIG-P9-02", "input_bytes": null, "reference_bytes": null }\n')
            (config / "qualification-sentinel.txt").write_text("synthetic sentinel of T-MIG-P9-02\n")
            sentinels = {n: sha256(config / n) for n in ("resource-budget.json", "qualification-sentinel.txt")}

            tauri = subprocess.Popen([str(desktop)], env=env, cwd=temporary, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            time.sleep(8)  # window and WebView up, as a user would have it open
            if tauri.poll() is not None:
                raise AssertionError(f"Tauri app exited early: {tauri.returncode}")
            # Every file under the XDG roots outside the Tauri app's own folders.
            # The graphics driver's shader cache is not application data and the
            # WebKit process of the running Tauri app keeps writing it.
            def foreign():
                return sorted(f"{name}/{k}" for name, root in roots.items() for k in tree(root)
                              if not k.startswith(("it.lintra.desktop/", "mesa_shader_cache/")))
            before = foreign()
            checks = {}
            for flag, marker in [("--packaging-check", "ui_self_check=ok"), ("--packaging-startup-check", "ui_native_startup=ok")]:
                run = subprocess.run([str(exe), flag], env=env, cwd=temporary, capture_output=True, text=True, timeout=60)
                checks[flag] = {"exit_code": run.returncode, "stdout": run.stdout.strip(), "stderr": run.stderr.strip()[-400:]}
                if run.returncode != 0 or marker not in run.stdout:
                    raise AssertionError(f"legacy {flag} failed: {checks[flag]}")
            result["legacy"]["checks"] = checks
            result["tauri_alive_during_legacy"] = tauri.poll() is None
            if not result["tauri_alive_during_legacy"]:
                raise AssertionError("Tauri app ended while the legacy app ran")
            tauri.terminate()
            tauri.wait(timeout=30)
            result["tauri_data"] = {"sentinels": sentinels,
                                    "unchanged": all(sha256(config / n) == d for n, d in sentinels.items())}
            if not result["tauri_data"]["unchanged"]:
                raise AssertionError("Tauri per-user data changed")
            result["xdg_foreign_before_legacy"] = before
            result["legacy_files_in_xdg"] = sorted(set(foreign()) - set(before))
            if result["legacy_files_in_xdg"]:
                raise AssertionError("the legacy app wrote under the XDG roots")

            smoke = subprocess.run([str(desktop), "--smoke-test"], env=env, cwd=temporary, capture_output=True, text=True, timeout=45)
            result["tauri_roll_forward"] = {"binary_sha256": sha256(desktop), "exit_code": smoke.returncode, "stdout": smoke.stdout.strip()}
            if smoke.returncode != 0 or smoke.stdout.splitlines().count("LINTRA_DESKTOP_READY") != 1:
                raise AssertionError("Tauri smoke after the legacy run failed")
            if not all(sha256(config / n) == d for n, d in sentinels.items()):
                raise AssertionError("Tauri smoke changed the synthetic data")
        result["passed"] = True
    except Exception as error:  # recorded, then non-zero exit
        result["error"] = f"{type(error).__name__}: {error}"
    finally:
        if tauri is not None and tauri.poll() is None:
            tauri.kill()
            tauri.wait(timeout=10)
        output.write_text(json.dumps(result, indent=2) + "\n")
    print("LEGACY_ROLLBACK_PASS" if result["passed"] else f"LEGACY_ROLLBACK_FAIL {result.get('error')}", flush=True)
    sys.exit(0 if result["passed"] else 1)


if __name__ == "__main__":
    main()
