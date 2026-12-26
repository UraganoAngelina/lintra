"""M-FLUSSI-02 R1.8: writes the per-trace fixtures of CAD and SIOC.

One record per file: `valid`, then one change per error class, as listed in
`<flow>/expected.json` (written by hand before any run, D4). CAD records are
built like tests/support/cad83_records.rs (spaces, the `exact` missing raw of
each field, then the values); SIOC records are the first golden record of
tests/golden/cross-trace/sioc-referential/v1/valid. Public synthetic data.
Run from the repository root: python3 tests/fixtures/generate.py
"""
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures"
EVENT = "000000000001"


def cad_row(schema, trace, values):
    t = next(t for t in schema["traces"] if t["id"] == trace)
    record = bytearray(b" " * t["record_length"])
    for field in t["fields"]:
        start, width = field["physical"]["start"] - 1, field["physical"]["length"]
        if field["missing_value"]["kind"] == "exact":
            record[start:start + width] = field["missing_value"]["raw"].encode()
        if field["id"] in values:
            value = values[field["id"]].encode()
            assert len(value) <= width, field["id"]
            record[start:start + width] = value.ljust(width)
    assert set(values) <= {f["id"] for f in t["fields"]}
    return bytes(record)


def put(record, start, text):
    """Replaces the bytes from 1-based `start` with `text`."""
    record = bytearray(record)
    raw = text if isinstance(text, bytes) else text.encode()
    record[start - 1:start - 1 + len(raw)] = raw
    return bytes(record)


def write(flow, trace, cases):
    folder = OUT / flow / trace
    folder.mkdir(parents=True, exist_ok=True)
    for name, record in cases.items():
        (folder / f"{name}.dat").write_bytes(record + b"\n")


cad = json.loads((ROOT / "schemas/operational/CAD/2024-06.runtime-candidate.1/flow.json").read_text())
bits = "2" * 59 + " " + "2" * 10
valid = {
    "A": cad_row(cad, "A", {"1.1": "501", "1.2": "PUBLIC-FIXTURE-00001", "1.3": "1", "1.10": "1", "1.11": "01011980",
                            "1.12": "999999", "1.13": "100", "1.14": "999999", "1.15": "050501", "1.19": "1",
                            "1.20": "01", "1.21": "1", "1.22": "1", "1.23": EVENT}),
    "B1": cad_row(cad, "B1", {"2.1": EVENT, "2.2": "01", "2.3": "1", "2.4": "01012026", "2.8": "1", "2.9": "01012026",
                              "2.11": "000", "2.12": "000", "2.13": "1", "2.14": "1", "2.17": "1", "2.18": "1",
                              "2.20": "1", "2.21": "1", "2.22": bits, "2.23": "1", "2.36": "000000000001"}),
    "B2": cad_row(cad, "B2", {"3.1": EVENT, "3.2": "15012026", "3.4": "1", "3.5": "000000000001"}),
    "C": cad_row(cad, "C", {"4.1": EVENT, "4.2": "01032026", "4.3": "1", "4.4": "1", "4.5": "03", "4.7": "1",
                            "4.8": "2", "4.11": "000000000001"}),
    "D": cad_row(cad, "D", {"5.1": EVENT, "5.2": "01032026", "5.3": "1", "5.4": "03", "5.5": "01", "5.6": "01",
                            "5.7": "000000000099"}),
}
# One change per class, at the field and bytes of expected.json.
changes = {
    "A": {"required": (4, " " * 20), "domain": (148, "3"), "date": (53, "32011980")},
    "B1": {"required": (16, " " * 8), "domain": (58, "4"), "date": (16, "32012026")},
    "B2": {"required": (13, " " * 8), "domain": (29, "5"), "date": (21, "32012026")},
    "C": {"required": (13, " " * 8), "domain": (22, "3"), "date": (13, "32032026")},
    "D": {"required": (13, " " * 8), "domain": (21, "3"), "date": (13, "32032026")},
}
for trace, record in valid.items():
    cases = {"valid": record, "length": record + b"0"}
    cases.update({name: put(record, *change) for name, change in changes[trace].items()})
    # The lookup class, for the two traces that declare one (T-UR-146).
    if trace == "B1":
        # Only a UCPDOM evaluation carries symptoms: 2.3, then the fields it
        # requires (2.5, item 60 of 2.22, 2.27, 2.34, 2.35).
        for start, text in [(15, "2"), (24, "1"), (126, "1"), (158, "2"), (185, "11")]:
            record = put(record, start, text)
        cases["reference"] = put(record, 160, "99999")
    if trace == "D":
        cases["reference"] = put(record, 24, "34")
    write("CAD", trace, cases)

golden = ROOT / "tests/golden/cross-trace/sioc-referential/v1/valid"
sioc_changes = {
    "1": {"required": (201, " " * 6), "domain": (195, "05000X"), "type": (201, b"\xff")},
    "2": {"required": (266, " " * 6), "domain": (260, "05000X"), "type": (266, b"\xff")},
    "3": {"required": (21, " " * 20), "domain": (124, "05000X"), "type": (21, b"\xff")},
}
for trace, change in sioc_changes.items():
    record = (golden / f"trace-{trace}.dat").read_bytes().split(b"\n")[0]
    cases = {"valid": record, "length": record + b"0"}
    cases.update({name: put(record, *c) for name, c in change.items()})
    write("SIOC", trace, cases)
