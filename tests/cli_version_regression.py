"""T-MIG-P7-07: compare two real CLI builds on the same synthetic requests.

The baseline is the qualified migration entry build; the candidate is the
current one. Each scenario runs both binaries in their own directory and
compares what they wrote:
- the errors JSONL and the historical audit JSONL byte for byte;
- summaries as JSON, after removing only the fields that describe the run
  rather than the result (VOLATILE: build version, start time, duration);
- XLSX workbooks part by part, after the same removal in their text parts;
- exit codes, and for the history check the event names on stdout.
The historical scenario also makes the candidate read and extend an archive
created and committed by the baseline (PERSIST compatibility).
Only synthetic data is used; nothing is sent anywhere.
"""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
EMBEDDED = ROOT / "bundles/synthetic"
GOLDEN = ROOT / "tests/golden/synthetic/v1"
VOLATILE = {"validator_version", "started_at", "elapsed"}
# The historical candidate is stamped with the run start (created_at comes
# from summary.started_at) and its fingerprint changes with it: two runs of the
# same baseline binary differ there too. Only this path is excluded.
VOLATILE_PATHS = {("audit", "metadata", "candidate", "created_at"), ("audit", "metadata", "candidate", "fingerprint")}
CAD = ["A", "B1", "C", "D"]


def strip(value, path=()):
    """Summary without the run-describing fields; everything else must match."""
    if isinstance(value, dict):
        return {key: strip(item, path + (key,)) for key, item in value.items()
                if key not in VOLATILE and path + (key,) not in VOLATILE_PATHS}
    if isinstance(value, list):
        return [strip(item, path) for item in value]
    return value


def digest(path):
    hasher = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            hasher.update(block)
    return hasher.hexdigest()


POINTER = re.compile(r'<c r="A\d+"[^>]*><is><t[^>]*>/(?:' + "|".join(sorted(VOLATILE)) + r')(?:/[^<]*)?</t></is></c>')
CELL = re.compile(r'(<c r="B\d+"[^>]*>(?:<is><t[^>]*>|<v>))[^<]*')
CORE_DATE = re.compile(r'(<dcterms:(created|modified)[^>]*>)[^<]*')


def xlsx_parts(path):
    """Workbook parts by name. Only the run-describing values are blanked: the
    summary sheet row whose JSON pointer (column A) names a VOLATILE field, and
    the created/modified dates of docProps/core.xml."""
    with zipfile.ZipFile(path) as archive:
        parts = {}
        for name in sorted(archive.namelist()):
            data = archive.read(name).decode("utf-8")
            if name == "docProps/core.xml":
                data = CORE_DATE.sub(r"\1<volatile>", data)
            elif name.startswith("xl/worksheets/"):
                data = re.sub(r"<row [^>]*>.*?</row>",
                              lambda row: CELL.sub(r"\1<volatile>", row.group(0)) if POINTER.search(row.group(0)) else row.group(0),
                              data, flags=re.S)
            parts[name] = hashlib.sha256(data.encode()).hexdigest()
        return parts


def compare(scenario, left, right):
    """Differences between the two output directories of one scenario."""
    problems = []
    names = sorted({p.name for p in left.iterdir()} | {p.name for p in right.iterdir()})
    if {p.name for p in left.iterdir()} != {p.name for p in right.iterdir()}:
        problems.append(f"{scenario}: files differ {sorted(p.name for p in left.iterdir())} / {sorted(p.name for p in right.iterdir())}")
        return problems, {}
    record = {}
    for name in names:
        a, b = left / name, right / name
        if name.endswith(".json") and name != "result.json":
            ja, jb = json.loads(a.read_bytes()), json.loads(b.read_bytes())
            if strip(ja) != strip(jb):
                problems.append(f"{scenario}: {name} differs beyond {sorted(VOLATILE)}")
            record[name] = "json-equal-without-volatile"
        elif name.endswith(".xlsx"):
            pa, pb = xlsx_parts(a), xlsx_parts(b)
            if pa != pb:
                problems.append(f"{scenario}: {name} parts differ {sorted(k for k in pa if pa.get(k) != pb.get(k))}")
            record[name] = "xlsx-parts-equal-without-volatile"
        elif name == "result.json":
            ra, rb = json.loads(a.read_bytes()), json.loads(b.read_bytes())
            if ra != rb:
                problems.append(f"{scenario}: exit codes or events differ {ra} / {rb}")
            record[name] = ra
        else:
            da, db = digest(a), digest(b)
            if da != db:
                problems.append(f"{scenario}: {name} differs byte for byte")
            record[name] = {"sha256": da, "bytes": a.stat().st_size}
    return problems, record


def run(command, cwd, stdin=None):
    """One CLI process with a scrubbed environment; returns code and stdout."""
    env = {key: value for key, value in os.environ.items() if not key.startswith("LINTRA_")}
    done = subprocess.run(command, cwd=cwd, env=env, input=stdin, capture_output=True, timeout=1800)
    return done.returncode, done.stdout.decode("utf-8", "replace"), done.stderr.decode("utf-8", "replace")


def events(stdout):
    """Event names of the structured stdout lines, in order."""
    names = []
    for line in stdout.splitlines():
        try:
            value = json.loads(line)
        except ValueError:
            continue
        if isinstance(value, dict) and "event" in value:
            names.append(value["event"])
    return names


def validation(cli, out, args, outputs=("errors.jsonl", "summary.json", "report.xlsx")):
    out.mkdir(parents=True)
    flags = {"errors.jsonl": "--errors", "summary.json": "--summary", "report.xlsx": "--xlsx"}
    command = [str(cli)] + args + ["--encoding", "utf8"]
    for name in outputs:
        command += [flags[name], str(out / name)]
    code, _, stderr = run(command, out)
    (out / "result.json").write_text(json.dumps({"exit_code": code}))
    return code, stderr


def history_fixture(root):
    """The synthetic archive schema of tests/cli_history.rs, as files."""
    schema = json.loads((ROOT / "tests/golden/synthetic/v1/schema.json").read_bytes())
    schema["parameters"] = [{"id": "unit", "type": "integer", "min": 1, "max": 99}]
    schema["required_capabilities"] = ["local.v1", "persistence.audit.v1"]
    schema["persistence_policy"] = {"namespace_parameters": ["unit"],
        "version_compatibility": {"kind": "same_schema_version"},
        "run_uniqueness": [{"trace": "T1", "key": "record_key"}],
        "cross_run_audit": [{"trace": "T1", "key": "record_key"}],
        "history_identity_invariants": [], "snapshot": None, "temporal_rules": [],
        "storage_protection": "external_secure_configuration_required"}
    (root / "schemas/SYNTHETIC/v1").mkdir(parents=True)
    (root / "reference-data").mkdir()
    (root / "schemas/SYNTHETIC/v1/flow.json").write_text(json.dumps(schema))
    (root / "key").mkdir(mode=0o700)
    key = root / "key/hmac.key"
    fd = os.open(key, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    os.write(fd, bytes([0xAA]) * 32)
    os.close(fd)
    (root / "first.dat").write_bytes(b"001A  \n002B  \n")
    (root / "second.dat").write_bytes(b"001A  \n003C  \n")


def history_args(root, archive):
    return ["--key-id", "synthetic-shared", "--key-file", str(root / "key/hmac.key"), "--archive", str(archive)]


def preview(cli, root, archive, submission, data, out, approve):
    """history preview; with approve, sends back the confirmation it printed."""
    out.mkdir(parents=True)
    command = [str(cli), "history", "preview"] + history_args(root, archive) + [
        "--flow", "SYNTHETIC", "--schema-version", "v1", "--encoding", "utf8", "--parameter", "unit=1",
        "--submission-id", submission, "--trace-input", f"T1={root / data}",
        "--schema-dir", str(root / "schemas"), "--reference-data-dir", str(root / "reference-data"),
        "--errors", str(out / "errors.jsonl"), "--summary", str(out / "summary.json"),
        "--audit", str(out / "audit.jsonl"), "--audit-summary", str(out / "audit-summary.json")]
    if not approve:
        code, stdout, stderr = run(command, root)
    else:
        env = {key: value for key, value in os.environ.items() if not key.startswith("LINTRA_")}
        child = subprocess.Popen(command + ["--review"], cwd=root, env=env, stdin=subprocess.PIPE,
                                 stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            first = child.stdout.readline().decode()
            child.stdin.write((json.loads(first)["confirmation"] + "\n").encode())
            child.stdin.close()
            rest, err = child.communicate(timeout=120)
        finally:
            if child.poll() is None:
                child.kill()
                child.wait()
        code, stdout, stderr = child.returncode, first + rest.decode(), err.decode()
    (out / "result.json").write_text(json.dumps({"exit_code": code, "events": events(stdout)}))
    return code, stderr


def history(baseline, candidate, work):
    """Baseline creates and commits; each binary then checks the same archive
    copy and previews a second submission against the committed history."""
    root = work / "history"
    root.mkdir()
    history_fixture(root)
    steps = []
    code, _, err = run([str(baseline), "history", "init"] + history_args(root, root / "archive"), root)
    steps.append(("baseline init", code, err))
    code, err = preview(baseline, root, root / "archive", "first", "first.dat", root / "commit", True)
    steps.append(("baseline commit", code, err))
    outputs = {}
    for role, cli in (("baseline", baseline), ("candidate", candidate)):
        archive = root / f"archive-{role}"
        shutil.copytree(root / "archive", archive)
        out = root / role
        out.mkdir()
        code, stdout, err = run([str(cli), "history", "check"] + history_args(root, archive), root)
        steps.append((f"{role} check", code, err))
        check = {"exit_code": code, "events": events(stdout)}
        code, err = preview(cli, root, archive, "second", "second.dat", out / "preview", False)
        steps.append((f"{role} preview", code, err))
        code, err = preview(cli, root, archive, "second", "second.dat", out / "commit", True)
        steps.append((f"{role} commit", code, err))
        (out / "preview" / "check.json").write_text(json.dumps(check))
        outputs[role] = out
    return steps, outputs


def scenarios(corpus):
    """Name -> argument list (without encoding and outputs)."""
    found = {}
    embedded = ["--schema-dir", str(EMBEDDED / "schemas"), "--reference-data-dir", str(EMBEDDED / "reference-data")]
    for case in sorted(p.name for p in GOLDEN.iterdir() if p.is_dir()):
        found[f"synthetic-{case}"] = (["validate", "--flow", "SYNTHETIC", "--schema-version", "v1", "--trace", "T1",
                                      "--input", str(GOLDEN / case / "input.txt")] + embedded, True)
    if corpus:
        for name in ("cad-0", "cad-1", "cad-100"):
            found[f"full-{name}"] = (["validate-flow", "--flow", "CADSHAPE", "--schema-version", "v1",
                                      "--schema-dir", str(corpus / "schemas"), "--reference-data-dir", str(corpus / "reference-data")]
                                     + [a for t in CAD for a in ("--trace-input", f"{t}={corpus / name / (t + '.txt')}")], True)
        for name in ("stress-300k", "stress-1m"):
            # The XLSX of a million rows is not a CLI contract: JSONL and summary only.
            found[name] = (["validate", "--flow", "SYNTHETIC", "--schema-version", "v1", "--trace", "T1",
                            "--input", str(corpus / f"{name}.txt")] + embedded, False)
    return found


def main_run(baseline, candidate, out, corpus):
    out.mkdir(parents=True, exist_ok=False)
    receipt = {"format": "lintra.p7-07.cli-version-regression.v1", "volatile_summary_fields": sorted(VOLATILE),
               "binaries": {}, "scenarios": {}, "problems": []}
    for role, cli in (("baseline", baseline), ("candidate", candidate)):
        version = subprocess.run([str(cli), "--version"], capture_output=True, text=True, check=True).stdout.strip()
        receipt["binaries"][role] = {"sha256": digest(cli), "version": version}
    work = out / "work"
    work.mkdir()
    for name, (args, xlsx) in scenarios(corpus).items():
        sides = {}
        for role, cli in (("baseline", baseline), ("candidate", candidate)):
            code, stderr = validation(cli, work / name / role, args,
                                      ("errors.jsonl", "summary.json", "report.xlsx") if xlsx else ("errors.jsonl", "summary.json"))
            sides[role] = code
            if code not in (0, 2):
                receipt["problems"].append(f"{name} {role}: exit {code}: {stderr[-400:]}")
        problems, record = compare(name, work / name / "baseline", work / name / "candidate")
        receipt["problems"] += problems
        receipt["scenarios"][name] = {"exit_codes": sides, "outputs": record}
        if not problems:  # failing scenarios stay on disk for inspection
            shutil.rmtree(work / name)
    steps, outputs = history(baseline, candidate, work)
    receipt["history_steps"] = [{"step": step, "exit_code": code} for step, code, _ in steps]
    for step, code, err in steps:
        if code != 0:
            receipt["problems"].append(f"history {step}: exit {code}: {err[-400:]}")
    for phase in ("preview", "commit"):
        problems, record = compare(f"history-{phase}", outputs["baseline"] / phase, outputs["candidate"] / phase)
        receipt["problems"] += problems
        receipt["scenarios"][f"history-{phase}"] = {"outputs": record}
    if not receipt["problems"]:
        shutil.rmtree(work)
    receipt["status"] = "PASS" if not receipt["problems"] else "FAIL"
    (out / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps({"status": receipt["status"], "problems": receipt["problems"][:20]}, indent=2))
    return 0 if receipt["status"] == "PASS" else 1


def self_test():
    """The comparison catches a changed byte, a changed result field and an
    extra file, and ignores only the declared volatile fields."""
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        left, right = root / "l", root / "r"
        for side, version, started in ((left, "1 (commit a)", "2026-01-01T00:00:00Z"), (right, "1 (commit b)", "2026-02-02T00:00:00Z")):
            side.mkdir()
            (side / "errors.jsonl").write_bytes(b'{"code":"E"}\n')
            (side / "summary.json").write_text(json.dumps({"total_errors": 1, "validator_version": version,
                                                           "started_at": started, "elapsed": {"seconds": 1}}))
        assert compare("same", left, right)[0] == [], "volatile fields only"
        assert strip({"audit": {"metadata": {"candidate": {"created_at": 1, "fingerprint": 2, "kind": 3}}}, "created_at": 4}) \
            == {"audit": {"metadata": {"candidate": {"kind": 3}}}, "created_at": 4}, "only the declared path"
        (right / "errors.jsonl").write_bytes(b'{"code":"F"}\n')
        assert "errors.jsonl differs" in " ".join(compare("byte", left, right)[0])
        (right / "errors.jsonl").write_bytes(b'{"code":"E"}\n')
        (right / "summary.json").write_text(json.dumps({"total_errors": 2, "validator_version": "x", "started_at": "y", "elapsed": {}}))
        assert "summary.json differs" in " ".join(compare("field", left, right)[0])
        (right / "summary.json").write_text((left / "summary.json").read_text())
        (right / "extra.jsonl").write_bytes(b"")
        assert "files differ" in " ".join(compare("extra", left, right)[0])
    assert events('{"event":"a"}\nplain\n{"event":"b"}\n') == ["a", "b"]
    print("SELF_TEST_PASS")
    return 0


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--corpus", type=Path, help="T-MIG-P7-04 synthetic inputs (cad-*, stress-*), checked by the caller")
    args = parser.parse_args()
    # Absolute: each CLI runs with its own scenario directory as cwd (review R1).
    return main_run(args.baseline.resolve(strict=True), args.candidate.resolve(strict=True), args.out.absolute(),
                    args.corpus.resolve(strict=True) if args.corpus else None)


if __name__ == "__main__":
    sys.exit(main())
