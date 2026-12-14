"""U-PERF-02: group gdb stack samples of the CAD83 direct run by phase.

Usage: python3 attribute.py <samples.txt[.gz]> <out.json>
A sample belongs to `approve` if its test thread is inside approve_reviewed,
to `engine` if inside validate_resolved_with_parameters, otherwise to `final`
(validate_snapshot after the engine: identities, preview, audit). For each
phase: samples and, per function, the samples whose stack contains it
(inclusive), limited to lintra and SQLite frames.
"""
import collections, gzip, json, re, sys

path, out = sys.argv[1], sys.argv[2]
text = (gzip.open if path.endswith(".gz") else open)(path, "rt").read()
parts = re.split(r"^=== (\d+) ([\d.]+)\n", text, flags=re.M)[1:]
count = collections.Counter()
inclusive = collections.defaultdict(collections.Counter)
for i in range(0, len(parts), 3):
    thread = [t for t in re.split(r"\nThread ", parts[i + 2]) if "perf_cad83" in t]
    if not thread:
        continue
    frames = [re.sub(r"::h[0-9a-f]{16}$", "", f)
              for f in re.findall(r"#\d+\s+(?:0x[0-9a-f]+ in )?(\S+)", thread[0])]
    if any("approve_reviewed" in f for f in frames):
        phase = "approve"
    elif any("validate_resolved_with_parameters" in f for f in frames):
        phase = "engine"
    elif any("validate_snapshot" in f for f in frames):
        phase = "final"
    else:
        phase = "other"
    count[phase] += 1
    for f in set(frames):
        if "lintra::" in f or "rusqlite" in f or f.startswith("sqlite3"):
            inclusive[phase][f[:200]] += 1
json.dump({"samples": count, "inclusive": {p: c.most_common(40) for p, c in inclusive.items()}},
          open(out, "w"), indent=1)
print(dict(count))
