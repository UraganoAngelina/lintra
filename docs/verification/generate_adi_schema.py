#!/usr/bin/env python3
"""ADI November 2026 (ICD-10): CAD 2024-06 candidate 2 plus the declared changes.

Only the differences live here; every other field and rule is the CAD one. Default
mode compares, --write writes.
"""
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CAD = ROOT / "schemas/operational/CAD"
VERSION = "2026-11.runtime-candidate.1"
OUT = CAD / VERSION
BUNDLE = ROOT / "bundles/embedded"
PDF = "ADI_Tracciato_regionale_ICD10_202611.pdf"
PDF_SHA = "cef5e9ca56ce6e74891507377fdb4375f3256b67e0bff0dac1433a323c0d6a9f"
DATASETS = [("ICD10", "icd10-membership.json"), ("ICD10_SIGNS", "icd10-signs-membership.json"),
            ("ICPC", "icpc-membership.json"), ("PRESTATIONS", "prestations-membership.json")]
UCPDOM = ["2", "3"]
SIGNS = ["2.29", "2.30", "2.31", "2.32", "2.33"]
# Domain value added by the source: field -> (value, wording in the PDF).
ADDED = {"2.2": ("15", "15 - Apertura per aggiornamento codifica informazioni cliniche"),
         "2.3": ("3", "1 - Cure domiciliari (DPCM 12 gennaio 2017 art. 22), 2 - UCPDOM-ADI, 3 - UCPDOM"),
         "2.7": ("96", "96 – Chiusura per aggiornamento codifica informazioni cliniche"),
         "4.5": ("72", "72 -Assistente Sanitario"),
         "4.7": ("7", "6 - OdC, 7- Centro Servizi"),
         "5.4": ("72", "Assente nel PDF per 5.4, presente per 4.5: ammesso con la decisione ADI-03")}


def page(trace, field):
    """PDF page of a field."""
    n = int(field.split(".")[1])
    if trace == "A":
        return 1 if n <= 17 else 2
    if trace == "B1":
        return 3 if n <= 12 else 4 if n <= 26 else 5
    return {"B2": 6, "C": 7, "D": 8}[trace]


def lookup(dataset, fallback=()):
    return {"kind": "reference_data", "datasets": [dataset], "fallback_values": list(fallback), "metadata_bindings": []}


def build():
    schema = json.loads((CAD / "2024-06.runtime-candidate.2/flow.json").read_text())
    schema["schema_version"] = VERSION
    schema["regulatory_version"] = "2026-11"
    source = schema["source"]
    source["scope"] = "Complete 85-field CAD/ADI runtime candidate; not FROZEN"
    source["reference_scope"] = ("ICD-10-IM pathologies, ADI clinical signs, ICPC and prestations. "
                                 "ISTAT excluded by decision; no unprovided specialist catalog invented.")
    source["base_schema"] = "CAD/2024-06.runtime-candidate.2"
    source["document"] = {"name": PDF, "sha256": PDF_SHA}
    [resolution] = [c for c in source["control_resolutions"] if c["source_note"]["id"] == "CAD-2.11-12-ICPC"]
    resolution.update(status="IMPLEMENTED_APPROVED_CONTROL", executors=["B1.fields.2.11", "B1.fields.2.12"],
                      decision_reference="ADI-05 / docs/normative/cad/adi-2026-11.md")
    schema["reference_data"] = []
    for dataset, name in DATASETS:
        data = (OUT / "data" / name).read_bytes()
        content = json.loads(data)
        schema["reference_data"].append({
            "id": dataset, "dataset_id": content["dataset_id"], "version": content["version"], "path": f"data/{name}",
            "sha256": hashlib.sha256(data).hexdigest(), "metadata_attributes": []})

    traces = {t["id"]: t for t in schema["traces"]}
    b1 = traces["B1"]
    template = next(f for f in b1["fields"] if f["id"] == "2.29")
    for field, name, start in (("2.37", "Patologia prevalente ICD-10-IM", 209), ("2.38", "Patologia concomitante ICD-10-IM", 216)):
        new = json.loads(json.dumps(template))
        new.update(id=field, name=name, constraints=[lookup("ICD10")],
                   presence={"base": "required", "required_if": [], "forbidden_if": []})
        new["physical"].update(start=start, length=7)
        new["regulatory_metadata"].update(
            source_id=field, source_obligation="SI", source_nsis_obligation="SI", resolved_obligation="SI",
            source_note='Codice ICD-10-IM della diagnosi "principale" (quella che condiziona maggiormente il piano di assistenza).')
        del new["regulatory_metadata"]["dataset_scope"]
        b1["fields"].append(new)
    b1["record_length"] = 222

    fields = {f["id"]: (t, f) for t in schema["traces"] for f in t["fields"]}
    for field, (trace, f) in fields.items():
        f["regulatory_metadata"].update(source=PDF, source_page=page(trace["id"], field))
    for field, (value, wording) in ADDED.items():
        f = fields[field][1]
        [allowed] = [c for c in f["constraints"] if c["kind"] == "allowed_values"]
        allowed["values"] = sorted({*allowed["values"], value})
        f["regulatory_metadata"]["source_change"] = wording

    # Clinical signs: five to seven bytes, ICD-9 to ICD-10; the fields after them shift.
    for n, field in enumerate(SIGNS):
        f = fields[field][1]
        f["physical"].update(start=160 + 7 * n, length=7)
        f["constraints"] = [lookup("ICD10_SIGNS")]
        f["regulatory_metadata"].update(
            dataset_scope="ADI PDF p. 11 and supplied workbook, both accepted (ADI-04)",
            source_note="I valori ammessi sono riportati nella tabella di riferimento (ICD-10-IM)\n"
                        "NBB: Il campo deve essere valorizzato solo in caso di tipo presa in carico UCPDOM")
    for field, start in (("2.34", 195), ("2.35", 196), ("2.36", 197)):
        fields[field][1]["physical"]["start"] = start
    for field, fallback in (("2.11", ()), ("2.12", ("000",))):
        fields[field][1]["constraints"] = [lookup("ICPC", fallback)]
        fields[field][1]["regulatory_metadata"]["source_nsis_obligation"] = "NO"

    # UCPDOM is now two values (ADI-01). CAD .2 already asks that the field be there (ADI-06).
    def widen(node):
        if isinstance(node, dict):
            for old, new in (("eq", "in"), ("ne", "not_in")):
                if node.get(old) == {"ref": {"field": "2.3"}, "value": "2"}:
                    node[new] = {"ref": node.pop(old)["ref"], "values": UCPDOM}
        for child in node.values() if isinstance(node, dict) else node if isinstance(node, list) else ():
            widen(child)

    widen(b1["named_conditions"])
    widen([f["presence"] for f in b1["fields"]])
    widen([r["when"] for r in b1["rules"]])

    def known(operator):
        ref = {"ref": {"field": "2.12"}}
        return {"and": [{"is_present": ref}, {operator: {**ref, "value": "000"}}]}

    # No concomitant pathology (2.12 = 000): 2.38 is blank, the absence of an alphanumeric field (ADI-02).
    concomitant = fields["2.38"][1]
    concomitant["presence"] = {"base": "optional", "required_if": [known("ne")],
                               "forbidden_if": [known("eq")]}
    concomitant["regulatory_metadata"]["resolved_obligation"] = "NBB"
    b1["documented_non_executable_rules"] = [
        r for r in b1["documented_non_executable_rules"] if r["id"] != "CAD-2.11-12-ICPC"]
    return schema


def main():
    text = (json.dumps(build(), ensure_ascii=False, indent=2) + "\n").encode()
    outputs = {OUT / "flow.json": text, BUNDLE / f"schemas/CAD/{VERSION}/flow.json": text}
    if sys.argv[1:] == ["--write"]:
        for path, data in outputs.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    elif sys.argv[1:]:
        sys.exit("usage: generate_adi_schema.py [--write]")
    elif stale := [str(p.relative_to(ROOT)) for p, d in outputs.items() if not p.exists() or p.read_bytes() != d]:
        sys.exit(f"stale: {', '.join(stale)}")
    print("ADI schema:", {t["id"]: (len(t["fields"]), t["record_length"]) for t in json.loads(text)["traces"]})


if __name__ == "__main__":
    main()
