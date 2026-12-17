#!/usr/bin/env python3
"""Run one PowerShell script on the Windows 11 VM over SSH and keep the record.

Usage: vmrun.py ALIAS NAME SCRIPT_FILE
Writes evidence/NAME.json with time, alias, script, exit code, stdout and
stderr (as the T-MIG-P1-02 records), prints stdout and exits with the remote
exit code. The script travels as -EncodedCommand, so no shell quoting applies.
"""
import base64, datetime, json, pathlib, subprocess, sys

alias, name, script_file = sys.argv[1:4]
script = "$ProgressPreference = 'SilentlyContinue'\n" + pathlib.Path(script_file).read_text(encoding="utf-8")
encoded = base64.b64encode(script.encode("utf-16-le")).decode()
command = ["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=15", alias,
           f"powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -EncodedCommand {encoded}"]
started = datetime.datetime.now(datetime.timezone.utc).isoformat()
done = subprocess.run(command, capture_output=True, text=True, errors="replace", timeout=3600)
noise = ("post-quantum", "store now, decrypt later", "openssh.com/pq.html")
stderr = "\n".join(line for line in done.stderr.splitlines() if not any(n in line for n in noise))
record = {"time_utc": started, "alias": alias, "script": script,
          "exit_code": done.returncode, "stdout": done.stdout, "stderr": stderr}
evidence = pathlib.Path(__file__).resolve().parent / (f"evidence-{__import__('os').environ['MF05_ROUND']}" if __import__("os").environ.get("MF05_ROUND") else "evidence")
evidence.mkdir(exist_ok=True)
(evidence / f"{name}.json").write_text(json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
print(done.stdout, end="")
if stderr:
    print(stderr, file=sys.stderr)
print(f"[{name}] exit={done.returncode}", file=sys.stderr)
sys.exit(done.returncode)
