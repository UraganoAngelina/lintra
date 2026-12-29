"""M-FLUSSI-05 R3.3 and R3.5 (b): real CLI exports checked with external tools.

Runs the given `lintra` binary (built with `embedded-bundle`) on every R1.8
fixture of CAD and SIOC and on the structural ESEMPIO records, then:
- R3.3: every errors.jsonl line is RFC 8259 UTF-8 JSON valid against
  docs/reports/errors-jsonl.v1.schema.json (Draft 2020-12); malformed lines
  written here by hand must be rejected, so the check is not vacuous;
- R3.3 also needs every optional branch of the schema filled at least once:
  the Full runs of CAD and SIOC (`history preview`, D-21) give `context`,
  `field`/`actual` null; the SYNTHETIC schema with identity
  bindings gives `fiscal_code`, `episode_id` and `technical_ids`;
  the SIOC `type` fixtures give a filled `raw_hex`. Declared, not produced
  here: `expected` null (only the cross-run reuse error of a history already
  written); the hand-made valid line below carries both nulls;
- R3.5 (b): `soffice --headless --convert-to csv` converts every sheet of
  each XLSX without errors, and the converted «Errori» sheet has the same
  cells as Lintra's own CSV of the same run.

Run from the repository root:
  uv run --no-project --with jsonschema==4.26.0 python \
    docs/verification/m-flussi/check_exports.py target/debug/lintra <out-dir>
"""
import csv
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[3]
SCHEMA = json.loads((ROOT / "docs/reports/errors-jsonl.v1.schema.json").read_text("utf-8"))
# LibreOffice CSV filter: comma, double quote, UTF-8, every sheet (-1).
FILTER = "csv:Text - txt - csv (StarCalc):44,34,76,1,,0,false,true,true,false,false,-1"


def require(condition, *what):
    """A failed check ends the script, `python -O` included (T-UR-211)."""
    if not condition:
        raise SystemExit(f"check failed: {what}")


def run(lintra, out, flow, version, trace, data, extra=()):
    return export(lintra, out, ["validate", "--flow", flow, "--schema-version", version,
                                "--trace", trace, "--input", data, *extra])


def export(lintra, out, command):
    out.mkdir(parents=True)
    args = [lintra, *command, "--encoding", "utf8",
            "--errors", out / "errors.jsonl", "--csv", out / "errors.csv",
            "--xlsx", out / "report.xlsx", "--summary", out / "summary.json"]
    code = subprocess.run([str(a) for a in args], capture_output=True).returncode
    require(code in (0, 2), command, code)
    return out


def check_jsonl(validator, path, seen):
    # One object per line, each closed by a single LF; no object, no bytes
    # (docs/REPORT_JSONL.md). A line separator inside a value is not a delimiter.
    raw = path.read_bytes()
    require(b"\r" not in raw and (not raw or raw.endswith(b"\n")), path, "lines not closed by a single LF")
    lines = raw.decode("utf-8").split("\n")[:-1]
    for line in lines:
        value = json.loads(line)
        validator.validate(value)
        identity = value["record_identity"]
        for branch, filled in [("context", value["context"]), ("field null", value["field"] is None),
                               ("actual null", value["actual"] is None),
                               ("sioc_record_id", identity["sioc_record_id"]),
                               ("fiscal_code", identity["fiscal_code"]),
                               ("episode_id", identity["episode_id"]),
                               ("technical_ids", identity["technical_ids"])]:
            if filled:
                seen.add(branch)
    return len(lines)


def full(lintra, base, flow, version, traces, parameters):
    """CLI Full of every trace (R1.8 cases in one file) on a new archive."""
    fixtures = ROOT / "tests/fixtures"
    work = base / f"{flow}-full-inputs"
    (work / "key").mkdir(parents=True, mode=0o700)
    key = work / "key/k.key"
    key.write_bytes(bytes([0xAA]) * 32)
    key.chmod(0o600)
    archive = work / "archive"
    subprocess.run([lintra, "history", "init", "--archive", archive, "--key-id", "k1",
                    "--key-file", key], check=True, capture_output=True)
    command = ["history", "preview", "--flow", flow, "--schema-version", version,
               "--archive", archive, "--key-id", "k1", "--key-file", key,
               "--submission-id", "check", "--audit", work / "audit.jsonl",
               "--audit-summary", work / "audit-summary.json"]
    for name, value in parameters:
        command += ["--parameter", f"{name}={value}"]
    for trace in traces:
        data = work / f"{trace}.dat"
        data.write_bytes(b"".join(p.read_bytes() for p in sorted((fixtures / flow / trace).glob("*.dat"))))
        command += ["--trace-input", f"{trace}={data}"]
    return export(lintra, base / f"{flow}-full", command)


def synthetic(lintra, base):
    """SYNTHETIC/v1 with fiscal_code, episode_id and technical identity."""
    schema = json.loads((ROOT / "tests/fixtures/application/schema.json").read_text("utf-8"))
    schema["traces"][0]["identity"] = [
        {"target": "fiscal_code", "field": "F2"}, {"target": "episode_id", "field": "F1"},
        {"target": "technical", "technical_name": "synthetic", "field": "F2"}]
    catalog = base / "synthetic-catalog"
    (catalog / "schemas/SYNTHETIC/v1").mkdir(parents=True)
    (catalog / "references").mkdir()
    (catalog / "schemas/SYNTHETIC/v1/flow.json").write_text(json.dumps(schema), "utf-8")
    data = base / "synthetic.txt"
    data.write_bytes(b"002A  \n")
    return run(lintra, base / "SYNTHETIC", "SYNTHETIC", "v1", "T1", data,
               ["--schema-dir", catalog / "schemas", "--reference-data-dir", catalog / "references"])


def check_soffice(out):
    converted = out / "soffice"
    result = subprocess.run(
        ["soffice", "--headless", "--convert-to", FILTER, "--outdir", str(converted),
         str(out / "report.xlsx")], capture_output=True, text=True, timeout=180)
    require(result.returncode == 0, result.stderr)
    sheets = sorted(p.name for p in converted.iterdir())
    require(sheets == ["report-Errori.csv", "report-Riepilogo.csv"], sheets)
    with open(converted / "report-Errori.csv", newline="", encoding="utf-8") as f:
        office = list(csv.reader(f))
    with open(out / "errors.csv", newline="", encoding="utf-8") as f:
        lintra = list(csv.reader(f))
    require(office == lintra, out, office[:3], lintra[:3])
    return len(lintra) - 1


def check_schema_rejects(validator):
    """A valid line written by hand and its malformed variants, each rejected."""
    good = {"code": "E_INVALID_DATE", "flow": "F", "schema_version": "v", "trace": "1", "line": 1,
            "record_identity": {"sioc_record_id": None, "fiscal_code": None, "episode_id": None,
                                "technical_ids": {}},
            "field": {"id": "3", "name": "Data", "start": 6, "end": 13},
            "actual": {"display": "x", "raw_hex": None}, "expected": None, "context": [],
            "message": "m"}
    validator.validate(good)
    malformed = [{k: v for k, v in good.items() if k != "expected"}, {**good, "line": 0},
                 {**good, "extra": 1}, {**good, "code": "e_lower"}, {**good, "code": "E_SCHEMA_ERROR"}, {**good, "field": {"id": "3"}},
                 {**good, "actual": {"display": "x"}}, {**good, "trace": ""}]
    for bad in malformed:
        require(not validator.is_valid(bad), "malformed line accepted", bad)
    return len(malformed)


def git(*arguments):
    return subprocess.run(["git", "-C", ROOT, *arguments], check=True, capture_output=True, text=True).stdout.strip()


def main(lintra, base):
    # What the outcome below is about: the binary, and the checkout whose
    # schema and fixtures are used (T-UR-213).
    changed = ", modified" if git("status", "--porcelain", "--untracked-files=no") else ""
    print(f"lintra sha256 {hashlib.sha256(Path(lintra).read_bytes()).hexdigest()}; checkout {git('rev-parse', 'HEAD')}{changed}")
    validator = Draft202012Validator(SCHEMA)
    Draft202012Validator.check_schema(SCHEMA)
    rejected = check_schema_rejects(validator)
    base.mkdir(parents=True)
    runs = []
    fixtures = ROOT / "tests/fixtures"
    for flow in ["CAD", "SIOC"]:
        expected = json.loads((fixtures / flow / "expected.json").read_text("utf-8"))
        for trace, cases in expected["cases"].items():
            for case in cases:
                runs.append(run(lintra, base / f"{flow}-{trace}-{case}", flow, expected["version"],
                                trace, fixtures / flow / trace / f"{case}.dat"))
    catalog = base / "esempio-catalog"
    (catalog / "schemas").mkdir(parents=True)
    (catalog / "references").mkdir()
    subprocess.run([lintra, "schema", "import-structure", "--input",
                    fixtures / "structural/regionale.xlsx", "--flow", "ESEMPIO", "--date", "2026-03",
                    "--field-type", "4=N", "--save", "--schema-dir", catalog / "schemas",
                    "--reference-data-dir", catalog / "references"], check=True, capture_output=True)
    data = base / "esempio è.txt"
    data.write_bytes("ABC01=1+1,\"è\r\nABD0100123456\r\nABE01001.1000\r\n".encode("utf-8"))
    runs.append(run(lintra, base / "ESEMPIO", "ESEMPIO", "2026-03.struttura.1", "1", data,
                    ["--schema-dir", catalog / "schemas", "--reference-data-dir", catalog / "references"]))
    runs.append(full(lintra, base, "CAD", "2024-06.runtime-candidate.1", ["A", "B1", "B2", "C", "D"],
                     [("sending_ulss", "501"), ("year", "2026"), ("quarter", "1")]))
    runs.append(full(lintra, base, "SIOC", "2026-04-20.cross-run-monthly.1", ["1", "2", "3"],
                     [("organisation_namespace", "1"), ("reporting_year", "2026"),
                      ("reporting_month", "1")]))
    runs.append(synthetic(lintra, base))
    seen = set()
    lines = sum(check_jsonl(validator, out / "errors.jsonl", seen) for out in runs)
    missing = {"context", "field null", "actual null", "sioc_record_id",
               "fiscal_code", "episode_id", "technical_ids"} - seen
    require(not missing, "branches never filled", missing)
    rows = sum(check_soffice(out) for out in runs)
    print(f"runs {len(runs)}; JSONL lines valid {lines}; optional branches filled {len(seen)}/7; "
          f"negative cases rejected {rejected}; "
          f"soffice sheets converted {2 * len(runs)}; Errori rows equal to Lintra CSV {rows}")


if __name__ == "__main__":
    main(sys.argv[1], Path(sys.argv[2]))
