#!/usr/bin/env python3
"""HOSPICE November 2026: source transcription + formalization -> canonical schema and matrix.

fields.json is the literal PDF table (what the source says); this file holds
only the formalization (what Lintra checks). Generic builders come from the
SIOC generator. Default mode compares, --write writes.
"""
import hashlib
import json
import sys
from pathlib import Path

import generate_sioc_schema as sioc
from generate_sioc_schema import C, D, L, allowed, and_, check, cond, deferred, digits, eq, present, ref, regex, related, rule, substring, when

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "docs/normative/hospice"
VERSION = "2026-11.runtime-candidate.1"
SCHEMA = ROOT / f"schemas/operational/HOSPICE/{VERSION}/flow.json"
EMBEDDED = ROOT / f"bundles/embedded/schemas/HOSPICE/{VERSION}/flow.json"
MATRIX = DOC / "traceability.md"
CASES = ROOT / "tests/fixtures/HOSPICE/cases.json"
PDF = "Hospice_Tracciato_regionale_ICD10_202611.pdf"
PDF_SHA = "ffb3c06473103ebbc9d916df0ac5b1b1e97452e10317a8a4da06fb2da016af8b"
DATASET = "data/icd10-membership.json"  # Written by build_icd10_membership.py.

SOURCE = json.loads((DOC / "fields.json").read_text())
BY_ID = {f["id"]: f for f in SOURCE}
NAMES = {"1": "Dati anagrafici assistito", "2": "Presa in carico e attività"}


def far(fid, join):
    return {"trace": BY_ID[fid]["trace"], "field": fid, "join": join}


def place(*fids):
    return f"{', '.join(fids)}, p. {BY_ID[fids[0]]['page']}"


# --- Field domains: id -> (constraints, status, decisions) -------------------
CODE3 = regex("[0-9A-Za-z]{3}")
# Neither a letter, an apostrophe nor a space, or a lowercase letter.
NOT_A_NAME = regex(r"[^\p{L}'’ ]|\p{Ll}", "forbidden")
NONE = "X" * 7
# Printed in table 1 (p. 10-11) without the last character that the ministerial table requires.
PRINTED = ["R40.20", "L89.0", "L89.1", "L89.2", "L89.3", "L89.9"]


def icd10(*extra):
    return [{"kind": "reference_data", "datasets": ["ICD10"], "fallback_values": list(extra), "metadata_bindings": []}]


def between(low, high):
    return [{"kind": "numeric_range", "min": low, "max": high}]


DOMAIN = {
    "3": (digits(1, 5, 1, 9), C, "D-07"), "7": (NOT_A_NAME, C, "D-08"), "8": (NOT_A_NAME, C, "D-08"),
    "10": (digits(1, 2, 1, 9), C, ""), "11": (CODE3, C, "D-09"), "12": (digits(1, 7, 1, 9), C, ""),
    "13": (CODE3, C, "D-09"), "14": (CODE3, C, "D-09"), "15": (regex("[0-9]{6}|999[0-9A-Za-z]{3}"), C, "D-09"),
    "16": (allowed("050"), C, ""), "17": (sioc.COMPANY6, C, "D-09"),
    "25": (regex(r"^0+\.00$", "forbidden"), C, "D-10"), "26": (digits(1, 6, 1, 9), C, ""),
    "29": (icd10(), C, "D-05"), "30": (digits(1, 2, 1), C, ""),
    **{f: (icd10(*PRINTED), C, "D-02, D-05") for f in ("31", "38", "39")},
    **{f: (icd10(*PRINTED, NONE), C, "D-02, D-05") for f in ("32", "40", "41")},
    **{f: (icd10(NONE), C, "D-02, D-05") for f in ("33", "34")},
    "35": (allowed(*(str(n) for n in range(90, 0, -10))), C, ""), "36": (between(1, 24), C, ""), "37": (between(1, 68), C, ""),
    "42": (regex("[12]{10}"), C, "D-11"), "44": (digits(1, 6, 1, 9), C, ""),
}
PRESENCE = {"4": ([when("3", "4")], C, "D-07")}

KEYS = {"1": ["1", "18", "23"], "2": ["24", "45", "46"]}
DERIVED = {"1": {"town_prefix": substring("15", 1, 3)},
           "2": {"discharge_year": substring("43", 5, 4),
                 "discharge_quarter": {"kind": "calendar_quarter", "source_ref": ref("43"), "date_format": "DDMMYYYY"}}}

# --- Joins -------------------------------------------------------------------
SAME, OTHER = "exactly_one", "zero_or_one"
UNAVAILABLE = related("unknown", "W_HOSPICE_TRACE_UNAVAILABLE", "Tracciato collegato non disponibile.")


def join(jid, source, target, cardinality, record, trace=UNAVAILABLE):
    return {"id": jid, "target_trace": target, "source_fields": KEYS[source], "target_fields": KEYS[target],
            "cardinality": cardinality, "scope": "current_submission", "namespace_parameters": [],
            "on_missing_record": record, "on_missing_trace": trace}


def missing(message):
    return related("violation", "RELATED_RECORD_ABSENT", message, "E_RELATED_RECORD_MISSING")


# An invalid date makes a comparison undetermined: only the second pass can
# report that without stopping the run, and a join is what selects it.
NOT_COMPARABLE = related("unknown", "W_HOSPICE_DATE_NOT_EVALUABLE", "Date non confrontabili.")
JOINS = {
    "1": [join("TO_CARE", "1", "2", SAME, missing("Presa in carico assente.")), join("SELF_1", "1", "1", SAME, NOT_COMPARABLE, NOT_COMPARABLE)],
    "2": [join("TO_PATIENT", "2", "1", SAME, missing("Anagrafica assente.")),
          # Same relation for the dates: the missing record is reported once, above.
          join("TO_PATIENT_DATES", "2", "1", OTHER, related("not_applicable", "RELATED_RECORD_ABSENT", "Anagrafica assente: date non confrontabili.")),
          join("SELF_2", "2", "2", SAME, NOT_COMPARABLE, NOT_COMPARABLE)],
}


# --- Rules -------------------------------------------------------------------
def date_order(name, first, last, message):
    """`first` is a field of trace 2, `last` is reached through a join."""
    left, (operator, right) = first, last
    via = "SELF_2" if BY_ID[right]["trace"] == "2" else "TO_PATIENT_DATES"
    here = [*present(left), {"is_present": {"ref": far(right, via)}}]
    return rule(f"HOSPICE-2-{name}", and_(*here),
                [{"kind": "field_compare", "left": {"ref": ref(left)}, "operator": operator, "right": {"ref": far(right, via)}, "value_type": "date"}],
                "E_TEMPORAL_ORDER", message, D, f"{place(left)}; {place(right)}", "D-03")


ABROAD = "E_HOSPICE_ABROAD_RESIDENCE"
RULES = {
    "1": [
        rule("HOSPICE-1-ABROAD-REGION", when("13", "999", "14", "15"),
             [{"kind": "condition_true", "condition": eq("14", "999")}, *check("15", regex("999[0-9A-Za-z]{3}"))], ABROAD,
             "Regione 999 (estero): l’azienda deve essere 999 e il comune deve essere 999 più il codice dello Stato.", C, place("13", "14", "15"), "D-04"),
        rule("HOSPICE-1-ABROAD-UNIT", when("14", "999", "13"), check("13", allowed("999")), ABROAD,
             "Azienda di residenza 999 (estero): anche la regione deve essere 999.", C, place("13", "14"), "D-04"),
        rule("HOSPICE-1-ABROAD-TOWN", and_(*present("13", "15"), {"derived_compare": {"derived_value": "town_prefix", "operator": "==", "value": "999"}}),
             check("13", allowed("999")), ABROAD, "Comune 999 (estero): anche la regione deve essere 999.", C, place("13", "15"), "D-04"),
        rule("HOSPICE-1-ADMISSION-YEAR", and_(*present("20", "23")),
             [{"kind": "substring_equals_derived_year", "field": ref("23"), "start": 1, "length": 4, "source_ref": far("20", "SELF_1"),
               "source_format": "DDMMYYYY", "year_digits": 4}], "E_HOSPICE_ADMISSION_YEAR",
             "L’anno di ricovero non è quello della data di ricovero.", C, place("23", "20"), "D-12"),
        rule("HOSPICE-1-CARE", {"const": True}, [{"kind": "record_exists", "join": "TO_CARE"}], "E_RELATED_RECORD_MISSING",
             "Nessuna presa in carico per questa anagrafica.", D, place("1", "18", "23"), "D-03"),
    ],
    "2": [
        rule("HOSPICE-2-PATIENT", {"const": True}, [{"kind": "record_exists", "join": "TO_PATIENT"}], "E_RELATED_RECORD_MISSING",
             "Nessuna anagrafica per questa presa in carico.", C, place("24", "45", "46"), "D-12"),
        date_order("REQUEST-DATE", "27", ("<=", "28"), "La data di richiesta è successiva alla data di ricezione."),
        date_order("RECEPTION-DATE", "28", ("<=", "20"), "La data di ricezione della richiesta è successiva alla data di ricovero."),
        date_order("DISCHARGE-DATE", "43", (">=", "20"), "La data di dimissione precede la data di ricovero."),
        # The first failure is the only one reported, so a wrong year hides the quarter.
        rule("HOSPICE-2-PERIOD", present("43")[0],
             [{"kind": "derived_compare", "derived_value": f"discharge_{value}", "operator": "==", "value": {"parameter": parameter}}
              for value, parameter in (("year", "anno"), ("quarter", "trimestre"))],
             "E_HOSPICE_REPORTING_PERIOD", "La data di dimissione non cade nel trimestre dell’invio.", D, place("43"), "D-01, G-01"),
    ],
}
TABLES = "Tabella non fornita: solo controllo della forma."
DEFERRED = {
    "1": [
        deferred("HOSPICE-1-CODE-TABLES", ["11", "13", "14", "15", "18", "19"], TABLES, "D-09"),
        deferred("HOSPICE-1-IDENTIFIER", ["2"], "La fonte non descrive la forma dei codici né che cosa scrivere con tipo 9.", "D-07"),
        deferred("HOSPICE-1-RESIDENTS", ["5", "6"], "Previsti per i residenti in Veneto: la fonte non li vieta agli altri.", "D-07"),
    ],
    "2": [
        deferred("HOSPICE-2-HISTORY", KEYS["2"], "Altri controlli sullo storico, oltre all’unicità delle chiavi: per ora l’autore non li prevede.", "D-01"),
        deferred("HOSPICE-2-NON-CLINICAL", ["30", "33", "34"], "Coerenza fra motivo prevalente e motivi non clinici: l’autore non l’ha attivata.", "D-03"),
        deferred("HOSPICE-2-TARIFF-DATE", ["25"], "Tariffa vigente alla dimissione: tariffario non fornito.", "D-10"),
    ],
}


# --- Submission and history ---------------------------------------------------
# The operator reads these names in the desktop form. The version starts with
# the discharges of 2027 (D-06) and a submission has one company (D-01).
PARAMETERS = [{"id": "azienda", "type": "string", "allowed_values": sioc.COMPANY6[0]["values"]},
              {"id": "anno", "type": "integer", "min": 2027, "max": 9999}, {"id": "trimestre", "type": "integer", "min": 1, "max": 4}]
RECORD_KEYS = [{"trace": t, "key": "record_key"} for t in NAMES]
PERSISTENCE = {
    "namespace_parameters": ["azienda"],
    "namespace_bindings": [{"trace": "1", "field": "17", "parameter": "azienda", "comparison": "logical_text_exact",
                            "error_code": "E_NAMESPACE_VALUE_MISMATCH",
                            "message_template": "L’azienda di erogazione non coincide con quella dell’invio."}],
    "version_compatibility": {"kind": "same_schema_version"}, "run_uniqueness": RECORD_KEYS, "cross_run_audit": RECORD_KEYS,
    "history_identity_invariants": [], "snapshot": None, "temporal_rules": [],
    "storage_protection": "external_secure_configuration_required",
    "cross_run_validation": {
        "content_identity": "fixed_width_record_bytes_without_terminator.v1", "year_parameter": "anno", "quarter_parameter": "trimestre",
        "traces": [{"trace": t, "mode": "reject_previously_seen", "duplicate_in_second_pass": False,
                    "reuse_error": "E_HOSPICE_KEY_ALREADY_SENT", "missing_error": "E_MISSING_PREVIOUS_RECORD"} for t in NAMES]},
}


# --- Schema ------------------------------------------------------------------
def physical(f):
    if f["id"] == "25":
        return {"type": "decimal", "start": f["start"], "length": f["length"], "scale": 2, "decimal_separator": ".",
                "sign_policy": "unsigned", "alignment": {"kind": "exact"}}
    return sioc.physical({**f, "type": "Data" if f["type"] == "D" else f["type"]})


def field(f):
    phys, obligation = physical(f), f["obligation"].split()[0]
    constraints = DOMAIN.get(f["id"], ([],))[0]
    if phys["type"] == "date":
        constraints = [{"kind": "date", "format": "DDMMYYYY", "calendar_valid": True}]
    assert (obligation == "NBB") == (f["id"] in PRESENCE), f["id"]
    return {"id": f["id"], "name": " ".join(f["name"].split()), "physical": phys, "missing_value": {"kind": "spaces"},
            "presence": {"base": "required" if obligation == "OBB" else "optional",
                         "required_if": PRESENCE.get(f["id"], ([],))[0], "forbidden_if": []},
            "constraints": constraints,
            "regulatory_metadata": {"source_page": f["page"], "source_type": f["type"], "source_obligation": " ".join(f["obligation"].split()),
                                    "source_key_marker": f["key"], "source_note": f["instructions"]}}


def build():
    raw = (SCHEMA.parent / DATASET).read_bytes()
    table = json.loads(raw)
    traces = []
    for t in NAMES:
        fields = [f for f in SOURCE if f["trace"] == t]
        assert [f["id"] for f in fields if f["key"]] == KEYS[t]
        traces.append({
            "id": t, "name": NAMES[t], "record_length": fields[-1]["start"] + fields[-1]["length"] - 1,
            "fields": [field(f) for f in fields],
            "record_key": {"fields": KEYS[t], "uniqueness_scope": "trace", "error_code": "E_DUPLICATE_RECORD_KEY"},
            "joins": JOINS[t], "identity": [{"target": "episode_id", "field": KEYS[t][0]}],
            "named_conditions": {}, "derived_values": DERIVED[t], "repeated_groups": [],
            "rules": RULES[t], "documented_non_executable_rules": DEFERRED[t],
        })
    return {
        "schema_format_version": 3, "flow_id": "HOSPICE", "schema_version": VERSION, "regulatory_version": "2026-11",
        "source": {"title": PDF, "sha256": PDF_SHA, "authority": "Regione del Veneto", "last_update": "2026-11",
                   "status": "RUNTIME_CANDIDATE", "full_normative_compliance": False, "decisions": "docs/normative/hospice/decisions.md"},
        "encoding": {"mode": "runtime_required", "position_unit": "byte"},
        "required_capabilities": ["local.v1", "expressions.v1", "joins.v1", "derived.substring.v1", "derived.calendar_quarter.v1", "parameters.compare.v1",
                                  "persistence.namespace_binding.v1", "persistence.audit.v1", "persistence.cross_run.v1"],
        "parameters": PARAMETERS,
        "reference_data": [{"id": "ICD10", "dataset_id": table["dataset_id"], "version": table["version"], "path": DATASET,
                            "sha256": hashlib.sha256(raw).hexdigest(), "metadata_attributes": []}],
        "traces": traces, "persistence_policy": PERSISTENCE,
    }


# --- Matrix ------------------------------------------------------------------
GENERAL = [
    ("Alfanumerici a sinistra con spazi; vuoti a spazi", "regola 1", "`right_pad`, `missing_value: spaces`", C, "", "ogni_campo_obbligatorio_vuoto"),
    ("Numerici a destra con zeri; vuoti a spazi", "regola 2", "`left_pad`, `missing_value: spaces`", C, "", "ogni_campo_numerico_o_data, punteggi_vuoti, karnofsky_zero"),
    ("Importi con due decimali e punto", "regola 3", "`decimal` in 25", C, "D-10", "tariffa_con_virgola, tariffa_senza_decimali"),
    ("ICD-10-IM per le dimissioni dal 1° gennaio 2027", "regola 4", "`reference_data` in 29, 31-34 e 38-41", C, "D-05, D-06", "patologia_icd9"),
    ("Segni e sintomi più frequenti", "tabelle 1 e 2, p. 10-12", "`reference_data` con `fallback_values`", C, "D-05", "codici_delle_tabelle_allegate"),
    ("Una chiave sola fra i trimestri di un’azienda", "decisione dell’autore", "`cross_run_validation` con `quarter_parameter`, `E_HOSPICE_KEY_ALREADY_SENT`", D, "D-01", "unicita_fra_trimestri"),
    ("Una sola azienda per invio", "decisione dell’autore", "`namespace_bindings` su 17, `E_NAMESPACE_VALUE_MISMATCH`", D, "D-01", "una_azienda_per_invio"),
    ("OBB, FAC, NBB", "legenda", "`required`, `optional`, `required_if`", C, "", "ogni_campo_obbligatorio_vuoto"),
]


def matrix(schema):
    cases = json.loads(CASES.read_text())["cases"]
    out = ["# HOSPICE novembre 2026: matrice di tracciabilità", "",
           f"Generata da `docs/verification/generate_hospice_schema.py`. Fonte: `{PDF}`, pagina e posizione iniziale.",
           "Stati: CONFERMATA, DERIVATA, LIMITE ACCETTATO. I riferimenti D-nn e G-nn sono in [decisions.md](decisions.md).",
           "I test sono casi di `tests/fixtures/HOSPICE/cases.json` o funzioni di `tests/hospice_schema.rs`.", "",
           "## Regole generali, p. 3, e allegati", "", "| Requisito | Fonte | Primitiva | Stato | Rif. | Test |", "|---|---|---|---|---|---|",
           *(f"| {' | '.join(row)} |" for row in GENERAL), ""]
    for t in schema["traces"]:
        out += [f"## Tracciato {t['id']}: {len(t['fields'])} campi, {t['record_length']} byte", "",
                f"Chiave: {', '.join(t['record_key']['fields'])}, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.", "",
                "| Campo | Fonte | Nome | Obbligo: fonte → schema | Dominio: primitiva | Stato | Rif. | Test |", "|---|---|---|---|---|---|---|---|"]
        for f in t["fields"]:
            p, m, fid = f["physical"], f["regulatory_metadata"], f["id"]
            shown = f"`{f['presence']['base']}`" + (" + `required_if`" if f["presence"]["required_if"] else "")
            kinds = ", ".join(sorted({f"`{c['kind']}`" for c in f["constraints"]})) or f"`{p['type']}`"
            _, status, refs = DOMAIN.get(fid, (None, C, PRESENCE.get(fid, (None, None, ""))[2]))
            tests = [c["id"] for c in cases if fid in c["set"]]
            if f["presence"]["base"] == "required": tests.append(sioc.GENERIC["required"])
            if any(c["kind"] == "allowed_values" for c in f["constraints"]): tests.append(sioc.GENERIC["domain"])
            if p["type"] in ("numeric", "date"): tests.append(sioc.GENERIC["type"])
            out.append(f"| {fid} | p. {m['source_page']}, pos. {p['start']}/{p['length']}, {m['source_type']} | {f['name']} | "
                       f"{m['source_obligation']} → {shown} | {kinds} | {status} | {refs} | {', '.join(tests or ['valido'])} |")
        out += ["", "| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |", "|---|---|---|---|---|---|---|"]
        for r in t["rules"]:
            m = r["regulatory_metadata"]
            kinds = ", ".join(sorted({f"`{a['constraint']['kind'] if a['kind'] == 'constraint' else a['kind']}`" for a in r["assertions"]}))
            tests = [c["id"] for c in cases if r["id"] in c.get("rules", [])]
            assert tests, r["id"]
            out.append(f"| {r['id']} | {m['source']} | {kinds} | `{r['error_code']}` | {m['status']} | {m['decision']} | {', '.join(tests)} |")
        out += ["", "| Requisito non eseguito | Campi | Motivo | Stato |", "|---|---|---|---|"]
        for r in t["documented_non_executable_rules"]:
            stat = L
            out.append(f"| {r['id']} | {', '.join(r['fields'])} | {r['reason']} | {stat}, {r['decision_reference']} |")
        out.append("")
    return "\n".join(out)


def fixtures(schema):
    """The base record of each trace, for the bundle and desktop tests."""
    base = json.loads(CASES.read_text())["base"]
    out = {}
    for t in schema["traces"]:
        row = bytearray(b" " * t["record_length"])
        for f in t["fields"]:
            value, at = base.get(f["id"], "").encode(), f["physical"]["start"] - 1
            row[at:at + len(value)] = value
        out[CASES.parent / t["id"] / "valid.dat"] = row.decode() + "\n"
    return out


def main():
    schema = build()
    text = json.dumps(schema, ensure_ascii=False, indent=1) + "\n"
    outputs = {SCHEMA: text, EMBEDDED: text, MATRIX: matrix(schema), **fixtures(schema)}
    if sys.argv[1:] == ["--write"]:
        for path, text in outputs.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.encode())
    elif sys.argv[1:]:
        sys.exit("usage: generate_hospice_schema.py [--write]")
    elif stale := [str(p.relative_to(ROOT)) for p, t in outputs.items() if not p.exists() or p.read_bytes() != t.encode()]:
        sys.exit(f"stale: {', '.join(stale)}")
    print("HOSPICE schema:", {t["id"]: (len(t["fields"]), t["record_length"], len(t["rules"])) for t in schema["traces"]})


if __name__ == "__main__":
    main()
