//! COT November 2026: synthetic records only, through the real service.
//! Expected codes in cases.json come from the sources, not the engine.
#![cfg(feature = "embedded-bundle")]
use lintra::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, sync::Arc};

const SCHEMA: &str = "schemas/operational/COT/2026-11.runtime-candidate.1/flow.json";
const TRACES: [&str; 3] = ["A", "B", "C"];
/// Company, year and quarter of a submission.
type Submission<'a> = (&'a str, i64, i64);
/// The submission of the base records.
const Q1: Submission = ("503", 2027, 1);
type Values = BTreeMap<String, String>;
type Rows = BTreeMap<&'static str, Vec<Vec<u8>>>;

fn json_file(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn cases() -> Value {
    json_file("tests/fixtures/COT/cases.json")
}
fn values(value: &Value) -> Values {
    serde_json::from_value(value.clone()).unwrap()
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
fn set(pairs: &[(&str, &str)]) -> Values {
    let owned = pairs.iter().map(|(k, v)| ((*k).into(), (*v).into()));
    owned.collect()
}
/// One closed transition: A, B, the suitable proposal and the definitive
/// setting. `changes` reach all but the proposal, which has its own.
fn transition(schema: &Value, changes: &Values, proposal: &Values) -> Rows {
    let mut base = cases()["base"].take();
    let definitive = values(&base["definitivo"].take());
    base.as_object_mut().unwrap().remove("definitivo");
    let base = values(&base);
    let record = |id: &str, layers: &[&Values]| {
        let mut all = base.clone();
        layers.iter().for_each(|layer| all.extend((*layer).clone()));
        let mut row = vec![b' '; trace(schema, id)["record_length"].as_u64().unwrap() as usize];
        for field in fields(schema, id) {
            let value = all.get(field["id"].as_str().unwrap());
            let (value, at) = (value.map_or("", |v| v), span(field));
            assert!(value.len() <= at.len(), "{}", field["id"]);
            row[at.start..at.start + value.len()].copy_from_slice(value.as_bytes());
        }
        row
    };
    BTreeMap::from([
        ("A", vec![record("A", &[changes])]),
        ("B", vec![record("B", &[changes])]),
        (
            "C",
            vec![
                record("C", &[proposal]),
                record("C", &[&definitive, changes]),
            ],
        ),
    ])
}
/// A closed transition with its own number, everything else as in the base.
fn numbered(schema: &Value, number: &str, changes: &[(&str, &str)]) -> Rows {
    let ids = set(&[("1.2", number), ("2.2", number), ("3.2", number)]);
    let mut all = ids.clone();
    all.extend(set(changes));
    transition(schema, &all, &ids)
}
fn join(parts: &[&Rows]) -> Rows {
    let mut all = Rows::new();
    for part in parts {
        for (id, rows) in *part {
            all.entry(id).or_default().extend(rows.clone());
        }
    }
    all
}

struct Key;
impl PersistenceKeyProvider for Key {
    fn resolve(&self, _: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
        Ok(Arc::new(PersistenceKey::new(vec![0xab; 32])?))
    }
}
#[derive(Default)]
struct Audit(Vec<HistoricalDiff>);
impl HistoricalAuditSink for Audit {
    fn on_diff(&mut self, diff: &HistoricalDiff) -> Result<(), ReportError> {
        self.0.push(diff.clone());
        Ok(())
    }
    fn on_summary(&mut self, _: &HistoricalAuditSummary) -> Result<(), ReportError> {
        Ok(())
    }
}
/// The embedded schema and one archive, empty at first.
struct Cot {
    service: ValidationService,
    key: SchemaKey,
    protector: IdentityProtector,
    archive: SQLitePersistenceAdapter,
    _dir: tempfile::TempDir,
}
struct Run {
    summary: ValidationSummary,
    errors: Vec<ValidationError>,
    diffs: Vec<HistoricalDiff>,
    approvable: bool,
}
impl Cot {
    fn new() -> Self {
        let catalog = AnalysisBundle::builtin().unwrap();
        let key = SchemaKey {
            flow_id: FlowId("COT".into()),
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
        let dir = tempfile::tempdir_in("target").unwrap();
        let path = dir.path().join("archive");
        let archive = SQLitePersistenceAdapter::create(&path, Some("synthetic"), &Key).unwrap();
        Self {
            service,
            key,
            protector,
            archive,
            _dir: dir,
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
    /// LocalOnly on the first trace given.
    fn local(&self, rows: &Rows) -> (ValidationSummary, Vec<ValidationError>) {
        let (dir, mut sink) = (tempfile::tempdir().unwrap(), VecSink::default());
        let outcome = self.service.validate(
            self.request(dir.path(), rows, ValidationMode::LocalOnly),
            &mut sink,
            &mut |_| {},
            &CancellationToken::default(),
        );
        (outcome.unwrap().summary, sink.errors().to_vec())
    }
    /// Full against the archive, approving a clean submission when asked.
    fn submit(
        &self,
        rows: &Rows,
        (company, year, quarter): Submission,
        approve: bool,
    ) -> Result<Run, HistoricalValidationError> {
        let (dir, mut sink) = (tempfile::tempdir().unwrap(), VecSink::default());
        let request = HistoricalSnapshotValidationRequest {
            validation: HistoricalValidationRequest {
                validation: self.request(dir.path(), rows, ValidationMode::Full),
                parameters: BTreeMap::from([
                    ("azienda".into(), NamespaceValue::String(company.into())),
                    ("anno".into(), NamespaceValue::Integer(year)),
                    ("trimestre".into(), NamespaceValue::Integer(quarter)),
                ]),
                submission_id: format!("{company}-{year}-T{quarter}"),
            },
            proceed_consent: None,
            origins: Vec::new(),
        };
        let mut audit = Audit::default();
        let outcome =
            HistoricalValidationService::new(&self.service, &self.archive, &self.protector)
                .validate_snapshot(
                    request,
                    &mut sink,
                    &mut audit,
                    &mut |_| {},
                    &CancellationToken::default(),
                )?;
        let (summary, approvable) = match outcome {
            HistoricalValidationOutcome::Preview(mut preview) => {
                if approve {
                    let cancel = CancellationToken::default();
                    preview.approve_commit(&cancel, |_, _, _| Ok(())).unwrap();
                }
                (preview.outcome().summary.clone(), true)
            }
            HistoricalValidationOutcome::ValidationOnly(outcome) => (outcome.summary, false),
        };
        Ok(Run {
            summary,
            errors: sink.errors().to_vec(),
            diffs: audit.0,
            approvable,
        })
    }
    fn run(&self, rows: &Rows, submission: Submission) -> Run {
        self.submit(rows, submission, false).unwrap()
    }
    /// Approves a submission and counts its differences by kind.
    fn approve(&self, rows: &Rows, submission: Submission) -> [usize; 4] {
        let run = self.submit(rows, submission, true).unwrap();
        assert!(run.approvable, "{:#?}", run.errors);
        [
            HistoricalChange::Inserted,
            HistoricalChange::Updated,
            HistoricalChange::Removed,
            HistoricalChange::Unchanged,
        ]
        .map(|kind| run.diffs.iter().filter(|d| d.change() == kind).count())
    }
}
fn codes(errors: &[ValidationError]) -> Vec<String> {
    let symbols = errors.iter().map(|e| e.code.as_symbol().unwrap());
    let mut codes: Vec<_> = symbols.map(str::to_owned).collect();
    codes.sort();
    codes
}
/// Rules left undetermined by a run.
fn unknown(summary: &ValidationSummary) -> Vec<String> {
    let controls = &summary.full_validation.as_ref().unwrap().controls;
    let unknown = controls.iter().filter(|c| c.unknown > 0);
    let mut unknown: Vec<_> = unknown.map(|c| c.rule_id.clone()).collect();
    unknown.sort();
    unknown
}

/// The PDF table and the schema have the same 59 fields, without gaps.
#[test]
fn campi_e_lunghezze_del_pdf() {
    let schema = json_file(SCHEMA);
    let source = json_file("docs/normative/cot/fields.json");
    for (id, count, length) in [("A", 17, 163), ("B", 15, 85), ("C", 27, 83)] {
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

#[test]
fn casi() {
    let (schema, cot) = (json_file(SCHEMA), Cot::new());
    let mut wrong = Vec::new();
    for case in cases()["cases"].as_array().unwrap() {
        let empty = json!({});
        let proposal = case.get("proposta").unwrap_or(&empty);
        let mut rows = transition(&schema, &values(&case["set"]), &values(proposal));
        // A file without records is present and complete, unlike a missing file.
        for absent in case["senza"].as_array().into_iter().flatten() {
            match absent.as_str().unwrap() {
                "P" => drop(rows.get_mut("C").unwrap().remove(0)),
                "D" => drop(rows.get_mut("C").unwrap().pop()),
                trace => rows.get_mut(trace).unwrap().clear(),
            }
        }
        let sent = case.get("invio").map(|sent| {
            let number = |at: usize| sent[at].as_i64().unwrap();
            (sent[0].as_str().unwrap(), number(1), number(2))
        });
        let run = cot.run(&rows, sent.unwrap_or(Q1));
        let undetermined = case.get("unknown").cloned().unwrap_or(json!([]));
        let (found, left) = (json!(codes(&run.errors)), json!(unknown(&run.summary)));
        if found != case["expect"] || left != undetermined {
            wrong.push(format!("{}: {found} {left}", case["id"]));
        }
        let clean = case["expect"] == json!([]) && undetermined == json!([]);
        assert_eq!(run.approvable, clean, "{}", case["id"]);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// One submission with a transition per variant: one field replaced in A, B or
/// the definitive record of C. Answers the errors of each changed record.
fn variants(tries: &[(&str, &Value, Vec<u8>)]) -> Vec<Vec<ValidationError>> {
    let (schema, cot) = (json_file(SCHEMA), Cot::new());
    let base = numbered(&schema, "202700000000", &[]);
    let mut all: Rows = TRACES.map(|id| (id, vec![])).into();
    for (n, (id, field, value)) in tries.iter().enumerate() {
        for (trace, mut rows) in base.clone() {
            for row in &mut rows {
                row[3..15].copy_from_slice(format!("2027{n:08}").as_bytes());
            }
            if trace == *id {
                rows.last_mut().unwrap()[span(field)].copy_from_slice(value);
            }
            all.get_mut(trace).unwrap().append(&mut rows);
        }
    }
    let mut found = vec![vec![]; tries.len()];
    for error in cot.run(&all, Q1).errors {
        let line = usize::try_from(error.line_number).unwrap() - 1;
        let (n, changed) = match error.trace_id.0.as_str() {
            "C" => (line / 2, line % 2 == 1),
            _ => (line, true),
        };
        if changed && error.trace_id.0 == tries[n].0 {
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
    // SI in the PDF is 11 + 11 + 25, less the 8 that carry a condition.
    assert_eq!(tries.len(), 11 + 7 + 21);
    for ((_, field, _), errors) in tries.iter().zip(variants(&tries)) {
        assert_eq!(codes(&errors), ["E_REQUIRED_FIELD"], "{}", field["id"]);
        assert!(on_field(&errors, field, ValidationCode::RequiredField));
    }
}

/// Every listed value is accepted; every other of the same width is not.
#[test]
fn ogni_dominio_chiuso() {
    let schema = json_file(SCHEMA);
    let mut tries = Vec::new();
    for id in TRACES {
        for field in fields(&schema, id) {
            if field["constraints"][0]["values"].is_array() {
                let width = span(field).len();
                let numbers = 0..10usize.pow(u32::try_from(width).unwrap());
                tries.extend(numbers.map(|n| (id, field, format!("{n:0width$}").into_bytes())));
                if width == 1 {
                    tries.extend((b'A'..=b'Z').map(|letter| (id, field, vec![letter])));
                }
            }
        }
    }
    assert_eq!(tries.len(), 3 * 1000 + 2 * 100 + 19 * 36);
    for ((_, field, value), errors) in tries.iter().zip(variants(&tries)) {
        let value = std::str::from_utf8(value).unwrap();
        let listed = field["constraints"][0]["values"].as_array().unwrap();
        let letter = value.parse::<u16>().is_err() && field["physical"]["type"] == "numeric";
        let code = if letter {
            ValidationCode::InvalidType
        } else {
            ValidationCode::InvalidDomain
        };
        let expected = !listed.contains(&json!(value));
        let found = on_field(&errors, field, code);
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

#[test]
fn lunghezza_del_record() {
    let (schema, cot) = (json_file(SCHEMA), Cot::new());
    for (id, rows) in transition(&schema, &Values::new(), &Values::new()) {
        for wrong in [rows[0][1..].to_vec(), [&rows[0][..], b" "].concat()] {
            let (_, errors) = cot.local(&Rows::from([(id, vec![wrong])]));
            assert_eq!(codes(&errors), ["E_RECORD_LENGTH"]);
        }
    }
}

#[test]
fn chiavi() {
    let (schema, cot) = (json_file(SCHEMA), Cot::new());
    let base = transition(&schema, &Values::new(), &Values::new());
    for id in TRACES {
        let mut twice = base.clone();
        twice.get_mut(id).unwrap().push(base[id][0].clone());
        assert!(codes(&cot.run(&twice, Q1).errors).contains(&"E_DUPLICATE_RECORD_KEY".into()));
    }
    let two = join(&[&base, &numbered(&schema, "202700000002", &[])]);
    assert_eq!(cot.run(&two, Q1).errors, []);
}

/// G-01: any number of proposals, one definitive setting per transition.
#[test]
fn un_solo_definitivo() {
    let (schema, cot) = (json_file(SCHEMA), Cot::new());
    let base = transition(&schema, &Values::new(), &Values::new());
    let other = |id: &str, proposal: &[(&str, &str)]| {
        let last = set(&[("3.3", id)]);
        transition(&schema, &last, &set(proposal))
            .remove("C")
            .unwrap()
    };
    let mut proposals = base.clone();
    let refused = other("", &[("3.3", "000003"), ("3.20", "2")]).remove(0);
    proposals.get_mut("C").unwrap().insert(0, refused);
    assert_eq!(cot.run(&proposals, Q1).errors, []);

    let mut twice = base;
    twice
        .get_mut("C")
        .unwrap()
        .push(other("000003", &[]).remove(1));
    let errors = cot.run(&twice, Q1).errors;
    assert_eq!(codes(&errors), ["E_COT_DUPLICATE_DEFINITIVE"]);
    assert_eq!(errors[0].line_number, 3);
    let message = "valore già presente alla riga 2, fra i record con 3.4 = \"D\".";
    assert!(
        errors[0].message.ends_with(message),
        "{}",
        errors[0].message
    );
}

#[test]
fn una_azienda_per_invio() {
    let (schema, cot) = (json_file(SCHEMA), Cot::new());
    let base = transition(&schema, &Values::new(), &Values::new());
    let run = cot.run(&base, ("901", 2027, 1));
    assert_eq!(codes(&run.errors), vec!["E_NAMESPACE_VALUE_MISMATCH"; 4]);
    for refused in [("510", 2027, 1), ("503", 2026, 4), ("503", 2027, 5)] {
        assert!(cot.submit(&base, refused, false).is_err(), "{refused:?}");
    }
}

/// D-01: each submission repeats the year so far. A record that is no longer
/// sent is reported as removed, a changed one as updated, and neither is an
/// error.
#[test]
fn storico_cumulativo() {
    let (schema, cot) = (json_file(SCHEMA), Cot::new());
    let april = [("3.23", "15042027"), ("3.25", "15042027"), ("3.27", "")];
    let first = numbered(&schema, "202700000001", &[]);
    let second = numbered(&schema, "202700000002", &april);
    // Inserted, updated, removed, unchanged.
    assert_eq!(cot.approve(&first, Q1), [4, 0, 0, 0]);
    let q2 = ("503", 2027, 2);
    assert_eq!(cot.approve(&join(&[&first, &second]), q2), [4, 0, 0, 4]);
    let corrected = numbered(&schema, "202700000001", &[("1.8", "2")]);
    let q3 = ("503", 2027, 3);
    assert_eq!(cot.approve(&join(&[&corrected, &second]), q3), [0, 1, 0, 7]);
    let q4 = ("503", 2027, 4);
    assert_eq!(cot.approve(&second, q4), [0, 0, 4, 4]);

    // The archive has no year boundary: in January the closed year is removed.
    let january = [("3.23", "15012028"), ("3.25", "15012028"), ("3.27", "")];
    let next_year = numbered(&schema, "202700000003", &january);
    assert_eq!(cot.approve(&next_year, ("503", 2028, 1)), [4, 0, 4, 0]);
}

/// Without a file the comparison between the traces cannot be decided, so the
/// submission is never approved; LocalOnly checks one file alone.
#[test]
fn un_file_mancante() {
    let (schema, cot) = (json_file(SCHEMA), Cot::new());
    let base = transition(&schema, &Values::new(), &Values::new());
    for id in TRACES {
        let mut partial = base.clone();
        partial.remove(id);
        assert!(cot.submit(&partial, Q1, false).is_err());
        let (summary, errors) = cot.local(&Rows::from([(id, base[id].clone())]));
        assert_eq!(errors, []);
        assert!(summary.full_validation.is_none());
    }
}
