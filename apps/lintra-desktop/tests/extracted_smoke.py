"""T-MIG-P8-07: smoke of the extracted CI desktop artifact and negative cases, per OS.

Usage: python extracted_smoke.py <artifact.zip> <zip sha256 reported by Actions> <result.json>
       python extracted_smoke.py --self-test

Personal evidence on CachyOS and on the Windows 11 VM (standard account, no
admin), not a CI gate. The artifact is the zip Actions serves for the
desktop.yml upload of T-MIG-P8-06: exactly the executable, BUILD.json and
SHA256SUMS. Steps, each recorded in result.json:
1. the zip's digest equals the one Actions reported; otherwise the zip is
   refused before anything is extracted or started (the SHA256SUMS inside the
   zip cannot vouch for the zip itself);
2. it is extracted into a new folder whose name has spaces and accented
   letters; only those three regular files are accepted (no folders, no
   other names, no path traversal);
3. SHA256SUMS lists exactly the other two files with matching digests and
   BUILD.json names the same executable digest;
4. smoke: tests/native_smoke.py, the CI harness, on the extracted executable;
5. the OS and the WebView runtime version are recorded;
6. negative, tampered artifact: a copy with one flipped byte must fail step 3;
7. negative, missing runtime: on Linux WebKit is masked in a private mount
   namespace (scripts/tauri_runtime_missing_library.py); on Windows
   WEBVIEW2_BROWSER_EXECUTABLE_FOLDER points to an empty folder. The app must
   end non-zero within the timeout, without the READY ack, and on Windows no
   EdgeUpdate process may appear (no online repair).
The extraction folder is removed afterwards; the process exits non-zero if
any expectation fails.
"""
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
import zipfile

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
EXECUTABLES = {"lintra-desktop", "lintra-desktop.exe"}
FOLDER_PREFIX = "Lintra prova àè "  # spaces and non-ASCII in the extraction path
WINDOWS = sys.platform == "win32"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def extract(archive, destination):
    """Accept exactly one executable, BUILD.json and SHA256SUMS as regular top-level files."""
    with zipfile.ZipFile(archive) as bundle:
        entries = bundle.infolist()
        names = [entry.filename for entry in entries]
        executables = [name for name in names if name in EXECUTABLES]
        if (len(names) != 3 or len(set(names)) != 3 or len(executables) != 1
                or set(names) != {executables[0], "BUILD.json", "SHA256SUMS"}
                or any(entry.is_dir() for entry in entries)):
            raise ValueError(f"unexpected artifact inventory: {names}")
        for entry in entries:
            (destination / entry.filename).write_bytes(bundle.read(entry))
    return destination / executables[0]


def verify(folder):
    """SHA256SUMS covers exactly the other files; BUILD.json agrees with the executable."""
    files = sorted(p.name for p in folder.iterdir())
    executables = [name for name in files if name in EXECUTABLES]
    if len(executables) != 1 or set(files) != {executables[0], "BUILD.json", "SHA256SUMS"}:
        raise ValueError(f"unexpected files: {files}")
    listed = {}
    for line in (folder / "SHA256SUMS").read_text(encoding="ascii").splitlines():
        value, separator, name = line.partition("  ")
        if not separator or name in listed:
            raise ValueError(f"malformed SHA256SUMS line: {line!r}")
        listed[name] = value
    if set(listed) != set(files) - {"SHA256SUMS"}:
        raise ValueError(f"SHA256SUMS lists {sorted(listed)}")
    for name, value in listed.items():
        if digest((folder / name).read_bytes()) != value:
            raise ValueError(f"digest mismatch: {name}")
    build = json.loads((folder / "BUILD.json").read_text(encoding="utf-8"))
    if build.get("binary_sha256") != listed[executables[0]] or build.get("product") != "desktop":
        raise ValueError("BUILD.json does not describe this executable")
    return build


def webview_version():
    if WINDOWS:
        import winreg
        key = r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
        for root, name in ((winreg.HKEY_LOCAL_MACHINE, "HKLM"), (winreg.HKEY_CURRENT_USER, "HKCU")):
            try:
                with winreg.OpenKey(root, key.replace("WOW6432Node\\", "") if name == "HKCU" else key) as handle:
                    return {"runtime": "WebView2", "version": winreg.QueryValueEx(handle, "pv")[0], "registry": name}
            except OSError:
                continue
        return {"runtime": "WebView2", "version": None}
    for command in (["pacman", "-Q", "webkit2gtk-4.1"], ["dpkg-query", "-W", "libwebkit2gtk-4.1-0"]):
        try:
            return {"runtime": "WebKitGTK", "version": subprocess.check_output(command, text=True).strip()}
        except (OSError, subprocess.CalledProcessError):
            continue
    return {"runtime": "WebKitGTK", "version": None}


def os_description():
    if WINDOWS:
        version = sys.getwindowsversion()
        return {"system": "Windows", "release": platform.release(), "build": version.build,
                "edition": platform.win32_edition(), "machine": platform.machine()}
    release = dict(line.split("=", 1) for line in Path("/etc/os-release").read_text().splitlines() if "=" in line)
    return {"system": "Linux", "distribution": release.get("PRETTY_NAME", "").strip('"'),
            "kernel": platform.release(), "machine": platform.machine(),
            "session": os.environ.get("XDG_SESSION_TYPE"), "desktop": os.environ.get("XDG_CURRENT_DESKTOP")}


def edge_update_pids():
    output = subprocess.run(["tasklist", "/FO", "CSV", "/NH"], capture_output=True, text=True).stdout
    return {line.split('","')[1] for line in output.splitlines() if "edgeupdate" in line.lower()}


def missing_runtime(executable, scratch):
    """The app must fail cleanly without its WebView runtime."""
    if not WINDOWS:
        result = subprocess.run([sys.executable, str(REPO / "scripts" / "tauri_runtime_missing_library.py"), str(executable)],
                                capture_output=True, text=True, timeout=60)
        return {"method": "WebKit masked in a private mount namespace", "exit_code": result.returncode,
                "output": result.stdout + result.stderr, "passed": result.returncode == 0}
    empty = scratch / "empty webview2 runtime"
    empty.mkdir()
    env = dict(os.environ, WEBVIEW2_BROWSER_EXECUTABLE_FOLDER=str(empty))
    before = edge_update_pids()
    try:
        result = subprocess.run([str(executable), "--smoke-test"], env=env, cwd=scratch,
                                capture_output=True, text=True, timeout=60)
        exit_code, stdout, stderr, hung = result.returncode, result.stdout, result.stderr, False
    except subprocess.TimeoutExpired as expired:
        exit_code, hung = None, True
        stdout = (expired.stdout or b"").decode(errors="replace") if isinstance(expired.stdout, bytes) else (expired.stdout or "")
        stderr = (expired.stderr or b"").decode(errors="replace") if isinstance(expired.stderr, bytes) else (expired.stderr or "")
    new_updaters = sorted(edge_update_pids() - before)
    passed = not hung and exit_code not in (0, None) and "LINTRA_DESKTOP_READY" not in stdout and not new_updaters
    return {"method": "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER set to an empty folder", "exit_code": exit_code,
            "hung_60s": hung, "stdout": stdout, "stderr": stderr, "new_edgeupdate_processes": new_updaters,
            "passed": passed}


def run(archive, expected, output):
    # The filesystem decides, so links and other spellings of the zip count too.
    if output.exists() and output.samefile(archive):
        raise ValueError(f"the result file is the artifact itself: {output}")
    record = {"artifact": archive.name}
    data = archive.read_bytes()
    record["zip_sha256"] = digest(data)
    record["zip_digest_matches_actions"] = record["zip_sha256"] == expected.removeprefix("sha256:")
    if not record["zip_digest_matches_actions"]:
        record.update(rejected_before_extraction=True, passed=False)
        output.write_text(json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print("EXTRACTED_SMOKE_FAIL zip digest differs from Actions", flush=True)
        return 1
    record.update(os=os_description(), webview=webview_version())
    scratch = Path(tempfile.mkdtemp(prefix=FOLDER_PREFIX))
    try:
        folder = scratch / "artifact"
        folder.mkdir()
        executable = extract(archive, folder)
        build = verify(folder)
        record.update(extraction_path=str(folder), binary_sha256=build["binary_sha256"],
                      source_sha=build["source_sha"], ci_run=build["ci_run"].get("GITHUB_RUN_ID"))
        if not WINDOWS:
            executable.chmod(0o755)  # zip from Actions does not keep the mode
        smoke = subprocess.run([sys.executable, str(HERE / "native_smoke.py"), str(executable)],
                               capture_output=True, text=True, timeout=120)
        record["smoke"] = {"exit_code": smoke.returncode, "output": smoke.stdout + smoke.stderr,
                           "passed": smoke.returncode == 0 and "NATIVE_DESKTOP_SMOKE_PASS" in smoke.stdout}
        tampered = scratch / "tampered"
        shutil.copytree(folder, tampered)
        target = tampered / executable.name
        bytes_ = bytearray(target.read_bytes())
        bytes_[len(bytes_) // 2] ^= 0xFF
        target.write_bytes(bytes(bytes_))
        try:
            verify(tampered)
            record["tampered"] = {"rejected": False, "passed": False}
        except ValueError as error:
            record["tampered"] = {"rejected": True, "error": str(error), "passed": True}
        record["missing_runtime"] = missing_runtime(executable, scratch)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    record["extraction_folder_removed"] = not scratch.exists()
    record["passed"] = all([record["zip_digest_matches_actions"], record["smoke"]["passed"],
                            record["tampered"]["passed"], record["missing_runtime"]["passed"],
                            record["extraction_folder_removed"]])
    output.write_text(json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print("EXTRACTED_SMOKE_PASS" if record["passed"] else "EXTRACTED_SMOKE_FAIL", flush=True)
    return 0 if record["passed"] else 1


def self_test():
    """Inventory and checksum rules on synthetic artifacts; no executable is run."""
    def build_set(folder, exe=b"MZ-binary"):
        files = {"lintra-desktop.exe": exe,
                 "BUILD.json": json.dumps({"product": "desktop", "binary_sha256": digest(exe)}).encode()}
        files["SHA256SUMS"] = "".join(f"{digest(v)}  {k}\n" for k, v in sorted(files.items())).encode()
        for name, value in files.items():
            (folder / name).write_bytes(value)
        return files

    with tempfile.TemporaryDirectory(prefix=FOLDER_PREFIX) as temporary:
        root = Path(temporary)
        good = root / "good"
        good.mkdir()
        files = build_set(good)
        assert verify(good)["product"] == "desktop"
        cases = {
            "extra file": lambda d: (d / "notes.txt").write_bytes(b"x"),
            "missing executable": lambda d: (d / "lintra-desktop.exe").unlink(),
            "changed executable": lambda d: (d / "lintra-desktop.exe").write_bytes(b"MZ-other"),
            "BUILD.json for another binary": lambda d: (d / "BUILD.json").write_bytes(
                json.dumps({"product": "desktop", "binary_sha256": "0" * 64}).encode()),
            "duplicated SHA256SUMS line": lambda d: (d / "SHA256SUMS").write_bytes(
                (d / "SHA256SUMS").read_bytes() * 2),
        }
        for name, mutate in cases.items():
            folder = root / name.replace(" ", "-")
            shutil.copytree(good, folder)
            mutate(folder)
            try:
                verify(folder)
            except (ValueError, FileNotFoundError):
                continue
            raise AssertionError(f"accepted: {name}")
        bad_zips = {
            "path traversal": {"../lintra-desktop.exe": b"x", "BUILD.json": b"{}", "SHA256SUMS": b""},
            "nested folder": {"bin/lintra-desktop.exe": b"x", "BUILD.json": b"{}", "SHA256SUMS": b""},
            "fourth file": dict(files, **{"README": b"x"}),
        }
        for name, content in bad_zips.items():
            archive = root / f"{name.replace(' ', '-')}.zip"
            with zipfile.ZipFile(archive, "w") as bundle:
                for entry, value in content.items():
                    bundle.writestr(entry, value)
            target = root / f"out-{name.replace(' ', '-')}"
            target.mkdir()
            try:
                extract(archive, target)
            except ValueError:
                assert not any(target.iterdir()), f"{name}: files written before refusal"
                continue
            raise AssertionError(f"accepted zip: {name}")
        archive = root / "good.zip"
        with zipfile.ZipFile(archive, "w") as bundle:
            for entry, value in files.items():
                bundle.writestr(entry, value)
        target = root / "out-good"
        target.mkdir()
        assert extract(archive, target).name == "lintra-desktop.exe" and verify(target)
        # A consistent zip with the wrong external digest: nothing extracted, nothing started.
        def forbidden(*_args, **_kwargs):
            raise AssertionError("extraction or launch after a digest mismatch")
        saved = tempfile.mkdtemp, subprocess.Popen  # every subprocess call goes through Popen
        tempfile.mkdtemp = subprocess.Popen = forbidden
        try:
            assert run(archive, "sha256:" + "0" * 64, root / "mismatch.json") == 1
        finally:
            tempfile.mkdtemp, subprocess.Popen = saved
        record = json.loads((root / "mismatch.json").read_text(encoding="utf-8"))
        assert record["rejected_before_extraction"] and not record["passed"] and "smoke" not in record
    print("EXTRACTED_SMOKE_SELF_TEST_PASS", flush=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    elif len(sys.argv) == 4:
        sys.exit(run(Path(sys.argv[1]).resolve(strict=True), sys.argv[2], Path(sys.argv[3])))
    else:
        sys.exit(__doc__)
