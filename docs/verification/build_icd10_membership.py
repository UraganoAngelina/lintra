#!/usr/bin/env python3
"""Build the ICD-10-IM, CIPI and ICPC datasets of SIAR, CAD/ADI, SIOC, HOSPICE and COT from the ministerial workbooks.

    python3 docs/verification/build_icd10_membership.py "transcodifiche icd10"

The folder holds the supplied workbooks; only codes are extracted, no titles.
"""
import hashlib
import json
import pathlib
import re
import sys
import xml.etree.ElementTree as ET
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
SIAR = ROOT / "schemas/operational/SIAR/2026-11-03.runtime-candidate.1/data"
ADI = ROOT / "schemas/operational/CAD/2026-11.runtime-candidate.1/data"
SIOC = ROOT / "schemas/operational/SIOC/2026-11.runtime-candidate.1/data"
HOSPICE = ROOT / "schemas/operational/HOSPICE/2026-11.runtime-candidate.1/data"
COT = ROOT / "schemas/operational/COT/2026-11.runtime-candidate.1/data"
EMBEDDED = ROOT / "bundles/embedded/reference-data/data"
NS = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
# File name fragment: (header row, header cell, code column).
BOOKS = {"ICD9CM-ICD10IM": (4, "Codice ICD-10-IM, versione 2025 - Delta 1.0", "D"),
         "icpc": (3, "Codice_icd10im", "C"), "segni e sintomi": (3, "Codifica ICD 10 IM", "B")}
ICD10 = r"[A-Z]\d[0-9A-Z](\.[0-9A-Z]{1,4})?"
# Printed in the ADI PDF (p. 11) where the workbook has another code: both are accepted (ADI-04).
PDF_SIGNS = {"R40.20", "R40.29", "L89.0", "L89.1", "L89.2", "L89.3", "L89.9"}


def codes(path, header_row, header, column, shape=ICD10):
    """Codes without the dagger and asterisk marks, which are not part of a code."""
    with zipfile.ZipFile(path) as book:
        text = lambda node: "".join(t.text or "" for t in node.iter(NS + "t"))
        shared = [text(si) for si in ET.fromstring(book.read("xl/sharedStrings.xml"))]
        cells = {}
        for cell in ET.fromstring(book.read("xl/worksheets/sheet1.xml")).iter(NS + "c"):
            letter, row = re.fullmatch(r"([A-Z]+)(\d+)", cell.get("r")).groups()
            value = cell.find(NS + "v")
            if letter == column and value is not None:
                cells[int(row)] = shared[int(value.text)] if cell.get("t") == "s" else value.text
    assert cells.pop(header_row) == header, path
    found = {value.strip().rstrip("†*") for row, value in cells.items() if row > header_row}
    assert all(re.fullmatch(shape, code) for code in found), path
    return found


def dotted(code):
    return code if len(code) == 3 or "." in code else f"{code[:3]}.{code[3:]}"


def write(name, dataset, plain, folders, version="2025-delta1.0-tr.1"):
    # D-09: codes are written with the dot.
    keys = sorted(dotted(code).encode().hex() for code in plain)
    data = json.dumps({"dataset_format_version": 1, "dataset_id": dataset, "version": version, "keys_hex": keys}, indent=0) + "\n"
    for folder in (*folders, EMBEDDED):
        folder.mkdir(parents=True, exist_ok=True)
        (folder / name).write_text(data)
    print(name, len(plain), "codes", len(keys), "keys")


def main():
    folder = pathlib.Path(sys.argv[1])
    tables = {}
    for fragment, layout in BOOKS.items():
        [path] = [p for p in folder.glob("*.xlsx") if fragment in p.name]
        tables[fragment] = codes(path, *layout)
        print(path.name, hashlib.sha256(path.read_bytes()).hexdigest(), len(tables[fragment]), "codes")
    general, icpc, signs = tables.values()
    # ICD-10 pathology fields use the general table: ICPC targets add no code to it.
    # The signs table belongs to the sign and symptom fields, which only ADI has.
    assert icpc <= general and signs <= general
    exact = {code.replace(".", "") for code in general}
    write("icd10-membership.json", "icd-10-im", exact, [SIAR, ADI, SIOC, HOSPICE, COT])
    write("icd10-categories-membership.json", "icd-10-im-categories", {c[:n] for c in exact for n in range(3, len(c))} - exact, [SIAR])
    assert not signs & PDF_SIGNS
    write("icd10-signs-membership.json", "adi-icd-10-im-clinical-signs", {c.replace(".", "") for c in signs | PDF_SIGNS}, [ADI], "2026-11.adi.1")
    [icpc_book] = [p for p in folder.glob("*.xlsx") if "icpc" in p.name]
    write("icpc-membership.json", "icpc", codes(icpc_book, 3, "Codice_icpc", "A"), [ADI, SIOC], "2026-11.adi.1")
    # Headings have 2 to 4 characters; only the 6-character codes ("Codificante") may be used.
    [cipi_book] = [p for p in folder.glob("*.xlsx") if "ElencoSist_CIPI" in p.name]
    print(cipi_book.name, hashlib.sha256(cipi_book.read_bytes()).hexdigest())
    pair = "[0-9A-Z]{2}"
    listed = codes(cipi_book, 3, "CODICE CIPI v.2025 (Delta 1.0)", "E", rf"{pair}(\.[0-9A-Z]|\.{pair}|\.{pair}\.{pair})?")
    cipi = {code for code in listed if len(code) == 8}
    write("cipi-membership.json", "cipi", cipi, [SIOC], "2025-delta1.0.1")


if __name__ == "__main__":
    main()
