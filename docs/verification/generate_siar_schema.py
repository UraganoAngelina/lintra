#!/usr/bin/env python3
"""SIAR: source transcription + formalization -> canonical schema and matrix.

fields.json is the literal PDF table (what the source says); this file holds
only the formalization (what Lintra checks). Default mode compares, --write
writes. No network, no PDF needed.
"""
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "docs/normative/siar"
VERSION = "2026-11-03.runtime-candidate.1"
SCHEMA = ROOT / f"schemas/operational/SIAR/{VERSION}/flow.json"
EMBEDDED = ROOT / f"bundles/embedded/schemas/SIAR/{VERSION}/flow.json"
# Absent until the regional ICD-10-IM table arrives (D-09); its presence turns the lookup on.
# Written by build_icd10_membership.py.
DATASETS = {"ICD10": "data/icd10-membership.json", "ICD10_CATEGORIES": "data/icd10-categories-membership.json"}
MATRIX = DOC / "traceability.md"
CASES = ROOT / "tests/fixtures/SIAR/cases.json"
PDF = "SIAR_Tracciato_Regionale_ICD10_202611.pdf"
PDF_SHA = "603220569949bad836459139ea589b88124c3cd21f977201db0f3e96d18f33c8"

SOURCE = json.loads((DOC / "fields.json").read_text())
IDS = {}
for trace, prefix in zip("ABC", "123"):
    for n, f in enumerate((f for f in SOURCE if f["trace"] == trace), 1):
        IDS[trace, f["start"]] = f"{prefix}.{n}"


# Author decision D-04, 2026-12-22: "Soggetto richiedente" is two bytes wide,
# so value 10 fits; every later field of trace A moves by one. Keys in this
# file stay the PDF positions; only layout() yields schema positions.
WIDENED = {("A", 157): 2}


def layout(f):
    shift = sum(w - g["length"] for (t, s), w in WIDENED.items() for g in SOURCE
                if (g["trace"], g["start"]) == (t, s) and t == f["trace"] and s < f["start"])
    return f["start"] + shift, WIDENED.get((f["trace"], f["start"]), f["length"])


def ref(trace, start):
    return {"field": IDS[trace, start]}


def allowed(*values):
    return [{"kind": "allowed_values", "target": "raw", "values": list(values)}]


def digits(last, width, *extra):
    first = extra[0] if extra and extra[0] == 0 else 1
    tail = [v for v in extra if v != 0]
    return allowed(*(str(v).zfill(width) for v in [*range(first, last + 1), *tail]))


def regex(pattern):
    return [{"kind": "regex", "match": "required", "target": "logical", "pattern": rf"\A(?:{pattern})\z"}]


def between(low, high):
    return [{"kind": "numeric_range", "min": low, "max": high}]


def cond(name):
    return {"condition": name}


C, D, Q = "CONFERMATA", "DERIVATA", "DA CHIARIRE"
YES_NO, YES_NO_9 = digits(2, 1), digits(2, 1, 9)
CODE3 = regex("[0-9A-Za-z]{3}")
# Author decision D-17, 2026-12-22: the nine ULSS plus AOPD, AOUIVR and IOV.
PROVIDER_CODES = [*(str(n) for n in range(501, 510)), "901", "912", "952"]
PROVIDERS = allowed(*PROVIDER_CODES)
ICD = regex(r"[0-9A-Z.]+")
ICF = regex("[bsde][1-9]")
SCALE = digits(20, 2, 0)
HALF_HOURS = allowed(*(f"{n // 2:02d},{n % 2 * 5}" for n in range(1, 49)))
HOURS = between(0, 999999)

# (trace, start): (constraints, status, decision references)
DOMAIN = {
    ("A", 1): (CODE3, C, "D-10"), ("A", 4): (CODE3, C, "D-10"),
    ("A", 7): (regex("[0-9]{6}|999[A-Z]{3}"), C, "D-10"),
    ("A", 13): (CODE3, C, "D-10"), ("A", 16): (PROVIDERS, C, "D-17"),
    ("A", 33): (between(0, 100), C, ""), ("A", 36): (YES_NO, C, ""),
    ("A", 45): (ICD, Q, "D-09"), ("A", 51): (ICD, Q, "D-09"),
    ("A", 57): (YES_NO, C, ""), ("A", 58): (YES_NO, C, ""),
    **{("A", p): (ICF, D, "D-10") for p in range(59, 70, 2)},
    **{("A", p): (SCALE, C, "") for p in range(71, 107, 7)},
    ("A", 113): (between(1, 365), C, ""), ("A", 116): (between(1, 9999), C, ""),
    ("A", 140): (allowed("0", "1", "2", "3", "4", "9"), C, "D-12"),
    ("A", 149): (digits(3, 1, 9), C, ""), ("A", 150): (regex("[A-Z]{2}|99"), C, "D-10"),
    ("A", 152): (digits(9, 2, 99), C, ""), ("A", 154): (digits(5, 1, 9), C, ""),
    ("A", 155): (digits(7, 1, 9), C, ""), ("A", 156): (digits(7, 1, 9), C, ""),
    ("A", 157): (digits(10, 2, 0), C, "D-04"), ("A", 158): (digits(5, 1, 9), C, ""),
    ("A", 159): (digits(3, 1, 9), C, ""), ("A", 160): (digits(5, 1, 9), C, ""),
    **{("A", p): (digits(3, 1, 9), C, "") for p in (161, 162, 163, 164, 167)},
    ("A", 165): (digits(9, 1), C, ""), ("A", 166): (digits(6, 1, 9), C, ""),
    **{("A", p): (YES_NO_9, C, "") for p in range(168, 180)},
    ("A", 222): (digits(13, 2), C, ""), ("A", 238): (digits(3, 2), C, "D-11"),
    ("A", 240): (CODE3, C, "D-10, D-11"),
    ("A", 243): (ICD, Q, "D-09"), ("A", 250): (ICD, Q, "D-09"),
    ("B", 1): (CODE3, C, "D-10"), ("B", 4): (PROVIDERS, C, "D-17"),
    ("B", 37): (between(1, 999), C, ""), ("B", 40): (HALF_HOURS, D, "D-13"),
    ("B", 44): (YES_NO_9, C, ""), ("B", 53): (YES_NO, C, ""), ("B", 54): (YES_NO, C, ""),
    ("B", 55): (ICD, Q, "D-09"), ("B", 61): (ICD, Q, "D-09"),
    ("B", 67): (digits(3, 1, 9), C, ""), ("B", 68): (digits(5, 1, 9), C, ""),
    **{("B", p): (digits(3, 1, 9), C, "") for p in (69, 70, 71, 72, 76)},
    ("B", 73): (digits(9, 1), C, ""), ("B", 74): (digits(6, 1, 9), C, ""),
    ("B", 75): (YES_NO, C, ""), ("B", 77): (YES_NO, C, ""), ("B", 124): (digits(3, 1), C, ""),
    ("B", 141): (digits(11, 2, 96, 97, 98), C, ""), ("B", 173): (digits(3, 2), C, "D-11"),
    ("B", 175): (digits(4, 1), C, "D-03"),
    ("B", 176): (ICD, Q, "D-09"), ("B", 183): (ICD, Q, "D-09"),
    ("C", 5): (CODE3, C, "D-10"), ("C", 8): (PROVIDERS, C, "D-17"),
    **{("C", p): (HOURS, C, "") for p in range(17, 90, 6)},
}

# Trace A depends on the applicant: its lookup is in RULES.
ICD10 = {("B", 176), ("B", 183)}

# Source type N/D that the content contradicts.
PHYSICAL = {
    **{k: "AN" for k in [("A", 45), ("A", 51), ("A", 243), ("A", 250), ("B", 55), ("B", 61), ("B", 176), ("B", 183), ("B", 40)]},
    ("A", 141): "D",
}

# (trace, start): (required_if, forbidden_if, status, references); base optional.
PRESENCE = {
    ("A", 45): ([cond("pic_before_2027")], [cond("pic_from_2027")], D, "D-06"),
    ("A", 51): ([], [cond("pic_from_2027")], D, "D-06"),
    ("A", 243): ([cond("pic_from_2027")], [], D, "D-06"),
    **{("A", p): ([{"is_present": {"ref": ref("A", p + 2)}}], [], D, "D-10") for p in (92, 99, 106)},
    ("B", 55): ([], [cond("pic_from_2027"), cond("confirmed")], D, "D-06, D-07"),
    ("B", 61): ([], [cond("pic_from_2027"), cond("confirmed")], D, "D-06, D-07"),
    **{("B", p): ([cond("not_confirmed")], [cond("confirmed")], D, "D-07") for p in (67, 68, 69, 70, 71, 72, 73, 74, 76)},
    **{("B", p): ([], [cond("confirmed")], D, "D-07") for p in (75, 77, 176, 183)},
    # 99999999 is a declared "dato mancante": absent but accepted; blanks are not.
    ("B", 125): ([], [], Q, "D-08"),
}
UNRESOLVED_PRESENCE = {
    **{("A", p): "D-11" for p in (224, 232, 234, 236, 238, 240)},
    **{("B", p): "D-11" for p in (167, 169, 171, 173)},
}

MARKED = {"A": [13, 16, 19, 25], "B": [1, 4, 7, 13, 21, 29, 45, 108, 133], "C": [1, 5, 8, 11]}
# Author decision D-02, 2026-12-22: the event joins the marked key in A and B;
# B drops the optional end of treatment, whose blank left the key unchecked.
KEYS = {"A": [*MARKED["A"], 210], "B": [*(s for s in MARKED["B"] if s != 29), 143], "C": MARKED["C"]}


def present(trace, *starts):
    return [{"is_present": {"ref": ref(trace, s)}} for s in starts]


def when_eq(trace, start, value, *others):
    """Total condition. An undetermined local condition aborts the whole run
    (RecordValidationError::UndeterminedRule/Presence), so blanks must be False."""
    return {"and": [*present(trace, start, *others), {"eq": {"ref": ref(trace, start), "value": value}}]}


def rule(rid, when, assertions, code, message, status, source, refs=""):
    return {"id": rid, "when": when, "assertions": assertions, "error_code": code, "message_template": message,
            "regulatory_metadata": {"status": status, "source": source, "decision": refs}}


def truth(condition):
    return {"kind": "condition_true", "condition": condition}


def not_in(trace, start, *values):
    return truth({"not_in": {"ref": ref(trace, start), "values": list(values)}})


def lookup(*datasets):
    return {"kind": "reference_data", "datasets": list(datasets), "fallback_values": [], "metadata_bindings": []}


def icd10_a(start, name):
    """The table holds full-detail codes; only a PIC reopened with 10 may send a category."""
    source = f"A pos. {start}, Informazioni di dominio e Note di compilazione, p. 9"
    reopened = when_eq("A", 157, "10", start)
    other = {"and": [*present("A", 157, start), {"not_in": {"ref": ref("A", 157), "values": ["10"]}}]}
    check = lambda *datasets: [{"kind": "constraint", "field": ref("A", start), "constraint": lookup(*datasets)}]
    return [rule(f"SIAR-A-ICD10-{name}", other, check("ICD10"), "E_REFERENCE_DATA",
                 "Codice assente dalla tabella ICD-10-IM: serve il massimo dettaglio, scritto con il punto.", C, source, "D-09"),
            rule(f"SIAR-A-ICD10-{name}-REOPENED", reopened, check("ICD10", "ICD10_CATEGORIES"), "E_REFERENCE_DATA",
                 "Codice assente dalla tabella ICD-10-IM, anche come categoria. Va scritto con il punto.", D, source, "D-09")]


def in_a(start):
    return {"trace": "A", "field": IDS["A", start], "join": "B_TO_A_PIC"}


RULES = {
    "A": [
        rule("SIAR-A-AUTONOMY-MOBILITY", when_eq("A", 159, "3", 160), [not_in("A", 160, "1", "2")], "E_SIAR_AUTONOMY_MOBILITY",
             "Assistito totalmente dipendente: il grado di mobilità non può essere 1 o 2.", C, "A pos. 159, Note di compilazione, p. 6"),
        rule("SIAR-A-PROVISIONAL-TAX-CODE", when_eq("A", 140, "4", 120),
             [{"kind": "constraint", "field": ref("A", 120), "constraint": regex("[0-9]{11}")[0]}], "E_SIAR_PROVISIONAL_TAX_CODE",
             "Con tipologia 4 l'identificativo deve avere 11 cifre.", C, "A pos. 140, Informazioni di dominio, p. 4"),
        rule("SIAR-A-ABROAD-REGION", when_eq("A", 1, "999", 4, 7), [truth(when_eq("A", 4, "999")),
             {"kind": "constraint", "field": ref("A", 7), "constraint": regex("999[0-9A-Z]{3}")[0]}], "E_SIAR_ABROAD_RESIDENCE",
             "Residente all'estero: azienda 999 e comune 999 più codice del Paese.", D, "A pos. 1, 4 e 7, Informazioni di dominio, p. 1", "D-10"),
        rule("SIAR-A-ABROAD-UNIT", when_eq("A", 4, "999", 1), [truth(when_eq("A", 1, "999"))], "E_SIAR_ABROAD_RESIDENCE",
             "Azienda di residenza 999 richiede regione di residenza 999.", D, "A pos. 1 e 4, Informazioni di dominio, p. 1", "D-10"),
        rule("SIAR-A-MINOR-GUARDIAN", {"derived_compare": {"derived_value": "calendar_age", "operator": "<=", "value": 17}},
             [{"kind": "field_present", "field": ref("A", 154)}], "E_CONDITIONAL_REQUIRED",
             "Responsabilità genitoriale richiesta: anno di presa in carico meno anno di nascita fino a 17.", C, "A pos. 154, Note di compilazione, p. 5"),
        rule("SIAR-A-REOPENING-DATE", when_eq("A", 157, "10", 25), [truth(cond("pic_from_2027"))], "E_SIAR_REOPENING_DATE",
             "Il soggetto richiedente 10 vale per le PIC aperte dal 01/01/2027.", D, "A pos. 157, Note di compilazione, p. 6", "D-04"),
        *icd10_a(243, "MAIN"), *icd10_a(250, "SECONDARY"),
    ],
    "B": [
        rule("SIAR-B-SOCIAL-SUPPORT", when_eq("B", 44, "2", 76),
             [not_in("B", 76, "1", "2")], "E_SIAR_SOCIAL_SUPPORT",
             "Senza trattamenti socio-riabilitativi il supporto sociale non può essere 1 o 2.", C, "B pos. 44, Note di compilazione, p. 10"),
        rule("SIAR-B-CODING-CLOSURE-DATE", when_eq("B", 141, "96", 133), [truth(when_eq("B", 133, "31122026"))], "E_SIAR_CODING_CLOSURE_DATE",
             "La modalità di conclusione 96 richiede data di conclusione 31/12/2026.", D, "B pos. 141, Note di compilazione, p. 13", "D-04"),
        rule("SIAR-B-PARENT-EVENT", {"const": True}, [{"kind": "record_exists", "join": "B_TO_A_EVENT"}], "E_RELATED_RECORD_MISSING",
             "Nessun record del tracciato A per questo evento.", C, "A pos. 210 e B pos. 143, Informazioni di dominio, p. 8 e 13", "D-05"),
        rule("SIAR-B-SAME-PIC", {"const": True},
             [{"kind": "field_compare", "left": {"ref": ref("B", b)}, "operator": "==", "right": {"ref": in_a(a)}, "value_type": "bytes"}
              for b, a in ((1, 13), (4, 16), (7, 19), (13, 25))], "E_SIAR_PIC_MISMATCH",
             "Regione, azienda, struttura e apertura PIC devono coincidere con il tracciato A dello stesso evento.", D,
             "Campi chiave comuni, A pos. 13-25 e B pos. 1-13", "D-05"),
        *(rule(f"SIAR-B-EXIT-SCALE-{n}", {"is_present": {"ref": ref("B", b)}}, [{"kind": "field_present", "field": in_a(a)}],
               "E_SIAR_EXIT_SCALE_MISSING", f"Esito in uscita {n} senza la scala {n} indicata in ingresso.", D,
               f"B pos. {b}, Informazioni di dominio, p. 12", "D-10") for n, b, a in ((4, 93, 92), (5, 98, 99), (6, 103, 106))),
    ],
    "C": [],
}


def unknown(code, message):
    return {"policy": "unknown", "diagnostic": {"code": code, "message_template": message}}


# The record itself. An invalid date makes calendar_age undetermined: only the
# second pass reports that instead of aborting, and a join is what selects it.
SELF = [IDS["A", s] for s in (25, 120, 210)]
JOINS = {"A": [{
    "id": "A_SELF", "target_trace": "A", "source_fields": SELF, "target_fields": SELF,
    "cardinality": "exactly_one", "scope": "current_submission", "namespace_parameters": [],
    "on_missing_record": unknown("W_SIAR_AGE_NOT_EVALUABLE", "Età non valutabile."),
    "on_missing_trace": unknown("W_SIAR_AGE_NOT_EVALUABLE", "Età non valutabile."),
}], "C": [], "B": [{
    "id": "B_TO_A_EVENT", "target_trace": "A", "source_fields": [IDS["B", 143]], "target_fields": [IDS["A", 210]],
    "cardinality": "exactly_one", "scope": "current_submission", "namespace_parameters": [],
    # D-05: submissions are cumulative, so every B event must have its A record.
    "on_missing_record": {"policy": "violation", "error_code": "E_RELATED_RECORD_MISSING", "diagnostic": {
        "code": "E_RELATED_RECORD_MISSING", "message_template": "Evento assente dal tracciato A di questo invio."}},
    "on_missing_trace": unknown("W_SIAR_TRACE_A_UNAVAILABLE", "Tracciato A non disponibile."),
}, {
    # Same relation for rules that read A: the missing parent is reported once, above.
    "id": "B_TO_A_PIC", "target_trace": "A", "source_fields": [IDS["B", 143]], "target_fields": [IDS["A", 210]],
    "cardinality": "zero_or_one", "scope": "current_submission", "namespace_parameters": [],
    "on_missing_record": {"policy": "not_applicable", "diagnostic": {
        "code": "RELATED_RECORD_ABSENT", "message_template": "Evento assente: confronto con il tracciato A non applicabile."}},
    "on_missing_trace": unknown("W_SIAR_TRACE_A_UNAVAILABLE", "Tracciato A non disponibile."),
}]}


def deferred(rid, trace, starts, reason, decision):
    return {"id": rid, "fields": [IDS[trace, s] for s in starts], "policy": "not_enforced_in_this_version",
            "reason": reason, "decision_reference": decision}


DEFERRED = {
    "A": [
        deferred("SIAR-A-REOPENING-LINK", "A", [157], "PIC riaperta e PIC precedente chiusa con 96: nessun campo le collega.", "D-14"),
        deferred("SIAR-A-EVENT-PATIENT", "A", [210, 120], "Evento già approvato che passa a un altro assistito: non distinguibile da una correzione dell'identificativo.", "D-18"),
        deferred("SIAR-A-CONDITIONAL-WITHOUT-CONDITION", "A", [224, 232, 234, 236, 238, 240], "NBB senza un campo che renda valutabile la condizione.", "D-11"),
        deferred("SIAR-A-CODE-TABLES", "A", [1, 4, 7, 13, 19, 45, 51, 59, 61, 63, 65, 67, 69, 150, 240], "Solo controllo sintattico, per decisione dell'autore.", "D-10"),
    ],
    "B": [
        deferred("SIAR-B-RENUMBERED-RECORD", "B", [155], "Stesso record rinviato con un altro progressivo: non distinguibile da un record nuovo.", "D-18"),
        deferred("SIAR-B-CONFIRMED-EXIT-RESULTS", "B", [78, 83, 88, 93, 98, 103, 167, 169, 171, 173], "Non è chiaro se rientrano nei campi da non inviare con conferma = 1.", "D-07"),
        deferred("SIAR-B-CONDITIONAL-WITHOUT-CONDITION", "B", [167, 169, 171, 173], "NBB in presenza di SVAMA: nessun campo la dichiara.", "D-11"),
        deferred("SIAR-B-CODE-TABLES", "B", [1, 7, 55, 61], "Solo controllo sintattico, per decisione dell'autore.", "D-10"),
    ],
    "C": [deferred("SIAR-C-CODE-TABLES", "C", [5, 11], "Solo controllo sintattico, per decisione dell'autore.", "D-10")],
}


def pic_year(trace, start):
    return {"pic_year": {"kind": "substring", "source_ref": ref(trace, start), "target": "raw", "start": 5, "length": 4}}


def year(trace, start, low, high):
    """Inclusive text bounds: the upper one keeps letters in a broken date out."""
    return {"and": [*present(trace, start), *({"derived_compare": {"derived_value": "pic_year", "operator": op, "value": v}}
                                              for op, v in ((">=", low), ("<=", high)))]}


DERIVED = {
    "A": {**pic_year("A", 25), "calendar_age": {"kind": "calendar_year_delta", "birth_date_ref": ref("A", 141),
                                                 "reference_date_ref": {"trace": "A", **ref("A", 25), "join": "A_SELF"}, "date_format": "DDMMYYYY"}},
    "B": pic_year("B", 13), "C": {},
}
CONDITIONS = {
    "A": {"pic_before_2027": year("A", 25, "0000", "2026"), "pic_from_2027": year("A", 25, "2027", "9999")},
    "B": {"pic_from_2027": year("B", 13, "2027", "9999"), "confirmed": when_eq("B", 54, "1"), "not_confirmed": when_eq("B", 54, "2")},
    "C": {},
}


def physical(f):
    kind = PHYSICAL.get((f["trace"], f["start"]), f["type"])
    at = dict(zip(("start", "length"), layout(f)))
    if kind == "D":
        return {"type": "date", **at, "format": "DDMMYYYY", "alignment": {"kind": "exact"}}
    if kind == "N":
        return {"type": "numeric", **at, "alignment": {"kind": "left_pad", "fill_byte": 48, "content_policy": "preserve_width"},
                "lexical": {"kind": "byte_set", "allowed_bytes": list(range(48, 58)), "lowercase_bytes": []}}
    assert kind in ("AN", "A"), kind
    return {"type": "alphanumeric", **at, "alignment": {"kind": "right_pad", "fill_byte": 32, "content_policy": "strip_trailing_fill"},
            "lexical": {"kind": "encoded_text"}}


def field(f):
    key = f["trace"], f["start"]
    phys = physical(f)
    constraints = DOMAIN.get(key, ([],))[0]
    if phys["type"] == "date":
        constraints = [{"kind": "date", "format": "DDMMYYYY", "calendar_valid": True}]
    if key in ICD10:
        constraints = [*constraints, lookup("ICD10")]
    required_if, forbidden_if, *_ = PRESENCE.get(key, ([], []))
    base = "required" if f["obligation"] == "OBB" and key not in PRESENCE else "optional"
    missing = {"kind": "exact", "raw": "99999999"} if key == ("B", 125) else {"kind": "spaces"}
    meta = {k: f[s] for k, s in (("source_page", "page"), ("source_start", "start"), ("source_length", "length"), ("source_description", "description"), ("source_obligation", "obligation"),
                                 ("source_type", "type"), ("source_domain", "domain"), ("source_note", "note"))}
    return {"id": IDS[key], "name": " ".join(f["name"].split()), "physical": phys, "missing_value": missing,
            "presence": {"base": base, "required_if": required_if, "forbidden_if": forbidden_if},
            "constraints": constraints, "regulatory_metadata": meta}


def binding(trace, start):
    return {"trace": trace, "field": IDS[trace, start], "parameter": "sending_ulss", "comparison": "logical_text_exact",
            "error_code": "E_NAMESPACE_VALUE_MISMATCH",
            "message_template": "L'azienda di erogazione non coincide con quella dell'invio."}


# D-15: quarterly cumulative submissions with explicit approval, as in CAD.
# B needs no binding: SIAR-B-SAME-PIC already ties its company to trace A.
PARAMETERS = [{"id": "sending_ulss", "type": "string", "allowed_values": PROVIDER_CODES},
              {"id": "year", "type": "integer", "min": 1, "max": 9999}, {"id": "quarter", "type": "integer", "min": 1, "max": 4}]
HISTORY = {
    "namespace_parameters": ["sending_ulss"],
    "namespace_bindings": [binding("A", 16), binding("C", 8)],
    "version_compatibility": {"kind": "same_schema_version"},
    "run_uniqueness": [{"trace": t, "key": "record_key"} for t in "ABC"],
    "cross_run_audit": [],
    "history_identity_invariants": [{"trace": "B", "progressive_fields": [IDS["B", 155]], "event_fields": [IDS["B", 143]],
                                     "on_reassignment_error": "E_SIAR_HISTORICAL_PROGRESSIVE_REUSE", "reactivate_same_event": True}],
    "snapshot": {
        "scope_parameters": ["sending_ulss"], "period": {"year_parameter": "year", "quarter_parameter": "quarter"},
        "approved_immutable": True, "require_explicit_approval": True, "commit": "atomic_idempotent",
        "missing_trace_policy": {"consent": "proceed_or_abort", "warning_code": "W_SIAR_MISSING_TRACE",
                                 "on_absent_trace": "preserve", "present_trace_is_complete": True}},
    "temporal_rules": [], "storage_protection": "external_secure_configuration_required",
}


# Unique in one submission; the history policy covers the progressive over time.
UNIQUE = {t: [{"fields": [IDS[t, s]], "uniqueness_scope": "trace", "error_code": code}]
          for t, s, code in (("A", 210, "E_SIAR_DUPLICATE_EVENT"), ("B", 155, "E_SIAR_DUPLICATE_PROGRESSIVE"))}


def reference_data():
    out = []
    for name, file in DATASETS.items():
        raw = (SCHEMA.parent / file).read_bytes()
        table = json.loads(raw)
        out.append({"id": name, "dataset_id": table["dataset_id"], "version": table["version"], "path": file,
                    "sha256": hashlib.sha256(raw).hexdigest(), "metadata_attributes": []})
    return out


def build():
    traces = []
    for t in "ABC":
        fields = [f for f in SOURCE if f["trace"] == t]
        marked = [f["start"] for f in fields if f["domain"].upper().startswith("CAMPO CHIAVE")]
        assert marked == MARKED[t], (t, marked)
        traces.append({
            "id": t, "name": f"Tracciato {t}", "record_length": sum(layout(fields[-1])) - 1,
            "fields": [field(f) for f in fields],
            "record_key": {"fields": [IDS[t, s] for s in KEYS[t]], "uniqueness_scope": "trace", "error_code": "E_DUPLICATE_RECORD_KEY"},
            **({"unique_keys": UNIQUE[t]} if t in UNIQUE else {}),
            "joins": JOINS[t],
            "identity": [{"target": "episode_id", "field": IDS[t, {"A": 210, "B": 143}[t]]}] if t != "C" else [],
            "named_conditions": CONDITIONS[t], "derived_values": DERIVED[t], "repeated_groups": [],
            "rules": RULES[t], "documented_non_executable_rules": DEFERRED[t],
        })
    return {
        "schema_format_version": 3, "flow_id": "SIAR", "schema_version": VERSION, "regulatory_version": "2026-11-03",
        "source": {"title": PDF, "sha256": PDF_SHA, "authority": "Regione del Veneto", "last_update": "2026-11-03",
                   "embedded_title": "SIAR_Tracciato_definitivo_20260928_bozza_icd10.xlsx",
                   "status": "RUNTIME_CANDIDATE", "full_normative_compliance": False,
                   "decisions": "docs/normative/siar/decisions.md"},
        "encoding": {"mode": "runtime_required", "position_unit": "byte"},
        "required_capabilities": ["local.v1", "expressions.v1", "joins.v1", "derived.substring.v1", "derived.calendar_year_delta.v1",
                                  "persistence.namespace_binding.v1", "persistence.snapshot.v1", "persistence.audit.v1"],
        "parameters": PARAMETERS, "reference_data": reference_data(), "traces": traces, "persistence_policy": HISTORY,
    }


GENERIC = {"required": "ogni_campo_obbligatorio_vuoto", "domain": "ogni_dominio_chiuso", "type": "ogni_campo_numerico_o_data"}


def matrix(schema):
    cases = json.loads(CASES.read_text())["cases"]
    out = ["# SIAR: matrice di tracciabilità", "",
           f"Generata da `docs/verification/generate_siar_schema.py`. Fonte: `{PDF}`, pagina e posizione iniziale.",
           "Stati: CONFERMATA, DERIVATA, DA CHIARIRE, GAP DSL. I riferimenti D-nn e G-nn sono in [decisions.md](decisions.md).",
           "Posizioni come inizio/lunghezza; «→ schema» indica lo spostamento deciso in D-04.",
           "I test sono casi di `tests/fixtures/SIAR/cases.json` o funzioni di `tests/siar_schema.rs`.", ""]
    for t in schema["traces"]:
        out += [f"## Tracciato {t['id']}: {len(t['fields'])} campi, {t['record_length']} byte", "",
                f"Chiave: {', '.join(t['record_key']['fields'])}. Primitiva `record_key`. {"Stato CONFERMATA." if t["id"] == "C" else "Campi marcati nella fonte modificati per decisione dell'autore, D-02."} Test: `chiavi`.", "",
                *(f"Univoco nel tracciato: {', '.join(k['fields'])}, `{k['error_code']}`. Primitiva `unique_keys`. Stato CONFERMATA, D-18. Test: `univocita_di_evento_e_progressivo`.\n" for k in t.get("unique_keys", [])),
                "| Campo | Fonte | Nome | Obbligo: fonte → schema | Stato | Dominio: primitiva | Stato | Rif. | Test |", "|---|---|---|---|---|---|---|---|---|"]
        for f in t["fields"]:
            p, m = f["physical"], f["regulatory_metadata"]
            key = t["id"], m["source_start"]
            moved = "" if (p["start"], p["length"]) == (m["source_start"], m["source_length"]) else f" → schema {p['start']}/{p['length']}"
            pr = f["presence"]
            shown = {"required": "`required`", "optional": "`optional`"}[pr["base"]]
            shown += "".join(f" + `{k}`" for k in ("required_if", "forbidden_if") if pr[k])
            pres = PRESENCE.get(key)
            pstat = pres[2] if pres else (Q if key in UNRESOLVED_PRESENCE else C)
            kinds = ", ".join(f"`{c['kind']}`" for c in f["constraints"]) or f"`{p['type']}`"
            dstat, drefs = DOMAIN.get(key, (None, C, ""))[1:]
            if key == ("A", 141): dstat = D
            refs = sorted({r for s in (drefs, pres[3] if pres else "", UNRESOLVED_PRESENCE.get(key, "")) for r in s.split(", ") if r})
            tests = [c["id"] for c in cases if f["id"] in c["set"] or f["id"] in c.get("full", {})]
            if pr["base"] == "required": tests.append(GENERIC["required"])
            if any(c["kind"] == "allowed_values" for c in f["constraints"]): tests.append(GENERIC["domain"])
            if p["type"] in ("numeric", "date"): tests.append(GENERIC["type"])
            tests = tests or [f"{t['id'].lower()}_valido"]
            out.append(f"| {f['id']} | p. {m['source_page']}, pos. {m['source_start']}/{m['source_length']}{moved}, {m['source_type']} | {f['name']} | "
                       f"{' '.join(m['source_obligation'].split())} → {shown} | {pstat} | {kinds} | {dstat} | {', '.join(refs)} | {', '.join(tests)} |")
        if t["rules"]:
            out += ["", "| Regola | Fonte | Primitive | Stato | Rif. | Test |", "|---|---|---|---|---|---|"]
            for r in t["rules"]:
                m = r["regulatory_metadata"]
                kinds = ", ".join(sorted({f"`{a['kind']}`" for a in r["assertions"]}))
                tests = [c["id"] for c in cases if r["id"] in c.get("rules", [])]
                assert tests, r["id"]
                out.append(f"| {r['id']} | {m['source']} | {kinds} | {m['status']} | {m['decision']} | {', '.join(tests)} |")
        out += ["", "| Requisito non eseguito | Campi | Motivo | Stato |", "|---|---|---|---|"]
        for r in t["documented_non_executable_rules"]:
            stat = "GAP DSL" if r["decision_reference"].startswith("G") else Q
            out.append(f"| {r['id']} | {', '.join(r['fields'])} | {r['reason']} | {stat}, {r['decision_reference']} |")
        out.append("")
    return "\n".join(out)


def fixtures(schema):
    """One valid record per trace, and the same record one byte short."""
    base = json.loads(CASES.read_text())["base"]
    out = {}
    for t in schema["traces"]:
        row = bytearray(b" " * t["record_length"])
        for f in t["fields"]:
            value = base[t["id"]].get(f["id"], "").encode()
            at = f["physical"]["start"] - 1
            row[at:at + len(value)] = value
        for case, record in (("valid", row), ("length", row[:-1])):
            out[CASES.parent / t["id"] / f"{case}.dat"] = (bytes(record) + b"\n").decode()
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
        sys.exit("usage: generate_siar_schema.py [--write]")
    else:
        stale = [str(p.relative_to(ROOT)) for p, t in outputs.items() if not p.exists() or p.read_bytes() != t.encode()]
        if stale:
            sys.exit(f"stale: {', '.join(stale)}")
    print("SIAR schema:", {t["id"]: (len(t["fields"]), t["record_length"]) for t in schema["traces"]})


if __name__ == "__main__":
    main()
