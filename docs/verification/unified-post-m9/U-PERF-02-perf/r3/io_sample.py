"""U-PERF-02 round 3: run one bench process and sample its /proc/<pid>/io
every 0.5 s (bytes really written to and read from the block layer), so a
receipt says how much disk I/O its scenario made. Usage:
  python3 io_sample.py <out.json> <command...>
Exits with the command's exit code."""
import json, subprocess, sys, time

def io(pid):
    with open(f"/proc/{pid}/io") as f:
        return {k: int(v) for k, v in (line.split(": ") for line in f)}

out, cmd = sys.argv[1], sys.argv[2:]
start = time.monotonic()
proc = subprocess.Popen(cmd)
samples = []
while proc.poll() is None:
    try:
        sample = io(proc.pid)
        samples.append([round(time.monotonic() - start, 1), sample["write_bytes"], sample["read_bytes"], sample["wchar"]])
    except (FileNotFoundError, ProcessLookupError, PermissionError):
        pass
    time.sleep(0.5)
json.dump({"command": cmd, "exit": proc.returncode, "columns": ["seconds", "write_bytes", "read_bytes", "wchar"], "samples": samples}, open(out, "w"))
sys.exit(proc.returncode)
