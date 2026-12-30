//! HOSPICE November 2026: synthetic records only, through the real service.
//! Expected codes in cases.json come from the source document, not the engine.
#![cfg(feature = "embedded-bundle")]
use lintra::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, sync::Arc};

const SCHEMA: &str = "schemas/operational/HOSPICE/2026-11.runtime-candidate.1/flow.json";
const TRACES: [&str; 2] = ["1", "2"];
/// Company, year and quarter of a submission.
type Submission = (&'static str, i64, i64);
/// The submission of the base record.
const Q1: Submission = ("050503", 2027, 1);
type Values = BTreeMap<String, String>;
type Rows = BTreeMap<&'static str, Vec<Vec<u8>>>;

fn json_file(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn cases() -> Value {
    json_file("tests/fixtures/HOSPICE/cases.json")
}
fn trace<'a>(schema: &'a Value, id: &str) -> &'a Value {
    let mut traces = schema["traces"].as_array().unwrap().iter();
    traces.find(|t| t["id"] == id).unwrap()
}
fn fields<'a>(schema: &'a Value, id: &str) -> &'a Vec<Value> {
    trace(schema, id)["fields"].as_array().unwrap()
}
fn span(field: &Value) -> std::ops::Range<usize> {
    let at = |key: &str| field["physical"][key].as_u64().unwrap() as usize;
    at("start") - 1..at("start") - 1 + at("length")
}
/// The base record of a trace with the changes that belong to it.
fn record(schema: &Value, id: &str, changes: &Values) -> Vec<u8> {
    let mut all: Values = serde_json::from_value(cases()["base"].clone()).unwrap();
    all.extend(changes.clone());
    let mut row = vec![b' '; trace(schema, id)["record_length"].as_u64().unwrap() as usize];
    for field in fields(schema, id) {
        let value = all.get(field["id"].as_str().unwrap());
        let (value, at) = (value.map_or("", |v| v), span(field));
        assert!(value.len() <= at.len(), "{}", field["id"]);
        row[at.start..at.start + value.len()].copy_from_slice(value.as_bytes());
    }
    row
}
fn set(pairs: &[(&str, &str)]) -> Values {
    let owned = pairs.iter().map(|(k, v)| ((*k).into(), (*v).into()));
    owned.collect()
}
fn rows(schema: &Value, changes: &Values) -> Rows {
    TRACES
        .map(|id| (id, vec![record(schema, id, changes)]))
        .into()
}

struct Key;
impl PersistenceKeyProvider for Key {
    fn resolve(&self, _: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
        Ok(Arc::new(PersistenceKey::new(vec![0xab; 32])?))
    }
}
struct Audit;
impl HistoricalAuditSink for Audit {
    fn on_diff(&mut self, _: &HistoricalDiff) -> Result<(), ReportError> {
        Ok(())
    }
    fn on_summary(&mut self, _: &HistoricalAuditSummary) -> Result<(), ReportError> {
        Ok(())
    }
}
/// The embedded schema and one archive, empty at first.
struct Hospice {
    service: ValidationService,
    key: SchemaKey,
    protector: IdentityProtector,
    archive: InMemoryPersistenceRepository,
}
type Run = (ValidationSummary, Vec<ValidationError>);
impl Hospice {
    fn new() -> Self {
        let catalog = AnalysisBundle::builtin().unwrap();
        let key = SchemaKey {
            flow_id: FlowId("HOSPICE".into()),
            version: SchemaVersion("2026-11.runtime-candidate.1".into()),
        };
        let source = catalog.source(&key).unwrap();
        let registry = SchemaRegistry::new(
            source.repository(),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        );
        let service = ValidationService::new(Arc::new(registry))
            .with_reference_data(source.references(), DatasetPreparationPolicy::Strict);
        let protector = IdentityProtector::preflight(Some("synthetic"), &Key, None).unwrap();
        let audit = protector.audit().unwrap();
        Self {
            service,
            key,
            protector,
            archive: InMemoryPersistenceRepository::with_protection_audit(audit),
        }
    }
    fn request(&self, dir: &Path, rows: &Rows, mode: ValidationMode) -> ValidationRequest {
        let mut traces: Vec<_> = rows
            .iter()
            .map(|(id, rows)| {
                let path = dir.join(id);
                fs::write(&path, rows.join(&b'\n')).unwrap();
                TraceValidationInput {
                    trace_id: TraceId((*id).into()),
                    source: InputSource::Path(path),
                }
            })
            .collect();
        ValidationRequest {
            schema_key: self.key.clone(),
            scope: match mode {
                ValidationMode::Full => ValidationScope::Flow(FlowValidationInput { traces }),
                _ => ValidationScope::Trace(traces.remove(0)),
            },
            mode,
            options: ValidationOptions {
                record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                newline_policy: NewlinePolicy::AutoLfOrCrlf,
                max_errors: None,
            },
        }
    }
    /// LocalOnly on one trace.
    fn local(&self, rows: &Rows) -> Run {
        let (dir, mut sink) = (tempfile::tempdir().unwrap(), VecSink::default());
        let outcome = self.service.validate(
            self.request(dir.path(), rows, ValidationMode::LocalOnly),
            &mut sink,
            &mut |_| {},
            &CancellationToken::default(),
        );
        (outcome.unwrap().summary, sink.errors().to_vec())
    }
    /// Full against the archive, approving a clean submission named `approve`.
    fn submit(
        &self,
        rows: &Rows,
        (company, year, quarter): Submission,
        approve: Option<&str>,
    ) -> Result<Run, HistoricalValidationError> {
        let (dir, mut sink) = (tempfile::tempdir().unwrap(), VecSink::default());
        let request = HistoricalValidationRequest {
            validation: self.request(dir.path(), rows, ValidationMode::Full),
            parameters: BTreeMap::from([
                ("azienda".into(), NamespaceValue::String(company.into())),
                ("anno".into(), NamespaceValue::Integer(year)),
                ("trimestre".into(), NamespaceValue::Integer(quarter)),
            ]),
            submission_id: approve.unwrap_or("prova").into(),
        };
        let outcome =
            HistoricalValidationService::new(&self.service, &self.archive, &self.protector)
                .validate(
                    request,
                    &mut sink,
                    &mut Audit,
                    &mut |_| {},
                    &CancellationToken::default(),
                )?;
        let summary = match outcome {
            HistoricalValidationOutcome::Preview(mut preview) => {
                if approve.is_some() {
                    let cancel = CancellationToken::default();
                    preview.approve_commit(&cancel, |_, _, _| Ok(())).unwrap();
                }
                preview.outcome().summary.clone()
            }
            HistoricalValidationOutcome::ValidationOnly(outcome) => outcome.summary,
        };
        Ok((summary, sink.errors().to_vec()))
    }
    fn run(&self, rows: &Rows, submission: Submission) -> Run {
        self.submit(rows, submission, None).unwrap()
    }
}
fn codes(errors: &[ValidationError]) -> Vec<String> {
    let symbols = errors.iter().map(|e| e.code.as_symbol().unwrap());
    let mut codes: Vec<_> = symbols.map(str::to_owned).collect();
    codes.sort();
    codes
}

/// The PDF table and the schema have the same 46 fields, without gaps.
#[test]
fn campi_e_lunghezze_del_pdf() {
    let schema = json_file(SCHEMA);
    let source = json_file("docs/normative/hospice/fields.json");
    for (id, count, length) in [("1", 23, 263), ("2", 23, 156)] {
        let printed = source.as_array().unwrap().iter();
        let printed: Vec<_> = printed.filter(|f| f["trace"] == id).collect();
        let fields = fields(&schema, id);
        assert_eq!((fields.len(), printed.len()), (count, count));
        let mut next = 0;
        for (field, printed) in fields.iter().zip(printed) {
            assert_eq!(field["id"], printed["id"]);
            assert_eq!(span(field).start, next, "{}", field["id"]);
            assert_eq!(printed["start"], span(field).start + 1);
            assert_eq!(printed["length"], span(field).len());
            next = span(field).end;
        }
        assert_eq!(next, length);
        assert_eq!(trace(&schema, id)["record_length"], length);
    }
}

/// Rules left undetermined by a run.
fn unknown(summary: &ValidationSummary) -> Vec<String> {
    let controls = &summary.full_validation.as_ref().unwrap().controls;
    let unknown = controls.iter().filter(|c| c.unknown > 0);
    let mut unknown: Vec<_> = unknown.map(|c| c.rule_id.clone()).collect();
    unknown.sort();
    unknown
}

#[test]
fn casi() {
    let (schema, hospice) = (json_file(SCHEMA), Hospice::new());
    let mut wrong = Vec::new();
    for case in cases()["cases"].as_array().unwrap() {
        let changes = serde_json::from_value(case["set"].clone()).unwrap();
        let q1 = match case["azienda"].as_str() {
            Some("050901") => ("050901", 2027, 1),
            _ => Q1,
        };
        let (summary, errors) = hospice.run(&rows(&schema, &changes), q1);
        // A record of no known company cannot be compared with the other trace.
        let undetermined = case.get("unknown").cloned().unwrap_or(json!([]));
        if json!(codes(&errors)) != case["expect"] || json!(unknown(&summary)) != undetermined {
            wrong.push(format!(
                "{}: {errors:#?} {:?}",
                case["id"],
                unknown(&summary)
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// One submission with a stay per variant: the base record of `trace` with one
/// field replaced. Answers the errors of each variant.
fn variants(tries: &[(&str, &Value, Vec<u8>)]) -> Vec<Vec<ValidationError>> {
    let (schema, hospice) = (json_file(SCHEMA), Hospice::new());
    let mut all: Rows = TRACES.map(|id| (id, vec![])).into();
    for (n, (id, field, value)) in tries.iter().enumerate() {
        let stay = format!("HSP{n:010}");
        for (trace, mut rows) in rows(&schema, &set(&[("1", &stay), ("24", &stay)])) {
            if trace == *id {
                rows[0][span(field)].copy_from_slice(value);
            }
            all.get_mut(trace).unwrap().append(&mut rows);
        }
    }
    let mut found = vec![vec![]; tries.len()];
    for error in hospice.run(&all, Q1).1 {
        let n = usize::try_from(error.line_number).unwrap() - 1;
        if error.trace_id.0 == tries[n].0 {
            found[n].push(error);
        }
    }
    found
}
fn on_field(errors: &[ValidationError], field: &Value, code: ValidationCode) -> bool {
    let mut errors = errors.iter();
    errors.any(|e| e.code == code && e.field.as_ref().is_some_and(|f| field["id"] == *f.id.0))
}

#[test]
fn ogni_campo_obbligatorio_vuoto() {
    let schema = json_file(SCHEMA);
    let mut tries = Vec::new();
    for id in TRACES {
        let required = fields(&schema, id).iter();
        let required = required.filter(|f| f["presence"]["base"] == "required");
        tries.extend(required.map(|f| (id, f, vec![b' '; span(f).len()])));
    }
    assert_eq!(tries.len(), 37);
    for ((_, field, _), errors) in tries.iter().zip(variants(&tries)) {
        assert_eq!(codes(&errors), ["E_REQUIRED_FIELD"], "{}", field["id"]);
        assert!(on_field(&errors, field, ValidationCode::RequiredField));
    }
}

/// Every listed value is accepted; every other number of the same width is not.
/// Beyond three digits only the last three vary: the region is in `cases.json`.
#[test]
fn ogni_dominio_chiuso() {
    let schema = json_file(SCHEMA);
    let mut tries = Vec::new();
    for id in TRACES {
        for field in fields(&schema, id) {
            if field["constraints"][0]["values"].is_array() {
                let width = span(field).len();
                let tail = width.min(3);
                let first = field["constraints"][0]["values"][0].as_str().unwrap();
                let head = &first[..width - tail];
                let numbers = 0..10usize.pow(u32::try_from(tail).unwrap());
                tries
                    .extend(numbers.map(|n| (id, field, format!("{head}{n:0tail$}").into_bytes())));
            }
        }
    }
    assert_eq!(tries.len(), 6 * 10 + 100 + 2 * 1000);
    for ((_, field, value), errors) in tries.iter().zip(variants(&tries)) {
        let value = std::str::from_utf8(value).unwrap();
        let listed = field["constraints"][0]["values"].as_array().unwrap();
        let expected = !listed.contains(&json!(value));
        let found = on_field(&errors, field, ValidationCode::InvalidDomain);
        assert_eq!(found, expected, "{} {value}", field["id"]);
    }
}

#[test]
fn ogni_campo_numerico_o_data() {
    let schema = json_file(SCHEMA);
    let mut tries = Vec::new();
    for id in TRACES {
        for field in fields(&schema, id) {
            match field["physical"]["type"].as_str().unwrap() {
                "numeric" => tries.push((id, field, vec![b'X'; span(field).len()])),
                "date" => tries.push((id, field, b"31022027".to_vec())),
                _ => {}
            }
        }
    }
    for ((_, field, _), errors) in tries.iter().zip(variants(&tries)) {
        let date = field["physical"]["type"] == "date";
        let code = if date {
            ValidationCode::InvalidDate
        } else {
            ValidationCode::InvalidType
        };
        assert!(
            on_field(&errors, field, code),
            "{} {errors:#?}",
            field["id"]
        );
    }
}

/// An undetermined local condition is a technical error that stops the whole
/// run, so no broken field may produce one (`run` unwraps).
#[test]
fn nessun_campo_errato_interrompe_la_validazione() {
    let schema = json_file(SCHEMA);
    let mut tries = Vec::new();
    for id in TRACES {
        for field in fields(&schema, id) {
            let fills = b" X09".map(|fill| (id, field, vec![fill; span(field).len()]));
            tries.extend(fills);
        }
    }
    variants(&tries);
}

/// Every code printed in the PDF tables is accepted where the PDF cites them.
#[test]
fn codici_delle_tabelle_allegate() {
    let (schema, cases) = (json_file(SCHEMA), cases());
    let mut tries = Vec::new();
    for (table, count, ids) in [
        ("tabella_1", 96, vec!["31", "32", "38", "39", "40", "41"]),
        ("tabella_2", 6, vec!["33", "34"]),
    ] {
        let codes = cases[table].as_array().unwrap();
        assert_eq!(codes.len(), count);
        for field in fields(&schema, "2") {
            if ids.contains(&field["id"].as_str().unwrap()) {
                let codes = codes.iter().map(|c| format!("{:7}", c.as_str().unwrap()));
                tries.extend(codes.map(|c| ("2", field, c.into_bytes())));
            }
        }
    }
    for ((_, field, value), errors) in tries.iter().zip(variants(&tries)) {
        let value = String::from_utf8_lossy(value);
        assert!(errors.is_empty(), "{} {value}: {errors:#?}", field["id"]);
    }
}

#[test]
fn lunghezza_del_record() {
    let (schema, hospice) = (json_file(SCHEMA), Hospice::new());
    for id in TRACES {
        let row = record(&schema, id, &Values::new());
        for wrong in [row[1..].to_vec(), [&row[..], b" "].concat()] {
            let (_, errors) = hospice.local(&Rows::from([(id, vec![wrong])]));
            assert_eq!(codes(&errors), ["E_RECORD_LENGTH"]);
        }
    }
}

/// The key is stay, structure and admission year, so the same stay number is
/// valid in another structure.
#[test]
fn chiavi() {
    let (schema, hospice) = (json_file(SCHEMA), Hospice::new());
    let base = rows(&schema, &Values::new());
    for id in TRACES {
        let mut twice = base.clone();
        twice.get_mut(id).unwrap().push(base[id][0].clone());
        let (_, errors) = hospice.run(&twice, Q1);
        assert!(codes(&errors).contains(&"E_DUPLICATE_RECORD_KEY".into()));
    }
    let mut two = base;
    for (id, mut other) in rows(&schema, &set(&[("18", "050999"), ("45", "050999")])) {
        two.get_mut(id).unwrap().append(&mut other);
    }
    assert!(hospice.run(&two, Q1).1.is_empty());
}

/// Full refuses to start without both files; LocalOnly checks one of them and
/// never calls the run complete.
#[test]
fn un_solo_tracciato() {
    let (schema, hospice) = (json_file(SCHEMA), Hospice::new());
    for id in TRACES {
        let only = Rows::from([(id, vec![record(&schema, id, &Values::new())])]);
        assert!(matches!(
            hospice.submit(&only, Q1, None),
            Err(HistoricalValidationError::Validation(
                ValidationRunError::InvalidRequest(InvalidRequestError::MissingRequiredTrace(_))
            ))
        ));
        let (summary, errors) = hospice.local(&only);
        assert!(errors.is_empty(), "{errors:#?}");
        assert_eq!(summary.completeness(), ValidationCompleteness::Partial);
    }
}

/// D-01, D-06: every quarter holds only its own discharges, from 2027.
#[test]
fn ogni_trimestre_contiene_solo_le_sue_dimissioni() {
    let (schema, hospice) = (json_file(SCHEMA), Hospice::new());
    for (quarter, first, last) in [
        (1, "12012027", "31032027"),
        (2, "01042027", "30062027"),
        (3, "01072027", "30092027"),
        (4, "01102027", "31122027"),
    ] {
        for day in [first, last] {
            let rows = rows(&schema, &set(&[("43", day)]));
            for sent in 1..=4 {
                let (summary, errors) = hospice.run(&rows, ("050503", 2027, sent));
                assert_eq!(errors.is_empty(), sent == quarter, "{day} in {sent}");
                assert_eq!(summary.completeness(), ValidationCompleteness::Complete);
            }
        }
    }
    // An admission of 2026 is accepted, a submission of 2026 does not start.
    let admitted = [("20", "20122026"), ("27", "10122026"), ("28", "15122026")];
    let years = [("23", "2026"), ("46", "2026")];
    let rows = rows(&schema, &set(&[&admitted[..], &years[..]].concat()));
    assert_eq!(hospice.run(&rows, Q1).1, []);
    for refused in [
        ("050503", 2026, 4),
        ("050503", 2027, 5),
        ("050510", 2027, 1),
    ] {
        assert!(matches!(
            hospice.submit(&rows, refused, None),
            Err(HistoricalValidationError::Approval(
                SessionApprovalError::InvalidBinding
            ))
        ));
    }
}

/// D-01: a stay sent in a quarter is refused in every other one, in both
/// traces; the same quarter can be sent again, and replaces the one before.
#[test]
fn unicita_fra_trimestri() {
    let (schema, hospice) = (json_file(SCHEMA), Hospice::new());
    let send = |quarter, name: &str, changes: &[(&str, &str)]| {
        let rows = rows(&schema, &set(changes));
        let (_, errors) = hospice
            .submit(&rows, ("050503", 2027, quarter), Some(name))
            .unwrap();
        errors
    };
    assert_eq!(send(1, "primo", &[]), []);
    let april = ("43", "02042027");
    let errors = send(2, "secondo", &[april]);
    assert_eq!(codes(&errors), ["E_HOSPICE_KEY_ALREADY_SENT"; 2]);
    let traces: Vec<_> = errors.iter().map(|e| e.trace_id.0.as_str()).collect();
    assert_eq!(traces, TRACES);
    assert_eq!(
        errors[1].message,
        "La chiave primaria è già nell’invio approvato del trimestre 1 del 2027. Campi \
         controllati: 24 (Identificativo univoco assistito per episodio di presa in carico), \
         45 (Struttura erogatrice Codice STS11), 46 (Anno ricovero)."
    );
    // Another stay is free; so is the first one, corrected, in its quarter.
    let other = [("1", "HSP2027000002"), ("24", "HSP2027000002"), april];
    assert_eq!(send(2, "secondo-bis", &other), []);
    assert_eq!(send(1, "primo-corretto", &[("44", "1")]), []);
    assert_eq!(send(3, "terzo", &[("43", "01072027")]).len(), 2);
}

/// D-01: one company for submission, and each company has its own keys.
#[test]
fn una_azienda_per_invio() {
    let (schema, hospice) = (json_file(SCHEMA), Hospice::new());
    let base = rows(&schema, &Values::new());
    let other = ("050901", 2027, 1);
    let (_, errors) = hospice.run(&base, other);
    assert_eq!(codes(&errors), ["E_NAMESPACE_VALUE_MISMATCH"]);
    assert_eq!(hospice.submit(&base, Q1, Some("uno")).unwrap().1, []);
    let rows = rows(&schema, &set(&[("17", "050901"), ("43", "02042027")]));
    let sent = hospice.submit(&rows, ("050901", 2027, 2), Some("due"));
    assert_eq!(sent.unwrap().1, []);
}
