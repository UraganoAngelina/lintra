#!/usr/bin/env python3
"""SIOC November 2026: source transcription + formalization -> canonical schemas and matrix.

fields.json is the literal PDF table (what the source says); this file holds
only the formalization (what Lintra checks). Two schemas: the operational one
with traces 1-3 (DEC-SIOC-SCOPE-01) and the complete one, which adds 4.1 and
4.2 and is not distributed. Default mode compares, --write writes.
"""
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "docs/normative/sioc/2026-11"
VERSION, COMPLETE_VERSION = "2026-11.runtime-candidate.1", "2026-11.complete.1"
SCHEMA = ROOT / f"schemas/operational/SIOC/{VERSION}/flow.json"
EMBEDDED = ROOT / f"bundles/embedded/schemas/SIOC/{VERSION}/flow.json"
COMPLETE = ROOT / f"schemas/sioc/{COMPLETE_VERSION}/flow_schema.json"
MATRIX = DOC / "traceability.md"
CASES = ROOT / "tests/fixtures/SIOC/2026-11/cases.json"
FIXTURES = CASES.parent
PDF = "SIOC_tracciato_regionale_ICD10_202611.pdf"
PDF_SHA = "f8f311ec2add5f4ea1293883e9d4366767015ceb996d367b5d7d7314770ebe5e"
# History is the April one (D-02): same parameters, same policy.
APRIL = json.loads((ROOT / "schemas/operational/SIOC/2026-04-20.cross-run-monthly.1/flow.json").read_text())
APRIL_COMPLETE = json.loads((ROOT / "schemas/sioc/2026-04-20.cross-run.1/flow_schema.json").read_text())
# Written by build_icd10_membership.py.
DATASETS = {"ICD10": "data/icd10-membership.json", "CIPI": "data/cipi-membership.json", "ICPC": "data/icpc-membership.json"}

SOURCE = json.loads((DOC / "fields.json").read_text())
C, D, L = "CONFERMATA", "DERIVATA", "LIMITE ACCETTATO"
OPERATIONAL = ["1", "2", "3"]
NAMES = {"1": "Dati anagrafici assistito", "2": "ADT", "3": "Valutazione",
         "4.1": "Tracciato regionale UDO", "4.2": "Tracciato regionale atti LR 22/2002"}


def trace_of(fid):
    return next(f["trace"] for f in SOURCE if f["id"] == fid)


def span(prefix, first, last):
    return [f"{prefix}.{n}" for n in range(first, last + 1)]


def ref(fid, join=None):
    return {"trace": trace_of(fid), "field": fid, "join": join} if join else {"field": fid}


def allowed(*values):
    return [{"kind": "allowed_values", "target": "raw", "values": list(values)}]


def digits(first, last, width, *extra):
    return allowed(*(str(v).zfill(width) for v in [*range(first, last + 1), *extra]))


def regex(pattern, match="required"):
    return [{"kind": "regex", "match": match, "target": "logical", "pattern": rf"\A(?:{pattern})\z" if match == "required" else pattern}]


def lookup(dataset):
    return [{"kind": "reference_data", "datasets": [dataset], "fallback_values": [], "metadata_bindings": []}]


def present(*fids, join=None):
    return [{"is_present": {"ref": ref(f, join)}} for f in fids]


def eq(fid, value, join=None):
    return {"eq": {"ref": ref(fid, join), "value": value}}


def when(fid, value, *others):
    """Total condition. An undetermined local condition stops the whole run, so
    a blank field must make it False."""
    return {"and": [*present(fid, *others), eq(fid, value)]}


def one_of(op, fid, values, join=None):
    return {op: {"ref": ref(fid, join), "values": list(values)}}


def cond(name):
    return {"condition": name}


# --- Field domains: id -> (constraints, status, decisions) -------------------
CODE3 = regex("[0-9A-Za-z]{3}")
COMPANIES = [*(str(n) for n in range(501, 510)), "901", "912", "952"]
COMPANY6 = allowed(*("050" + c for c in COMPANIES))
NOT_ZEROS = regex("^0+$", "forbidden")
UPPERCASE = regex("[a-z]", "forbidden")
PROBLEMS = digits(0, 10, 2, 99)
FIVE = ["00", "02", "05", "08", "10"]
ANONYMOUS_ID = "A" * 20
NO_CARE = "0" * 20
# Value for a deceased patient at discharge, and the ordinary domain (None: not listed by the source).
DEATH = {"3.8": ("99", FIVE), "3.9": ("9", list("01245")), "3.10": ("9", list("01245")),
         **{f: ("99", FIVE) for f in ("3.11", "3.12", "3.13", "3.14", "3.18")},
         "3.15": ("99", ["00", "03", "07", "12", "15"]),
         "3.16": ("99", ["00", "03", "07", "10", "11", "12", "14", "15"]),
         "3.20": ("99", [f"{n:02d}" for n in range(0, 81, 5)]), "3.21": ("99", ["00", "10", "15", "25"]),
         "3.22": ("99", None), "3.23": ("9", list("123")), "3.33": ("9", list("123"))}

DOMAIN = {
    **{f: (NOT_ZEROS, C, "D-04") for f in ("1.1", "2.1", "3.1")},
    "1.3": (allowed("01", "02", "03", "04", "05", "09", "97", "98"), C, ""),
    "1.7": (UPPERCASE, C, "D-13"), "1.8": (UPPERCASE, C, "D-13"),
    "1.10": (digits(1, 3, 1), C, ""), "1.11": (CODE3, C, "D-09"),
    "1.12": (digits(1, 7, 1, 9), C, ""), "1.13": (CODE3, C, "D-09"), "1.14": (CODE3, C, "D-09"),
    "1.15": (regex("[0-9]{6}|999[0-9A-Za-z]{3}"), C, "D-09"), "1.16": (digits(1, 9, 2, 99), C, ""),
    **{f: (COMPANY6, C, "D-08") for f in ("1.17", "2.49", "3.35")},
    "2.2": (digits(1, 13, 2), C, ""), "2.3": (allowed("1"), C, ""), "2.7": (digits(0, 9, 1), C, ""),
    "2.10": (regex("[0-9]{6}"), C, "D-06, D-09"), "2.11": (digits(1, 4, 1), C, ""), "2.12": (digits(1, 2, 1), C, ""),
    **{f: (PROBLEMS, C, "") for f in span(2, 13, 22)},
    "2.23": (digits(1, 5, 1), C, ""), "2.24": (digits(1, 5, 1, 9), C, ""), "2.25": (digits(1, 2, 1), C, ""),
    "2.26": (regex("[0-9]{6}[0-9A-Za-z]{6}"), C, "D-09, D-14"), "2.28": (digits(1, 8, 2, 99), C, ""),
    "2.29": (CODE3, C, "D-09"), "2.30": (CODE3, C, "D-09"),
    **{f: (lookup("ICD10"), C, "D-10") for f in span(2, 32, 37)},
    **{f: (lookup("CIPI"), C, "D-11") for f in span(2, 38, 48)},
    "3.3": (digits(1, 2, 1), C, ""), **{f: (lookup("ICPC"), D, "D-10") for f in ("3.5", "3.6", "3.7")},
    **{f: (allowed(*values, death), C, "") for f, (death, values) in DEATH.items() if values},
    "3.17": (digits(0, 1, 1), C, "D-15"), "3.19": (regex("[01]{16}0000"), C, "D-03"),
    "3.24": ([{"kind": "numeric_range", "min": 0, "max": 90}], C, ""),
    "3.25": (digits(1, 3, 1), C, ""), "3.26": (digits(1, 4, 1), C, ""), "3.32": (digits(1, 4, 1), C, ""),
    "3.34": (regex("0[0-9]{2}|100|999"), C, "D-05"),
    "4.3": (allowed("1"), C, ""), "4.4": (digits(1, 4, 1), C, ""), "4.5": (digits(1, 2, 1), C, ""),
    "4.7": (allowed("050"), C, "D-08"), "4.8": (allowed(*COMPANIES), C, "D-08"),
    "4.9": (regex("[0-9]{6}"), C, "D-09"), "4.13": (digits(1, 10, 2), C, ""), "4.14": (regex("[0-9]{6}"), C, "D-09"),
    "4.23": (digits(1, 2, 1), C, ""), "4.24": (digits(1, 2, 1), C, ""), "4.28": (digits(1, 5, 1), C, ""),
}

# --- Presence: id -> (required_if, forbidden_if, status, decisions); base optional ---
EXTERNAL_ORIGIN = ("01", "02")
PRESENCE = {
    "1.4": ([cond("team")], [cond("not_team")], D, "D-14"),
    "1.5": ([], [cond("anonymous")], C, ""), "1.6": ([], [cond("anonymous")], C, "D-14"),
    "1.7": ([cond("anonymous")], [], C, ""), "1.8": ([cond("anonymous")], [], C, ""),
    "1.9": ([cond("not_anonymous")], [cond("anonymous")], C, ""),
    "2.10": ([cond("ssr_pays")], [], D, "D-06"),
    "2.11": ([cond("self_pays")], [cond("ssr_pays")], D, "D-14"),
    "2.26": ([], [cond("no_cot")], D, "D-14"),
    "2.29": ([cond("from_facility")], [], C, "D-14"),
    "2.30": ([{"and": [cond("from_facility"), cond("from_veneto")]}], [], C, "D-14"),
    "2.31": ([{"and": [cond("from_registered_facility"), cond("from_veneto")]}], [], C, "D-14"),
    **{f: ([], [], C, "D-12") for f in span(2, 33, 37)},
    # The other half depends on the discharge mode, in trace 2: rules below.
    "3.19": ([cond("admission")], [], C, "D-03"), "3.34": ([], [], C, "D-05"),
    "3.25": ([cond("admission")], [cond("discharge")], C, "D-07"),
    **{f: ([cond("discharge")], [cond("admission")], C, "D-07") for f in span(3, 26, 32)},
}
CONDITIONS = {
    "1": {"anonymous": when("1.3", "98"), "team": when("1.3", "04"),
          "not_anonymous": {"and": [*present("1.3"), {"not": eq("1.3", "98")}]},
          "not_team": {"and": [*present("1.3"), {"not": eq("1.3", "04")}]}},
    "2": {"ssr_pays": when("2.12", "1"), "self_pays": when("2.12", "2"), "no_cot": when("2.25", "2"),
          "from_facility": {"and": [*present("2.2"), one_of("not_in", "2.2", EXTERNAL_ORIGIN)]},
          "from_registered_facility": {"and": [*present("2.2"), one_of("not_in", "2.2", (*EXTERNAL_ORIGIN, "04", "09"))]},
          # The sending region is the first half of 2.49, always 050 (D-08).
          "from_veneto": when("2.29", "050"),
          "admission_from_2026": {"and": [*present("2.5"), *({"derived_compare": {"derived_value": "admission_year", "operator": op, "value": v}}
                                                              for op, v in ((">=", "2026"), ("<=", "9999")))]}},
    "3": {"admission": when("3.3", "1"), "discharge": when("3.3", "2")},
}
CTX1, CTX2 = "trace3_to_trace1_context", "trace3_to_trace2_context"
CONDITIONS["3"]["deceased"] = {"and": [cond("discharge"), eq("2.7", "8", CTX2)]}


def substring(fid, start, length):
    return {"kind": "substring", "source_ref": ref(fid), "target": "raw", "start": start, "length": length}


DERIVED = {
    "1": {"town_prefix": substring("1.15", 1, 3)}, "2": {"admission_year": substring("2.5", 5, 4), "discharge_year": substring("2.6", 5, 4), "discharge_month": substring("2.6", 3, 2)},
    "3": {"age_at_admission": {"kind": "calendar_year_delta", "birth_date_ref": ref("1.9", CTX1),
                               "reference_date_ref": ref("2.5", CTX2), "date_format": "DDMMYYYY"}},
}


# --- Rules -------------------------------------------------------------------
def rule(rid, condition, assertions, code, message, status, source, refs=""):
    return {"id": rid, "when": condition, "assertions": assertions, "error_code": code, "message_template": message,
            "regulatory_metadata": {"status": status, "source": source, "decision": refs}}


def check(fid, constraints):
    return [{"kind": "constraint", "field": ref(fid), "constraint": c} for c in constraints]


def compare(left, operator, right, kind, join=None):
    return [{"kind": "field_compare", "left": {"ref": ref(left)}, "operator": operator,
             "right": {"ref": ref(right, join)}, "value_type": kind}]


def and_(*parts):
    return {"and": list(parts)}


def place(fid):
    return f"{fid}, p. {next(f['page'] for f in SOURCE if f['id'] == fid)}"


def has_parent(join, code="E_MISSING_PARENT_RECORD"):
    target = next(j["target_trace"] for t in JOINS.values() for j in t if j["id"] == join)
    return rule(f"REL-{join}", {"const": True}, [{"kind": "record_exists", "join": join}], code,
                f"Nessun record del tracciato {target} per questo ricovero." if target in "123" else "Nessun record del tracciato 4.1 per questa struttura.",
                C, "campi chiave comuni", "D-02")


def related(policy, code, message, error=None):
    return {"policy": policy, **({"error_code": error} if error else {}), "diagnostic": {"code": code, "message_template": message}}


def join(jid, source, target, cardinality, record, trace=None):
    return {"id": jid, "target_trace": trace_of(target[0]), "source_fields": source, "target_fields": target,
            "cardinality": cardinality, "scope": "current_submission", "namespace_parameters": [],
            "on_missing_record": record, "on_missing_trace": trace or record}


KEYS = {t: [f["id"] for f in SOURCE if f["trace"] == t and f["key"]] for t in NAMES}
EPISODE = {"1": KEYS["1"], "2": KEYS["2"], "3": [k for k in KEYS["3"] if k != "3.2"]}
PARENT = related("violation", "RELATED_RECORD_ABSENT", "Record correlato richiesto assente.", "E_MISSING_PARENT_RECORD")
UNAVAILABLE = related("unknown", "W_SIOC_CONTEXT_UNAVAILABLE", "Tracciato collegato non disponibile.")


def context(jid, source, target):
    """Same relation as the mandatory join: the missing parent is reported there, once."""
    return join(jid, EPISODE[source], EPISODE[target], "zero_or_one",
                related("not_applicable", "RELATED_RECORD_ABSENT", f"Record del tracciato {target} assente: confronto non applicabile."), UNAVAILABLE)


def itself(trace, key):
    """An invalid date makes a comparison undetermined: only the second pass can
    report that without stopping the run, and a join is what selects it."""
    note = related("unknown", "W_SIOC_DATE_NOT_EVALUABLE", "Date non confrontabili.")
    return join(f"trace{trace.replace('.', '')}_self", key, key, "exactly_one", note)


JOINS = {
    "1": [join("trace1_to_trace2_episode", EPISODE["1"], EPISODE["2"], "zero_or_one",
               related("not_applicable", "RELATED_RECORD_ABSENT", "Anagrafica presente; dati del ricovero correlato assenti"))],
    "2": [join("trace2_to_trace1", EPISODE["2"], EPISODE["1"], "exactly_one", PARENT),
          context("trace2_to_trace1_context", "2", "1"), itself("2", EPISODE["2"])],
    "3": [join("trace3_to_trace2", EPISODE["3"], EPISODE["2"], "exactly_one", PARENT),
          join("trace3_to_trace1", EPISODE["3"], EPISODE["1"], "exactly_one", PARENT),
          context(CTX2, "3", "2"), context(CTX1, "3", "1")],
    "4.1": [itself("4.1", KEYS["4.1"])],
    "4.2": [join("trace42_to_trace41", ["4.20", "4.21"], ["4.1", "4.2"], "one_or_many", PARENT),
            join("revoking_act", ["4.30"], ["4.22"], "zero_or_many",
                 related("violation", "RELATED_RECORD_ABSENT", "Atto revocante non presente fra gli atti dell’invio.", "E_RELATED_RECORD_MISSING"), UNAVAILABLE)],
}

DIAGNOSES = span(2, 32, 37)
NOT_DECEASED = {"not": cond("deceased")}


def deceased_pair(fid):
    """Two rules, not one: each points at the field and says which way it failed."""
    value, _ = DEATH[fid]
    n = fid.split(".")[1]
    # D-15: for 3.21 the author ties 99 to 2.7 = 8 alone, so the admission evaluation may have it too.
    alive, where = ({"not": eq("2.7", "8", CTX2)}, "se il paziente è deceduto") if fid == "3.21" else (NOT_DECEASED, "nella dimissione per decesso")
    return [rule(f"SIOC-3-{n}-DECEASED", and_(*present(fid), cond("deceased")), check(fid, allowed(value)), "E_SIOC_DECEASED_VALUE",
                 f"Dimissione per decesso (2.7 = 8): {{field_id}} deve valere {value}.", C, place(fid), "D-16"),
            rule(f"SIOC-3-{n}-NOT-DECEASED", and_(*present(fid), alive), check(fid, regex(f"^{value}$", "forbidden")), "E_SIOC_DECEASED_VALUE",
                 f"Il valore {value} di {{field_id}} è ammesso solo {where} (2.7 = 8).", C, place(fid), "D-15" if fid == "3.21" else "D-16")]


ABROAD = "E_SIOC_ABROAD_RESIDENCE"
RULES = {
    "1": [
        rule("SIOC-1-ANONYMOUS-ID", and_(cond("anonymous"), *present("1.2")), check("1.2", allowed(ANONYMOUS_ID)), "E_SIOC_ANONYMOUS",
             "Con tipo identificativo 98 l’identificativo è la lettera A ripetuta 20 volte.", C, place("1.2")),
        *(rule(f"SIOC-1-ANONYMOUS-{n}", and_(cond("anonymous"), *present(f)),
               check(f, [{"kind": "allowed_values", "target": "logical", "values": ["ANONIMO"]}]), "E_SIOC_ANONYMOUS",
               "Con tipo identificativo 98 {field_name} deve essere ANONIMO.", C, place(f)) for f, n in (("1.7", "SURNAME"), ("1.8", "NAME"))),
        rule("SIOC-1-ABROAD-REGION", when("1.13", "999", "1.14", "1.15"),
             [{"kind": "condition_true", "condition": eq("1.14", "999")}, *check("1.15", regex("999[0-9A-Za-z]{3}"))], ABROAD,
             "Regione 999 (estero o senza fissa dimora): l’azienda deve essere 999 e il comune deve iniziare con 999.", D, "1.13, 1.14 e 1.15, p. 2", "D-09"),
        rule("SIOC-1-ABROAD-UNIT", when("1.14", "999", "1.13"), check("1.13", allowed("999")), ABROAD,
             "Azienda di residenza 999: anche la regione deve essere 999.", D, "1.13 e 1.14, p. 2", "D-09"),
        rule("SIOC-1-ABROAD-TOWN", and_(*present("1.13", "1.15"), {"derived_compare": {"derived_value": "town_prefix", "operator": "==", "value": "999"}}),
             check("1.13", allowed("999")), ABROAD,
             "Comune 999 (estero o senza fissa dimora): anche la regione deve essere 999.", D, "1.13 e 1.15, p. 2", "D-09"),
        # Never a violation: an episode without trace 2 is reported as not applicable (DEC-05-SIOC-OPTIONAL-PARENT).
        rule("SIOC-1-EPISODE", {"const": True}, [{"kind": "record_exists", "join": "trace1_to_trace2_episode"}], "E_RELATED_RECORD_MISSING",
             "Anagrafica presente; dati del ricovero correlato assenti", D, "campi chiave comuni", "D-02"),
    ],
    "2": [
        rule("SIOC-2-ID-FORMAT", and_(*present("2.1"), cond("admission_from_2026")),
             check("2.1", [*regex("[0-9]{8}"), *regex("^[0-9]{2}0{6}$", "forbidden")]), "E_SIOC_RECORD_NUMBER",
             "Ricovero dal 2026: il numero della scheda ha 2 cifre per l’anno e 6 per il progressivo, diverso da zero.", C, place("2.1"), "D-04"),
        rule("SIOC-2-ID-YEAR", and_(*present("2.1"), cond("admission_from_2026")),
             [{"kind": "substring_equals_derived_year", "field": ref("2.1"), "start": 1, "length": 2, "source_ref": ref("2.5", "trace2_self"),
               "source_format": "DDMMYYYY", "year_digits": 2}], "E_SIOC_RECORD_NUMBER",
             "Le prime 2 cifre del numero della scheda devono essere l’anno di ricovero.", C, place("2.1"), "D-04"),
        rule("SIOC-2-DISCHARGE-DATE", and_(*present("2.5", "2.6")), compare("2.6", ">=", "2.5", "date", "trace2_self"), "E_TEMPORAL_ORDER",
             "La data di dimissione precede la data di ricovero.", C, place("2.5")),
        rule("SIOC-2-REQUEST-DATE", and_(*present("2.4", "2.5")), compare("2.4", "<=", "2.5", "date", "trace2_self"), "E_TEMPORAL_ORDER",
             "La data di richiesta di accoglimento è successiva alla data di ricovero.", D, place("2.4"), "D-06"),
        rule("SIOC-2-PAYER", and_(cond("ssr_pays"), *present("2.10")),
             [{"kind": "equals_concat", "field": ref("2.10"), "parts": [ref(f, "trace2_to_trace1_context") for f in ("1.13", "1.14")]}],
             "E_SIOC_PAYER_MISMATCH", "Quota a carico del SSR: l’azienda pagante deve essere regione e azienda di residenza dell’assistito (1.13 e 1.14).",
             D, place("2.10"), "D-06"),
        *(rule(f"SIOC-2-DUPLICATE-DIAGNOSIS-{i + 1}-{j + 1}", and_(*present(a, b)), compare(b, "!=", a, "bytes"), "E_SIOC_DUPLICATE_DIAGNOSIS",
               f"Il codice diagnosi {j + 1} ripete il codice diagnosi {i + 1}.", C, place("2.32"), "D-12")
          for i, a in enumerate(DIAGNOSES) for j, b in enumerate(DIAGNOSES) if i < j),
        # G-02: the first failure is the only one reported, so a wrong year hides the month.
        rule("SIOC-2-PERIOD", present("2.6")[0],
             [{"kind": "derived_compare", "derived_value": "discharge_year", "operator": "==", "value": {"parameter": "reporting_year"}},
              {"kind": "derived_compare", "derived_value": "discharge_month", "operator": "<=", "value": {"parameter": "reporting_month"}}],
             "E_SIOC_REPORTING_PERIOD", "La data di dimissione deve cadere fra il 1° gennaio e la fine del mese dell’invio.",
             C, "periodicità di trasmissione, p. 9", "G-02"),
        has_parent("trace2_to_trace1"),
    ],
    "3": [
        *(r for f in DEATH for r in deceased_pair(f)),
        rule("SIOC-3-19-DECEASED", and_(*present("3.19"), cond("deceased")), check("3.19", allowed(NO_CARE)), "E_SIOC_DECEASED_VALUE",
             "Dimissione per decesso (2.7 = 8): 3.19 va lasciato a spazi o a 20 zeri.", C, place("3.19"), "D-03"),
        rule("SIOC-3-19-REQUIRED", and_(cond("discharge"), {"not": eq("2.7", "8", CTX2)}), [{"kind": "field_present", "field": ref("3.19")}],
             "E_CONDITIONAL_REQUIRED", "3.19 può restare vuoto solo nella dimissione per decesso; senza prestazioni si scrivono 20 zeri.", C, place("3.19"), "D-03"),
        rule("SIOC-3-24-DECEASED", and_(*present("3.24"), cond("deceased")), check("3.24", allowed("00")), "E_SIOC_DECEASED_VALUE",
             "Dimissione per decesso (2.7 = 8): il punteggio Karnofsky deve valere 00.", D, place("3.24"), "D-16"),
        rule("SIOC-3-24-NOT-DECEASED", and_(*present("3.24"), NOT_DECEASED), check("3.24", regex("^00$", "forbidden")), "E_SIOC_DECEASED_VALUE",
             "Il punteggio Karnofsky 00 è ammesso solo nella dimissione per decesso (2.7 = 8).", C, place("3.24"), "D-16"),
        rule("SIOC-3-26-DECEASED", and_(*present("3.26"), cond("deceased")), check("3.26", allowed("4")), "E_SIOC_DECEASED_VALUE",
             "Dimissione per decesso (2.7 = 8): l’esito funzionale deve valere 4.", D, place("3.26"), "D-16"),
        rule("SIOC-3-26-NOT-DECEASED", and_(*present("3.26"), NOT_DECEASED), check("3.26", regex("^4$", "forbidden")), "E_SIOC_DECEASED_VALUE",
             "L’esito funzionale 4 è ammesso solo nella dimissione per decesso (2.7 = 8).", D, place("3.26"), "D-16"),
        rule("SIOC-3-34-DECEASED", and_(*present("3.34"), cond("deceased")), check("3.34", allowed("999")), "E_SIOC_DECEASED_VALUE",
             "Dimissione per decesso (2.7 = 8): la scala di Barthel deve valere 999.", C, place("3.34"), "D-05"),
        rule("SIOC-3-34-NOT-DECEASED", and_(*present("3.34"), NOT_DECEASED), check("3.34", regex("^999$", "forbidden")), "E_SIOC_DECEASED_VALUE",
             "Il valore 999 della scala di Barthel è ammesso solo nella dimissione per decesso (2.7 = 8).", C, place("3.34"), "D-05"),
        # Without a birth date (anonymous patients) the age is unknown and nothing is asked.
        rule("SIOC-3-34-AGE", and_(*present("1.9", join=CTX1), {"derived_compare": {"derived_value": "age_at_admission", "operator": ">=", "value": 19}}),
             [{"kind": "field_present", "field": ref("3.34")}], "E_CONDITIONAL_REQUIRED",
             "Scala di Barthel richiesta: anno di ricovero meno anno di nascita da 19 in su.", C, place("3.34"), "D-05"),
        rule("SIOC-3-5-COVID", and_(cond("admission"), *present("3.5"), one_of("in", "2.2", ("07", "08"), CTX2)),
             check("3.5", [{"kind": "allowed_values", "target": "logical", "values": ["R83"]}]), "E_SIOC_COVID_PATHOLOGY",
             "Paziente COVID19 (2.2 = 07 o 08): nella valutazione al ricovero la patologia prevalente deve essere R83.", D, place("3.5"), "D-06"),
        has_parent("trace3_to_trace2"), has_parent("trace3_to_trace1"),
    ],
    "4.1": [rule("SIOC-41-VALIDITY", and_(*present("4.18", "4.19")), compare("4.18", "<=", "4.19", "date", "trace41_self"), "E_TEMPORAL_ORDER",
                 "La fine di validità precede l’inizio.", D, "4.18 e 4.19, p. 7", "D-17")],
    "4.2": [has_parent("trace42_to_trace41"),
            rule("SIOC-42-REVOKED-END", and_(*present("4.30")), [{"kind": "field_present", "field": ref("4.29")}], "E_CONDITIONAL_REQUIRED",
                 "Un atto revocato richiede la data di fine validità.", D, "4.29 e 4.30, p. 8", "D-17"),
            rule("SIOC-42-REVOKING-ACT", and_(*present("4.30")), [{"kind": "record_exists", "join": "revoking_act"}], "E_RELATED_RECORD_MISSING",
                 "L’atto revocante indicato non è fra gli atti dell’invio.", D, place("4.30"), "D-17")],
}
# D-06: the evaluation number is unique in the company, whatever the admission.
UNIQUE = {"3": [{"fields": ["3.2", "3.35"], "uniqueness_scope": "trace", "error_code": "E_SIOC_DUPLICATE_EVALUATION"}]}


def deferred(rid, fids, reason, decision):
    return {"id": rid, "fields": fids, "policy": "not_enforced_in_this_version", "reason": reason, "decision_reference": decision}


TABLES = "Tabella non fornita: solo controllo della forma."
DEFERRED = {
    "1": [
        deferred("SIOC-1-CODE-TABLES", ["1.11", "1.13", "1.14", "1.15", "1.18"], TABLES, "D-09"),
        deferred("SIOC-1-IDENTIFIER", ["1.2"], "Quale codice usare per ogni assistito non si ricava dal file; la fonte non chiede il controllo del codice fiscale.", "D-14"),
        deferred("SIOC-1-HEALTH-CODE", ["1.6"], "Facoltativo per i soli residenti in Veneto: la fonte non lo vieta agli altri.", "D-14"),
    ],
    "2": [
        deferred("SIOC-2-CODE-TABLES", ["2.8", "2.9", "2.10", "2.26", "2.29", "2.30", "2.31", "2.50"], TABLES, "D-09"),
        deferred("SIOC-2-DIAGNOSIS-SEX-AGE", DIAGNOSES, "Coerenza con sesso ed età: mancano i dati per codice e il compiler rifiuta metadata_bindings.", "G-01"),
        deferred("SIOC-2-ABSENCES", ["2.27"], "Assenze sotto le 24 ore e chiusura del ricovero: fatti non presenti nel file.", "D-15"),
    ],
    "3": [
        deferred("SIOC-3-CODE-TABLES", ["3.36"], TABLES, "D-09"),
        deferred("SIOC-3-COVID-OTHER", ["3.5"], "Pazienti COVID con provenienza diversa da 07 e 08: il file non li identifica.", "D-06"),
        deferred("SIOC-3-VCOG", ["3.22"], "La fonte non elenca i valori del punteggio.", "D-15"),
    ],
    "4.1": [deferred("SIOC-41-CODE-TABLES", ["4.1", "4.2", "4.9", "4.11", "4.14", "4.19.1"], TABLES, "D-09")],
    "4.2": [deferred("SIOC-42-CODE-TABLES", ["4.20", "4.21"], TABLES, "D-09"),
            deferred("SIOC-42-PREVIOUS-ACT", ["4.28"], "Nessun campo indica l’atto precedente.", "D-17")],
}


# --- Schema ------------------------------------------------------------------
def physical(f):
    at = {"start": f["start"], "length": f["length"]}
    if f["type"] == "Data":
        return {"type": "date", **at, "format": "DDMMYYYY", "alignment": {"kind": "exact"}}
    if f["type"] == "N":
        return {"type": "numeric", **at, "alignment": {"kind": "left_pad", "fill_byte": 48, "content_policy": "preserve_width"},
                "lexical": {"kind": "byte_set", "allowed_bytes": list(range(48, 58)), "lowercase_bytes": []}}
    assert f["type"] in ("AN", "A"), f["type"]
    return {"type": "alphanumeric", **at, "alignment": {"kind": "right_pad", "fill_byte": 32, "content_policy": "strip_trailing_fill"},
            "lexical": {"kind": "encoded_text"}}


def field(f):
    phys = physical(f)
    constraints = DOMAIN.get(f["id"], ([],))[0]
    if phys["type"] == "date":
        constraints = [{"kind": "date", "format": "DDMMYYYY", "calendar_valid": True}]
    required_if, forbidden_if, *_ = PRESENCE.get(f["id"], ([], []))
    assert f["obligation"] != "NBB" or f["id"] in PRESENCE, f["id"]
    return {"id": f["id"], "name": " ".join(f["name"].split()), "physical": phys, "missing_value": {"kind": "spaces"},
            "presence": {"base": "required" if f["obligation"] == "OBB" and f["id"] not in PRESENCE else "optional",
                         "required_if": required_if, "forbidden_if": forbidden_if},
            "constraints": constraints,
            "regulatory_metadata": {"source_page": f["page"], "source_type": f["type"], "source_obligation": f["obligation"],
                                    "source_key_marker": f["key"], "source_note": f["instructions"]}}


def reference_data():
    out = []
    for name, file in DATASETS.items():
        raw = (SCHEMA.parent / file).read_bytes()
        table = json.loads(raw)
        out.append({"id": name, "dataset_id": table["dataset_id"], "version": table["version"], "path": file,
                    "sha256": hashlib.sha256(raw).hexdigest(), "metadata_attributes": []})
    return out


def build(version, ids, history, status):
    traces = []
    for t in ids:
        fields = [f for f in SOURCE if f["trace"] == t]
        traces.append({
            "id": t, "name": NAMES[t], "record_length": fields[-1]["start"] + fields[-1]["length"] - 1,
            "fields": [field(f) for f in fields],
            "record_key": {"fields": KEYS[t], "uniqueness_scope": "trace", "error_code": "E_DUPLICATE_RECORD_KEY"},
            **({"unique_keys": UNIQUE[t]} if t in UNIQUE else {}),
            "joins": JOINS[t], "identity": [{"target": "sioc_record_id", "field": f"{t}.1"}] if t in OPERATIONAL else [],
            "named_conditions": CONDITIONS.get(t, {}), "derived_values": DERIVED.get(t, {}), "repeated_groups": [],
            "rules": RULES[t], "documented_non_executable_rules": DEFERRED[t],
        })
    sets = ["joins.sets.v1"] if "4.2" in ids else []
    return {
        "schema_format_version": 3, "flow_id": "SIOC", "schema_version": version, "regulatory_version": "2026-10-30",
        "source": {"title": PDF, "sha256": PDF_SHA, "authority": "Regione del Veneto", "last_update": "2026-10-30",
                   "embedded_title": "SIOC_tracciato_regionale_20261001_v06_bozza_ICD10", "status": status,
                   "full_normative_compliance": False, "decisions": "docs/normative/sioc/2026-11/decisions.md"},
        "encoding": {"mode": "runtime_required", "position_unit": "byte"},
        "required_capabilities": ["local.v1", "expressions.v1", "joins.v1", *sets, "derived.substring.v1", "derived.calendar_year_delta.v1", "parameters.compare.v1",
                                  "persistence.audit.v1", "persistence.cross_run.v1"],
        "parameters": history["parameters"], "reference_data": reference_data(), "traces": traces,
        "persistence_policy": history["persistence_policy"],
    }


# --- Matrix ------------------------------------------------------------------
GENERAL = [
    ("Alfanumerici a sinistra con spazi; vuoti a spazi", "punto 1", "`right_pad`, `missing_value: spaces`", C, "", "ogni_campo_obbligatorio_vuoto"),
    ("Numerici a destra con zeri; **vuoti a spazi** (prima zeri)", "punto 2, in rosso", "`left_pad`, `missing_value: spaces`", C, "D-07", "ogni_campo_numerico_o_data, v_ricovero_infezioni_a_zero"),
    ("Importi con due decimali e punto", "punto 3", "nessun campo SIOC è un importo", C, "", "-"),
    ("OBB, FAC, NBB", "legenda", "`required`, `optional`, `required_if` / `forbidden_if`", C, "", "ogni_campo_obbligatorio_vuoto"),
    ("ICD-10-IM e CIPI dal 1° gennaio 2027", "nuova codifica", "scelta della versione dello schema", D, "D-10", "dimissione_anno_precedente"),
    ("Invio mensile dei tracciati 1-3 dopo la dimissione", "periodicità", "`persistence_policy`, anno e mese", C, "D-02", "storico_mensile_a_ricopertura"),
    ("Ricopertura dall’inizio dell’anno", "periodicità", "`cross_run_validation: cumulative_identical`", C, "D-02", "storico_mensile_a_ricopertura"),
    ("4.1 e 4.2 a cura di Azienda Zero", "periodicità", "schema completo, fuori dal profilo operativo", C, "D-01", "profilo_operativo_e_completo"),
]
GENERIC = {"required": "ogni_campo_obbligatorio_vuoto", "domain": "ogni_dominio_chiuso", "type": "ogni_campo_numerico_o_data"}


def matrix(schema):
    cases = json.loads(CASES.read_text())["cases"]
    out = ["# SIOC novembre 2026: matrice di tracciabilità", "",
           f"Generata da `docs/verification/generate_sioc_schema.py`. Fonte: `{PDF}`, pagina e posizione iniziale.",
           "Stati: CONFERMATA, DERIVATA, LIMITE ACCETTATO, GAP DSL. I riferimenti D-nn e G-nn sono in [decisions.md](decisions.md).",
           "I test sono casi di `tests/fixtures/SIOC/2026-11/cases.json` o funzioni di `tests/sioc_2026_11_schema.rs`.", "",
           "## Regole generali, p. 9", "", "| Requisito | Fonte | Primitiva | Stato | Rif. | Test |", "|---|---|---|---|---|---|",
           *(f"| {' | '.join(row)} |" for row in GENERAL), ""]
    for t in schema["traces"]:
        scope = "" if t["id"] in OPERATIONAL else " (solo nello schema completo)"
        out += [f"## Tracciato {t['id']}: {len(t['fields'])} campi, {t['record_length']} byte{scope}", "",
                f"Chiave: {', '.join(t['record_key']['fields'])}, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.", "",
                *(f"Univoco nel tracciato: {', '.join(k['fields'])}, `{k['error_code']}`. Primitiva `unique_keys`. Stato DERIVATA, D-06. Test: `chiavi`.\n" for k in t.get("unique_keys", [])),
                "| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |", "|---|---|---|---|---|---|---|---|---|"]
        for f in t["fields"]:
            p, m, pr, fid = f["physical"], f["regulatory_metadata"], f["presence"], f["id"]
            shown = f"`{pr['base']}`" + "".join(f" + `{k}`" for k in ("required_if", "forbidden_if") if pr[k])
            if fid in ("3.19", "3.34"): shown += " + regola"
            pres = PRESENCE.get(fid)
            kinds = ", ".join(sorted({f"`{c['kind']}`" for c in f["constraints"]})) or f"`{p['type']}`"
            dstat, drefs = DOMAIN.get(fid, (None, C, ""))[1:]
            refs = sorted({r for s in (drefs, pres[3] if pres else "") for r in s.split(", ") if r})
            tests = [c["id"] for c in cases if fid in c["set"]]
            if len(tests) > 6: tests = [*tests[:6], "…"]
            if pr["base"] == "required": tests.append(GENERIC["required"])
            if any(c["kind"] == "allowed_values" for c in f["constraints"]): tests.append(GENERIC["domain"])
            if p["type"] in ("numeric", "date"): tests.append(GENERIC["type"])
            tests = tests or ["profilo_operativo_e_completo"]
            out.append(f"| {fid} | p. {m['source_page']}, pos. {p['start']}/{p['length']}, {m['source_type']} | {f['name']} | "
                       f"{m['source_obligation']} → {shown} | {pres[2] if pres else C} | {kinds} | {dstat} | {', '.join(refs)} | {', '.join(tests)} |")
        if t["rules"]:
            out += ["", "| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |", "|---|---|---|---|---|---|---|"]
            for r in t["rules"]:
                m = r["regulatory_metadata"]
                kinds = ", ".join(sorted({f"`{a['constraint']['kind'] if a['kind'] == 'constraint' else a['kind']}`" for a in r["assertions"]}))
                tests = [c["id"] for c in cases if r["id"] in c.get("rules", [])]
                if r["id"].startswith("SIOC-2-DUPLICATE-DIAGNOSIS"): tests = tests or ["ogni_coppia_di_diagnosi"]
                if r["id"][7:].endswith("DECEASED"): tests = tests or ["valori_del_decesso"]
                assert tests, r["id"]
                out.append(f"| {r['id']} | {m['source']} | {kinds} | `{r['error_code']}` | {m['status']} | {m['decision']} | {', '.join(tests)} |")
        out += ["", "| Requisito non eseguito | Campi | Motivo | Stato |", "|---|---|---|---|"]
        for r in t["documented_non_executable_rules"]:
            stat = "GAP DSL" if r["decision_reference"].startswith("G") else L
            out.append(f"| {r['id']} | {', '.join(r['fields'])} | {r['reason']} | {stat}, {r['decision_reference']} |")
        out.append("")
    return "\n".join(out)


def fixtures(schema):
    """The base record of each operational trace, for the bundle and desktop tests."""
    out = {}
    for t in schema["traces"]:
        row = bytearray(b" " * t["record_length"])
        for f in t["fields"]:
            value = json.loads(CASES.read_text())["base"][t["id"]].get(f["id"], "").encode()
            at = f["physical"]["start"] - 1
            row[at:at + len(value)] = value
        out[FIXTURES / t["id"] / "valid.dat"] = row.decode() + "\n"
    return out


def main():
    dump = lambda schema: json.dumps(schema, ensure_ascii=False, indent=1) + "\n"
    operational = build(VERSION, OPERATIONAL, APRIL, "RUNTIME_CANDIDATE")
    complete = build(COMPLETE_VERSION, list(NAMES), APRIL_COMPLETE, "COMPLETE_FORMALIZATION_NOT_DISTRIBUTED")
    outputs = {SCHEMA: dump(operational), EMBEDDED: dump(operational), COMPLETE: dump(complete), MATRIX: matrix(complete), **fixtures(operational)}
    if sys.argv[1:] == ["--write"]:
        for path, text in outputs.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.encode())
    elif sys.argv[1:]:
        sys.exit("usage: generate_sioc_schema.py [--write]")
    elif stale := [str(p.relative_to(ROOT)) for p, t in outputs.items() if not p.exists() or p.read_bytes() != t.encode()]:
        sys.exit(f"stale: {', '.join(stale)}")
    print("SIOC schema:", {t["id"]: (len(t["fields"]), t["record_length"], len(t["rules"])) for t in complete["traces"]})


if __name__ == "__main__":
    main()
