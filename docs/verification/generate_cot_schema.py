#!/usr/bin/env python3
"""COT November 2026: source transcription + formalization -> canonical schema and matrix.

fields.json is the literal PDF table (what the source says); this file holds
only the formalization (what Lintra checks). Generic builders come from the
SIOC generator. Default mode compares, --write writes.
"""
import hashlib
import json
import sys
from pathlib import Path

import generate_sioc_schema as sioc
from generate_sioc_schema import C, D, L, allowed, and_, check, deferred, digits, eq, one_of, present, ref, regex, related, rule, substring, when

ROOT = Path(__file__).resolve().parents[2]
DOC = ROOT / "docs/normative/cot"
VERSION = "2026-11.runtime-candidate.1"
SCHEMA = ROOT / f"schemas/operational/COT/{VERSION}/flow.json"
EMBEDDED = ROOT / f"bundles/embedded/schemas/COT/{VERSION}/flow.json"
MATRIX = DOC / "traceability.md"
CASES = ROOT / "tests/fixtures/COT/cases.json"
PDF = "COT_Tracciato_regionale_ICD10_202611.pdf"
PDF_SHA = "c50433675424769e8511e843295dc6696e380d1279e8571145bbf5d97b16c90c"
DECREE = "Decreto 58/2025, allegato B"  # schemas/xlsx/Flusso COT.pdf
DATASET = "data/icd10-membership.json"  # Written by build_icd10_membership.py.

SOURCE = json.loads((DOC / "fields.json").read_text())
BY_ID = {f["id"]: f for f in SOURCE}
NAMES = {"A": "Dati anagrafici", "B": "Segnalazione", "C": "Proposte di setting assistenziali"}


def far(fid, join):
    return {"trace": BY_ID[fid]["trace"], "field": fid, "join": join}


def place(*fids):
    return f"{', '.join(fids)}, p. {BY_ID[fids[0]]['page']}"


# --- Field domains: id -> (constraints, status, decisions) -------------------
TOWN = regex("[0-9]{6}|999[0-9A-Za-z]{3}")
TIME = regex("(?:[01][0-9]|2[0-3])[0-5][0-9]")
FLAG = digits(0, 1, 1)
ICD10 = [{"kind": "reference_data", "datasets": ["ICD10"], "fallback_values": [], "metadata_bindings": []}]
HOSPITAL = ["01", "02", "03", "04", "05"]
TERRITORY = [str(n) for n in range(11, 25)]
DOMAIN = {
    **{f: (allowed(*sioc.COMPANIES), C, "D-13") for f in ("1.1", "2.1", "3.1")},
    "1.4": (digits(1, 6, 1), C, "D-06"), "1.8": (digits(1, 3, 1), C, ""), "1.10": (TOWN, C, "D-09"),
    "1.11": (regex("[0-9A-Za-z]{3}"), C, "D-09"), "1.12": (TOWN, C, "D-07, D-09"), "1.13": (regex("[0-9]{6}"), C, "D-07, D-09"),
    "1.14": (regex("[0-9]{6}"), C, "D-09"), "1.15": (regex("[0-9]{6}"), C, "D-09"), "1.17": (regex("[01]{7}000"), C, ""),
    "2.3": (regex("[0-9A-Za-z]{6}"), C, "D-09"), "2.4": (digits(1, 2, 1), C, ""), "2.5": (allowed(*HOSPITAL, *TERRITORY), C, ""),
    "2.6": (regex("[0-9A-Za-z]{8}"), C, "D-08, D-09"), "2.7": (regex("[0-9A-Za-z]{2}"), C, "D-08, D-09"),
    "2.9": (TIME, C, ""), "2.12": (ICD10, C, "D-05"), "2.13": (ICD10, C, "D-05"),
    "3.4": (allowed("P", "D"), C, ""),
    "3.5": (allowed("01", "02", "04", "05", *(str(n) for n in range(10, 18)), "23", "31"), C, ""),
    **{f"3.{n}": (FLAG, C, "") for n in range(6, 19)},
    "3.19": (digits(1, 2, 1, 9), C, "D-10"), "3.20": (digits(1, 2, 1), C, ""),
    **{f: (TIME, C, "") for f in ("3.22", "3.24", "3.26")},
}
# "SE ...": required only then. The source never forbids the field otherwise (D-08).
FROM_WARD, DEFINITIVE = when("2.5", "01"), when("3.4", "D")
NO_TAX_CODE = and_(*present("1.4"), {"not": eq("1.4", "1")})
PRESENCE = {
    "1.6": ([NO_TAX_CODE], C, "D-06"), "1.7": ([NO_TAX_CODE], C, "D-06"),
    **{f: ([FROM_WARD], C, "D-08") for f in ("2.6", "2.7", "2.11")},
    "2.10": ([and_(*present("2.5"), one_of("in", "2.5", ("01", "14", "15", "16", "17")))], C, "D-08"),
    "3.19": ([and_(*present("3.5"), one_of("in", "3.5", ("11", "12")))], C, "D-10"),
    **{f: ([DEFINITIVE], C, "D-11") for f in ("3.23", "3.24", "3.25")},
}

KEYS = {"A": ["1.1", "1.2"], "B": ["2.1", "2.2"], "C": ["3.1", "3.2", "3.3"]}
TRANSITION = {t: keys[:2] for t, keys in KEYS.items()}
DERIVED = {"A": {"town_prefix": substring("1.12", 1, 3)}, "B": {},
           "C": {"closing_year": substring("3.23", 5, 4),
                 "closing_quarter": {"kind": "calendar_quarter", "source_ref": ref("3.23"), "date_format": "DDMMYYYY"}}}
# At most one definitive setting, any number of proposals (G-01).
UNIQUE = {"C": [{"fields": TRANSITION["C"], "uniqueness_scope": "trace", "error_code": "E_COT_DUPLICATE_DEFINITIVE", "when": eq("3.4", "D")}]}

# --- Joins -------------------------------------------------------------------
UNAVAILABLE = related("unknown", "W_COT_TRACE_UNAVAILABLE", "Tracciato collegato non disponibile.")
NOT_COMPARABLE = related("unknown", "W_COT_DATE_NOT_EVALUABLE", "Date non confrontabili.")


def join(jid, source, target, cardinality, record, trace=UNAVAILABLE, keys=TRANSITION):
    return {"id": jid, "target_trace": target, "source_fields": keys[source], "target_fields": keys[target],
            "cardinality": cardinality, "scope": "current_submission", "namespace_parameters": [],
            "on_missing_record": record, "on_missing_trace": trace}


def missing(message):
    return related("violation", "RELATED_RECORD_ABSENT", message, "E_RELATED_RECORD_MISSING")


def absent(message):
    """The missing record is reported once, by the mandatory join."""
    return related("not_applicable", "RELATED_RECORD_ABSENT", message)


def itself(trace):
    """An invalid date makes a comparison undetermined: only the second pass can
    report that without stopping the run, and a join is what selects it."""
    return join(f"SELF_{trace}", trace, trace, "exactly_one", NOT_COMPARABLE, NOT_COMPARABLE, KEYS)


JOINS = {
    "A": [join("TO_REPORT", "A", "B", "exactly_one", missing("Segnalazione assente.")),
          join("TO_PROPOSALS", "A", "C", "one_or_many", missing("Proposta di setting assente.")),
          join("TO_DEFINITIVE", "A", "C", "zero_or_many", absent("Nessuna proposta: setting definitivo non cercato."))],
    "B": [join("REPORT_TO_PATIENT", "B", "A", "exactly_one", missing("Anagrafica assente.")), itself("B")],
    "C": [join("PROPOSAL_TO_PATIENT", "C", "A", "exactly_one", missing("Anagrafica assente.")),
          join("PROPOSAL_TO_REPORT", "C", "B", "zero_or_one", absent("Segnalazione assente: date non confrontabili.")),
          join("SAME_TRANSITION", "C", "C", "zero_or_many", absent("Nessuna proposta nella transizione.")), itself("C")],
}


# --- Rules -------------------------------------------------------------------
def exists(name, via, message, status, source, refs):
    return rule(name, {"const": True}, [{"kind": "record_exists", "join": via}], "E_RELATED_RECORD_MISSING", message, status, source, refs)


def date_order(name, first, last, message, *only):
    """`first` <= `last`, two fields of the C record or the signalling date. A date
    whose "SE" condition is false is free: `only` holds that condition (D-08)."""
    via = "PROPOSAL_TO_REPORT" if BY_ID[first]["trace"] == "B" else "SELF_C"
    return rule(f"COT-C-{name}", and_(*only, *present(last), {"is_present": {"ref": far(first, via)}}),
                [{"kind": "field_compare", "left": {"ref": ref(last)}, "operator": ">=", "right": {"ref": far(first, via)}, "value_type": "date"}],
                "E_TEMPORAL_ORDER", message, D, f"{place(first)}; {place(last)}", "D-12")


ABROAD, PRINCIPAL = "E_COT_ABROAD_RESIDENCE", "E_COT_REQUESTER_MISMATCH"
RELATION = f"{DECREE}, p. 1"
RULES = {
    "A": [
        rule("COT-A-ANONYMOUS-ID", when("1.4", "6", "1.3"), check("1.3", allowed(sioc.ANONYMOUS_ID)), "E_COT_ANONYMOUS",
             "Con tipo identificativo 6 l’identificativo è la lettera A ripetuta 20 volte.", C, place("1.3"), "D-06"),
        rule("COT-A-ABROAD-UNIT", and_(*present("1.12", "1.13"), {"derived_compare": {"derived_value": "town_prefix", "operator": "==", "value": "999"}}),
             check("1.13", allowed("999999")), ABROAD, "Residenza all’estero (1.12 inizia con 999): l’azienda di residenza deve essere 999999.", C, place("1.13", "1.12"), "D-07"),
        rule("COT-A-ABROAD-TOWN", when("1.13", "999999", "1.12"), check("1.12", regex("999[0-9A-Za-z]{3}")), ABROAD,
             "Azienda di residenza 999999 (estero): il comune deve essere 999 più il codice dello Stato.", C, place("1.13", "1.12"), "D-07"),
        exists("COT-A-REPORT", "TO_REPORT", "Nessuna segnalazione per questa transizione.", C, RELATION, "D-03"),
        exists("COT-A-PROPOSALS", "TO_PROPOSALS", "Nessuna proposta di setting per questa transizione.", C, RELATION, "D-03"),
        rule("COT-A-DEFINITIVE", {"const": True}, [{"kind": "set_exists", "join": "TO_DEFINITIVE", "predicate": eq("3.4", "D")}],
             "E_COT_DEFINITIVE_MISSING", "La transizione non ha un setting definitivo (3.4 = D): si inviano solo le transizioni chiuse.",
             D, f"{DECREE}, p. 5", "D-03"),
    ],
    "B": [
        exists("COT-B-PATIENT", "REPORT_TO_PATIENT", "Nessuna anagrafica per questa segnalazione.", C, RELATION, "D-03"),
        *(rule(f"COT-B-REQUESTER-{name}", when("2.4", value, "2.5"), check("2.5", allowed(*codes)), PRINCIPAL, message, C, place("2.5", "2.4"))
          for name, value, codes, message in (
              ("HOSPITAL", "1", HOSPITAL, "Dimissione da ospedale (2.4 = 1): il soggetto richiedente va da 01 a 05."),
              ("TERRITORY", "2", TERRITORY, "Ammissione da territorio (2.4 = 2): il soggetto richiedente va da 11 a 24."))),
        rule("COT-B-TRANSITION-YEAR", and_(*present("2.2", "2.8")),
             [{"kind": "substring_equals_derived_year", "field": ref("2.2"), "start": 1, "length": 4, "source_ref": far("2.8", "SELF_B"),
               "source_format": "DDMMYYYY", "year_digits": 4}], "E_COT_TRANSITION_YEAR",
             "Le prime 4 cifre dell’identificativo devono essere l’anno della data di segnalazione.", D, place("1.2"), "D-12"),
    ],
    "C": [
        exists("COT-C-PATIENT", "PROPOSAL_TO_PATIENT", "Nessuna anagrafica per questa proposta.", C, RELATION, "D-03"),
        rule("COT-C-ONLY-DEFINITIVE", when("3.4", "P", "3.5"), check("3.5", regex("^(?:10|31)$", "forbidden")), "E_COT_SETTING_ONLY_DEFINITIVE",
             "I setting 10 (domicilio non assistito) e 31 (decesso) sono ammessi solo con tipologia D.", C, place("3.5"), ""),
        rule("COT-C-SUITABLE-PROPOSAL", DEFINITIVE,
             [{"kind": "set_exists", "join": "SAME_TRANSITION", "predicate": and_(eq("3.4", "P"), eq("3.20", "1"))}], "E_COT_PROPOSAL_MISSING",
             "Il setting definitivo segue una proposta idonea: manca un record P con esito 1 nella stessa transizione.", D, f"{DECREE}, p. 4", "D-03"),
        date_order("EVALUATION-DATE", "2.8", "3.21", "La chiusura della valutazione precede la data di segnalazione."),
        date_order("CLOSING-DATE", "3.21", "3.23", "La chiusura del servizio precede la chiusura della valutazione.", DEFINITIVE),
        date_order("ENTRY-DATE", "3.23", "3.25", "L’ingresso nel setting definitivo precede la chiusura del servizio.", DEFINITIVE),
        date_order("FIRST-ACCESS-DATE", "3.25", "3.27", "Il primo accesso ADI/CP precede l’ingresso nel setting definitivo.",
                   DEFINITIVE, *present("3.5"), one_of("in", "3.5", ("11", "12"))),
        # The first failure is the only one reported, so a wrong year hides the quarter.
        rule("COT-C-PERIOD", when("3.4", "D", "3.23"),
             [{"kind": "derived_compare", "derived_value": f"closing_{value}", "operator": operator, "value": {"parameter": parameter}}
              for value, operator, parameter in (("year", "==", "anno"), ("quarter", "<=", "trimestre"))],
             "E_COT_REPORTING_PERIOD", "La chiusura della segnalazione deve cadere fra il 1° gennaio e la fine del trimestre dell’invio.",
             D, f"{place('3.23')}; {DECREE}, p. 5", "D-01, D-02"),
    ],
}
TABLES = "Tabella non fornita: solo controllo della forma."
DEFERRED = {
    "A": [
        deferred("COT-A-CODE-TABLES", ["1.10", "1.11", "1.12", "1.13", "1.14", "1.15"], TABLES, "D-09"),
        deferred("COT-A-IDENTIFIER", ["1.3", "1.5", "1.11", "1.16"],
                 "La fonte non descrive la forma dei codici; cittadini italiani e codice fiscale, codice sanitario e residenza in Veneto non sono confrontati.", "D-06"),
        deferred("COT-A-SAME-PATIENT", ["1.2", "1.3"], "Un identificativo già inviato può passare a un altro assistito in un invio successivo: serve per le correzioni.", "D-01"),
    ],
    "B": [
        deferred("COT-B-CODE-TABLES", ["2.3", "2.6", "2.7"], TABLES, "D-09"),
        deferred("COT-B-CONDITIONED", ["2.6", "2.7", "2.10", "2.11", "2.12", "2.13"], "Con un altro soggetto richiedente i campi sono facoltativi: se compilati si controlla solo il valore.", "D-08"),
    ],
    "C": [
        deferred("COT-C-CONDITIONED", ["3.19", "3.23", "3.24", "3.25", "3.26", "3.27"], "Fuori dalla loro condizione i campi sono facoltativi: se compilati si controlla solo il valore.", "D-08, D-10"),
        deferred("COT-C-PRIORITY", ["3.5"], "Priorità fra setting multipli: il tracciato riporta solo il setting principale.", "D-14"),
        deferred("COT-C-OUTCOME", ["3.20"], "La fonte non dice quale esito deve avere un setting definitivo né quante proposte idonee sono ammesse.", "D-14"),
    ],
}

# --- Submission and history ---------------------------------------------------
# Cumulative within the year (D-01): the quarterly history of CAD and SIAR.
PARAMETERS = [{"id": "azienda", "type": "string", "allowed_values": sioc.COMPANIES},
              {"id": "anno", "type": "integer", "min": 2027, "max": 9999}, {"id": "trimestre", "type": "integer", "min": 1, "max": 4}]
RECORD_KEYS = [{"trace": t, "key": "record_key"} for t in NAMES]
PERSISTENCE = {
    "namespace_parameters": ["azienda"],
    "namespace_bindings": [{"trace": t, "field": KEYS[t][0], "parameter": "azienda", "comparison": "logical_text_exact",
                            "error_code": "E_NAMESPACE_VALUE_MISMATCH",
                            "message_template": "L’azienda erogatrice non coincide con quella dell’invio."} for t in NAMES],
    "version_compatibility": {"kind": "same_schema_version"}, "run_uniqueness": RECORD_KEYS, "cross_run_audit": RECORD_KEYS,
    "history_identity_invariants": [],
    "snapshot": {"scope_parameters": ["azienda"], "period": {"year_parameter": "anno", "quarter_parameter": "trimestre"},
                 "approved_immutable": True, "require_explicit_approval": True, "commit": "atomic_idempotent",
                 "missing_trace_policy": {"consent": "proceed_or_abort", "warning_code": "W_COT_MISSING_TRACE",
                                          "on_absent_trace": "preserve", "present_trace_is_complete": True}},
    "temporal_rules": [], "storage_protection": "external_secure_configuration_required",
}


# --- Schema ------------------------------------------------------------------
def field(f):
    phys = sioc.physical({**f, "type": "Data" if f["type"] == "D" else f["type"]})
    mandatory = f["obligation"] in ("SI", "Sì")
    constraints = DOMAIN.get(f["id"], ([],))[0]
    if phys["type"] == "date":
        constraints = [{"kind": "date", "format": "DDMMYYYY", "calendar_valid": True}]
    return {"id": f["id"], "name": " ".join(f["name"].split()), "physical": phys, "missing_value": {"kind": "spaces"},
            "presence": {"base": "required" if mandatory and f["id"] not in PRESENCE else "optional",
                         "required_if": PRESENCE.get(f["id"], ([],))[0], "forbidden_if": []},
            "constraints": constraints,
            "regulatory_metadata": {"source_page": f["page"], "source_type": f["type"], "source_obligation": f["obligation"],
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
            **({"unique_keys": UNIQUE[t]} if t in UNIQUE else {}),
            "joins": JOINS[t], "identity": [{"target": "episode_id", "field": KEYS[t][1]}],
            "named_conditions": {}, "derived_values": DERIVED[t], "repeated_groups": [],
            "rules": RULES[t], "documented_non_executable_rules": DEFERRED[t],
        })
    return {
        "schema_format_version": 3, "flow_id": "COT", "schema_version": VERSION, "regulatory_version": "2026-11",
        "source": {"title": PDF, "sha256": PDF_SHA, "authority": "Regione del Veneto", "last_update": "2026-11",
                   "status": "RUNTIME_CANDIDATE", "full_normative_compliance": False, "decisions": "docs/normative/cot/decisions.md"},
        "encoding": {"mode": "runtime_required", "position_unit": "byte"},
        "required_capabilities": ["local.v1", "expressions.v1", "joins.v1", "joins.sets.v1", "derived.substring.v1", "derived.calendar_quarter.v1", "parameters.compare.v1",
                                  "persistence.namespace_binding.v1", "persistence.snapshot.v1", "persistence.audit.v1"],
        "parameters": PARAMETERS,
        "reference_data": [{"id": "ICD10", "dataset_id": table["dataset_id"], "version": table["version"], "path": DATASET,
                            "sha256": hashlib.sha256(raw).hexdigest(), "metadata_attributes": []}],
        "traces": traces, "persistence_policy": PERSISTENCE,
    }


# --- Matrix ------------------------------------------------------------------
GENERAL = [
    ("Invio trimestrale e incrementale, cumulativo nell’anno", f"{DECREE}, p. 5; decisione dell’autore", "`snapshot` con `anno` e `trimestre`, `cross_run_audit`", C, "D-01", "storico_cumulativo"),
    ("Una sola azienda per invio", "decisione dell’autore", "`namespace_bindings` su 1.1, 2.1 e 3.1, `E_NAMESPACE_VALUE_MISMATCH`", D, "D-13", "una_azienda_per_invio"),
    ("Un solo setting definitivo per transizione", f"{DECREE}, p. 3; decisione dell’autore", "`unique_keys` con `when`, `E_COT_DUPLICATE_DEFINITIVE`", D, "D-04, G-01", "un_solo_definitivo"),
    ("ICD-10-IM per le transizioni chiuse dal 2027", "2.12 e 2.13, p. 5; decisione dell’autore", "`reference_data`; `anno` parte da 2027", D, "D-05", "diagnosi_icd9, segnalazione_del_2026"),
    ("SI, NO", "colonna Obbligatorio", "`required`, `optional`; `required_if` per i SI con una condizione", C, "D-08", "ogni_campo_obbligatorio_vuoto"),
]


def matrix(schema):
    cases = json.loads(CASES.read_text())["cases"]
    out = ["# COT novembre 2026: matrice di tracciabilità", "",
           f"Generata da `docs/verification/generate_cot_schema.py`. Fonte: `{PDF}`, pagina e posizione iniziale.",
           f"\"{DECREE}\" è `schemas/xlsx/Flusso COT.pdf`. Stati: CONFERMATA, DERIVATA, LIMITE ACCETTATO.",
           "I riferimenti D-nn e G-nn sono in [decisions.md](decisions.md).",
           "I test sono casi di `tests/fixtures/COT/cases.json` o funzioni di `tests/cot_schema.rs`.", "",
           "## Regole generali", "", "| Requisito | Fonte | Primitiva | Stato | Rif. | Test |", "|---|---|---|---|---|---|",
           *(f"| {' | '.join(row)} |" for row in GENERAL), ""]
    for t in schema["traces"]:
        out += [f"## Tracciato {t['id']}: {len(t['fields'])} campi, {t['record_length']} byte", "",
                f"Chiave: {', '.join(t['record_key']['fields'])}, i campi marcati X. Primitiva `record_key`. Stato CONFERMATA. Test: `chiavi`.", "",
                "| Campo | Fonte | Nome | Obbligo: fonte → schema | Dominio: primitiva | Stato | Rif. | Test |", "|---|---|---|---|---|---|---|---|"]
        for f in t["fields"]:
            p, m, fid = f["physical"], f["regulatory_metadata"], f["id"]
            shown = f"`{f['presence']['base']}`" + (" + `required_if`" if f["presence"]["required_if"] else "")
            kinds = ", ".join(sorted({f"`{c['kind']}`" for c in f["constraints"]})) or f"`{p['type']}`"
            refs = ", ".join(sorted({r for _, _, refs in (DOMAIN.get(fid, (0, 0, "")), PRESENCE.get(fid, (0, 0, ""))) for r in refs.split(", ") if r}))
            tests = [c["id"] for c in cases if fid in c["set"] or fid in c.get("proposta", {})]
            if f["presence"]["base"] == "required": tests.append(sioc.GENERIC["required"])
            if any(c["kind"] == "allowed_values" for c in f["constraints"]): tests.append(sioc.GENERIC["domain"])
            if p["type"] in ("numeric", "date"): tests.append(sioc.GENERIC["type"])
            out.append(f"| {fid} | p. {m['source_page']}, pos. {p['start']}/{p['length']}, {m['source_type']} | {f['name']} | "
                       f"{m['source_obligation']} → {shown} | {kinds} | {C} | {refs} | {', '.join(tests or ['valido'])} |")
        out += ["", "| Regola | Fonte | Primitive | Codice | Stato | Rif. | Test |", "|---|---|---|---|---|---|---|"]
        for r in t["rules"]:
            m = r["regulatory_metadata"]
            kinds = ", ".join(sorted({f"`{a['constraint']['kind'] if a['kind'] == 'constraint' else a['kind']}`" for a in r["assertions"]}))
            tests = [c["id"] for c in cases if r["id"] in c.get("rules", [])]
            assert tests, r["id"]
            out.append(f"| {r['id']} | {m['source']} | {kinds} | `{r['error_code']}` | {m['status']} | {m['decision']} | {', '.join(tests)} |")
        out += ["", "| Requisito non eseguito | Campi | Motivo | Stato |", "|---|---|---|---|"]
        out += [f"| {r['id']} | {', '.join(r['fields'])} | {r['reason']} | {L}, {r['decision_reference']} |" for r in t["documented_non_executable_rules"]]
        out.append("")
    return "\n".join(out)


def rows(trace, base):
    """The base records of one trace: C has the suitable proposal and the definitive one."""
    out = []
    for values in ([base, {**base, **base["definitivo"]}] if trace["id"] == "C" else [base]):
        row = bytearray(b" " * trace["record_length"])
        for f in trace["fields"]:
            value, at = values.get(f["id"], "").encode(), f["physical"]["start"] - 1
            assert len(value) <= f["physical"]["length"], f["id"]
            row[at:at + len(value)] = value
        out.append(row.decode() + "\n")
    return "".join(out)


def main():
    schema = build()
    text = json.dumps(schema, ensure_ascii=False, indent=1) + "\n"
    base = json.loads(CASES.read_text())["base"]
    outputs = {SCHEMA: text, EMBEDDED: text, MATRIX: matrix(schema),
               **{CASES.parent / t["id"] / "valid.dat": rows(t, base) for t in schema["traces"]}}
    if sys.argv[1:] == ["--write"]:
        for path, text in outputs.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.encode())
    elif sys.argv[1:]:
        sys.exit("usage: generate_cot_schema.py [--write]")
    elif stale := [str(p.relative_to(ROOT)) for p, t in outputs.items() if not p.exists() or p.read_bytes() != t.encode()]:
        sys.exit(f"stale: {', '.join(stale)}")
    print("COT schema:", {t["id"]: (len(t["fields"]), t["record_length"], len(t["rules"])) for t in schema["traces"]})


if __name__ == "__main__":
    main()
