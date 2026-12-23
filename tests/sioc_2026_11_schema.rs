//! SIOC November 2026: synthetic records only, real compiler and services.
//! Expected codes in cases.json come from the source document, not the engine.
use lintra::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

const OPERATIONAL: &str = "schemas/operational/SIOC/2026-11.runtime-candidate.1/flow.json";
const COMPLETE: &str = "schemas/sioc/2026-11.complete.1/flow_schema.json";
const DATA: &str = "schemas/operational/SIOC/2026-11.runtime-candidate.1";
const TRACES: [&str; 5] = ["1", "2", "3", "4.1", "4.2"];
const YEAR: i64 = 2027;

type Values = BTreeMap<String, String>;

fn json_file(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn cases() -> Value {
    json_file("tests/fixtures/SIOC/2026-11/cases.json")
}
fn values(value: &Value) -> Values {
    serde_json::from_value(value.clone()).unwrap()
}
/// The complete schema without history and lookups, which need the service.
fn compiled() -> CompiledFlowSchema {
    let mut schema = json_file(COMPLETE);
    schema["reference_data"] = json!([]);
    for trace in schema["traces"].as_array_mut().unwrap() {
        for field in trace["fields"].as_array_mut().unwrap() {
            let constraints = field["constraints"].as_array_mut().unwrap();
            constraints.retain(|c| c["kind"] != "reference_data");
        }
    }
    schema["persistence_policy"] = Value::Null;
    let capabilities = schema["required_capabilities"].as_array_mut().unwrap();
    capabilities.retain(|c| !c.as_str().unwrap().starts_with("persistence."));
    let mut raw: RawFlowSchema = serde_json::from_value(schema).unwrap();
    raw.encoding.resolved = Some(RawResolvedEncoding::Utf8);
    SchemaCompiler.compile(raw).unwrap()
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
fn record(schema: &Value, id: &str, discharge: bool, changes: &Values) -> Vec<u8> {
    let base = if discharge && id == "3" {
        "3_dimissione"
    } else {
        id
    };
    let mut all = values(&cases()["base"][base]);
    all.extend(changes.clone());
    let mut row = vec![b' '; trace(schema, id)["record_length"].as_u64().unwrap() as usize];
    for (field, value) in &all {
        let Some(field) = fields(schema, id).iter().find(|f| f["id"] == **field) else {
            continue;
        };
        let span = span(field);
        assert!(value.len() <= span.len(), "{}", field["id"]);
        row[span.start..span.start + value.len()].copy_from_slice(value.as_bytes());
    }
    row
}
fn set(pairs: &[(&str, &str)]) -> Values {
    let owned = pairs.iter().map(|(k, v)| ((*k).into(), (*v).into()));
    owned.collect()
}
/// The base record in which the field may be filled, so that its content is checked.
fn fillable(schema: &Value, id: &str, field: &Value) -> Vec<u8> {
    let field = field["id"].as_str().unwrap();
    let discharge = !cases()["base"]["3"]
        .as_object()
        .unwrap()
        .contains_key(field);
    let changes = match field {
        "2.11" => set(&[("2.12", "2")]),
        _ => Values::new(),
    };
    record(schema, id, discharge, &changes)
}
fn local(schema: &CompiledFlowSchema, id: &str, bytes: &[u8]) -> Vec<ValidationError> {
    let trace_id = TraceId(id.into());
    let mut summary = ValidationSummaryBuilder::new(
        schema.key().clone(),
        ScopeSummary::Trace {
            trace_id: trace_id.clone(),
        },
    );
    let mut sink = VecSink::default();
    let raw = RawRecord {
        line_number: 1,
        bytes,
    };
    RecordValidator::new(schema, &trace_id)
        .unwrap()
        .validate_local(raw, &mut sink, &mut summary)
        .unwrap();
    sink.errors().to_vec()
}
fn codes(errors: &[ValidationError]) -> Vec<String> {
    let symbols = errors
        .iter()
        .map(|e| e.code.as_symbol().unwrap().to_owned());
    let mut codes: Vec<_> = symbols.collect();
    codes.sort();
    codes
}

struct Key;
impl PersistenceKeyProvider for Key {
    fn resolve(&self, _: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
        Ok(Arc::new(PersistenceKey::new(vec![0xab; 32])?))
    }
}
fn protector() -> IdentityProtector {
    IdentityProtector::preflight(Some("synthetic"), &Key, None).unwrap()
}
struct Fixed;
impl Clock for Fixed {
    fn now(&self) -> SystemTime {
        UNIX_EPOCH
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
struct Source(Value);
impl SchemaRepository for Source {
    fn load_raw(&self, _: &SchemaKey) -> Result<RawFlowSchema, SchemaLoadError> {
        Ok(serde_json::from_value(self.0.clone()).unwrap())
    }
}
/// One archive over the real historical service, born with the approved empty
/// January submission that proves its initial baseline (SIOC_CROSS_RUN.md).
struct Archive {
    schema: Value,
    dir: tempfile::TempDir,
    service: ValidationService,
    repo: InMemoryPersistenceRepository,
}
type Rows = BTreeMap<&'static str, Vec<Vec<u8>>>;
impl Archive {
    fn new(schema: &str) -> Self {
        let schema = json_file(schema);
        let registry = Arc::new(SchemaRegistry::new(
            Arc::new(Source(schema.clone())),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        ));
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join(DATA);
        fs::create_dir_all("target").unwrap();
        let archive = Self {
            schema,
            dir: tempfile::tempdir_in("target").unwrap(),
            service: ValidationService::with_clock(registry, Arc::new(Fixed)).with_reference_data(
                Arc::new(FileSystemReferenceDataPreparer::new(data).unwrap()),
                DatasetPreparationPolicy::Strict,
            ),
            repo: InMemoryPersistenceRepository::with_protection_audit(
                protector().audit().unwrap(),
            ),
        };
        let empty = archive.traces().into_iter().map(|t| (t, vec![])).collect();
        archive.approve("initial-baseline", 1, &empty);
        archive
    }
    fn traces(&self) -> Vec<&'static str> {
        let traces = self.schema["traces"].as_array().unwrap();
        let has = |id: &&str| traces.iter().any(|t| t["id"] == **id);
        TRACES.into_iter().filter(has).collect()
    }
    /// One record per trace, with the given fields changed.
    fn rows(&self, discharge: bool, changes: &Values) -> Rows {
        let row = |id| vec![record(&self.schema, id, discharge, changes)];
        let ids = self.traces().into_iter();
        ids.map(|id| (id, row(id))).collect()
    }
    fn run(
        &self,
        id: &str,
        month: i64,
        rows: &Rows,
    ) -> (HistoricalValidationOutcome<'_>, Vec<ValidationError>) {
        let traces = rows.iter().map(|(id, rows)| {
            let path = self.dir.path().join(id);
            fs::write(&path, rows.join(&b'\n')).unwrap();
            TraceValidationInput {
                trace_id: TraceId((*id).into()),
                source: InputSource::Path(path),
            }
        });
        let request = HistoricalValidationRequest {
            validation: ValidationRequest {
                schema_key: SchemaKey {
                    flow_id: FlowId("SIOC".into()),
                    version: SchemaVersion(self.schema["schema_version"].as_str().unwrap().into()),
                },
                scope: ValidationScope::Flow(FlowValidationInput {
                    traces: traces.collect(),
                }),
                mode: ValidationMode::Full,
                options: ValidationOptions {
                    record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                    newline_policy: NewlinePolicy::AutoLfOrCrlf,
                    max_errors: None,
                },
            },
            parameters: BTreeMap::from([
                ("organisation_namespace".into(), NamespaceValue::Integer(1)),
                ("reporting_year".into(), NamespaceValue::Integer(YEAR)),
                ("reporting_month".into(), NamespaceValue::Integer(month)),
            ]),
            submission_id: id.into(),
        };
        let mut sink = VecSink::default();
        let outcome = HistoricalValidationService::new(&self.service, &self.repo, &protector())
            .validate(
                request,
                &mut sink,
                &mut Audit,
                &mut |_| {},
                &CancellationToken::default(),
            )
            .unwrap();
        (outcome, sink.errors().to_vec())
    }
    fn approve(&self, id: &str, month: i64, rows: &Rows) {
        let (outcome, errors) = self.run(id, month, rows);
        assert!(errors.is_empty(), "{errors:#?}");
        let HistoricalValidationOutcome::Preview(mut preview) = outcome else {
            panic!("a clean submission must be offered for approval")
        };
        preview
            .approve_commit(&CancellationToken::default(), |_, _, _| Ok(()))
            .unwrap();
    }
}
fn summary(outcome: HistoricalValidationOutcome<'_>) -> ValidationSummary {
    match outcome {
        HistoricalValidationOutcome::Preview(p) => p.outcome().summary.clone(),
        HistoricalValidationOutcome::ValidationOnly(o) => o.summary,
    }
}

/// D-01: 1-3 are the operator's; 4.1 and 4.2 are formalized, not distributed.
#[test]
fn profilo_operativo_e_completo() {
    let (operational, complete) = (json_file(OPERATIONAL), json_file(COMPLETE));
    let source = json_file("docs/normative/sioc/2026-11/fields.json");
    let mut censiti = 0;
    for (id, count, length) in [
        ("1", 18, 206),
        ("2", 50, 271),
        ("3", 36, 135),
        ("4.1", 20, 394),
        ("4.2", 11, 67),
    ] {
        let printed = source.as_array().unwrap().iter();
        let printed: Vec<_> = printed.filter(|f| f["trace"] == id).collect();
        let fields = fields(&complete, id);
        assert_eq!((fields.len(), printed.len()), (count, count));
        let mut next = 0;
        for (field, printed) in fields.iter().zip(printed) {
            assert_eq!(field["id"], printed["id"]);
            assert_eq!(field["physical"]["start"], printed["start"]);
            assert_eq!(field["physical"]["length"], printed["length"]);
            assert_eq!(span(field).start, next, "{}", field["id"]);
            next = span(field).end;
        }
        assert_eq!(next, length);
        assert_eq!(trace(&complete, id)["record_length"], length);
        censiti += count;
    }
    assert_eq!(censiti, 135);
    assert_eq!(operational["traces"].as_array().unwrap().len(), 3);
    for id in ["1", "2", "3"] {
        assert_eq!(trace(&operational, id), trace(&complete, id));
    }
}

/// The history of the April profile, unchanged (D-02).
#[test]
fn storico_identico_ad_aprile() {
    let april = json_file("schemas/operational/SIOC/2026-04-20.cross-run-monthly.1/flow.json");
    let november = json_file(OPERATIONAL);
    for part in ["parameters", "persistence_policy"] {
        assert_eq!(november[part], april[part]);
    }
    for id in ["1", "2", "3"] {
        let (old, new) = (trace(&april, id), trace(&november, id));
        for part in ["record_key", "record_length", "identity"] {
            assert_eq!(new[part], old[part], "{id} {part}");
        }
    }
}

#[test]
fn casi_locali() {
    let (schema, plan) = (json_file(COMPLETE), compiled());
    for case in cases()["cases"].as_array().unwrap() {
        if case["full"] == true {
            continue;
        }
        let id = case["trace"].as_str().unwrap();
        let row = record(
            &schema,
            id,
            case["dimissione"] == true,
            &values(&case["set"]),
        );
        let errors = local(&plan, id, &row);
        assert_eq!(
            json!(codes(&errors)),
            case["expect"],
            "{}: {errors:#?}",
            case["id"]
        );
    }
}

#[test]
fn casi_fra_tracciati() {
    let (operational, complete) = (Archive::new(OPERATIONAL), Archive::new(COMPLETE));
    for case in cases()["cases"].as_array().unwrap() {
        if case["full"] != true {
            continue;
        }
        let archive = if case["completo"] == true {
            &complete
        } else {
            &operational
        };
        let rows = archive.rows(case["dimissione"] == true, &values(&case["set"]));
        let (outcome, errors) = archive.run("prova", 1, &rows);
        assert_eq!(
            json!(codes(&errors)),
            case["expect"],
            "{}: {errors:#?}",
            case["id"]
        );
        let controls = summary(outcome).full_validation.unwrap().controls;
        let unknown = controls.into_iter().filter(|c| c.unknown > 0);
        let mut unknown: Vec<_> = unknown.map(|c| c.rule_id).collect();
        unknown.sort();
        assert_eq!(json!(unknown), case["unknown"], "{}", case["id"]);
    }
}

#[test]
fn ogni_campo_obbligatorio_vuoto() {
    let (schema, plan) = (json_file(COMPLETE), compiled());
    for id in TRACES {
        for field in fields(&schema, id) {
            if field["presence"]["base"] != "required" {
                continue;
            }
            let mut row = record(&schema, id, false, &Values::new());
            row[span(field)].fill(b' ');
            let errors = local(&plan, id, &row);
            assert_eq!(codes(&errors), ["E_REQUIRED_FIELD"], "{}", field["id"]);
            assert_eq!(errors[0].field.as_ref().unwrap().id.0, field["id"]);
        }
    }
}

/// Every listed value is accepted; every other number of the same width is not.
#[test]
fn ogni_dominio_chiuso() {
    let (schema, plan) = (json_file(COMPLETE), compiled());
    let mut checked = 0;
    for id in TRACES {
        for field in fields(&schema, id) {
            let Some(allowed) = field["constraints"][0]["values"].as_array() else {
                continue;
            };
            checked += 1;
            let width = span(field).len();
            let listed: Vec<_> = allowed.iter().map(|v| v.as_str().unwrap()).collect();
            let numbers = (0..10usize.pow(width.min(3) as u32)).map(|n| format!("{n:0width$}"));
            let tries = numbers.chain(listed.iter().map(|v| (*v).to_owned()));
            let base = fillable(&schema, id, field);
            for value in tries {
                let mut row = base.clone();
                row[span(field)].copy_from_slice(value.as_bytes());
                let found = local(&plan, id, &row).iter().any(|e| {
                    e.code == ValidationCode::InvalidDomain
                        && e.field.as_ref().is_some_and(|f| field["id"] == *f.id.0)
                });
                let expected = !listed.contains(&value.as_str());
                assert_eq!(found, expected, "{} {value}", field["id"]);
            }
        }
    }
    assert!(checked > 50, "{checked}");
}

#[test]
fn ogni_campo_numerico_o_data() {
    let (schema, plan) = (json_file(COMPLETE), compiled());
    for id in TRACES {
        for field in fields(&schema, id) {
            let (bad, code) = match field["physical"]["type"].as_str().unwrap() {
                "numeric" => ("X", ValidationCode::InvalidType),
                "date" => ("31022027", ValidationCode::InvalidDate),
                _ => continue,
            };
            let mut row = fillable(&schema, id, field);
            let width = span(field).len();
            row[span(field)].copy_from_slice(&bad.repeat(width).as_bytes()[..width]);
            let errors = local(&plan, id, &row);
            let found = errors.iter().any(|e| {
                e.code == code && e.field.as_ref().is_some_and(|f| field["id"] == *f.id.0)
            });
            assert!(found, "{} {errors:#?}", field["id"]);
        }
    }
}

/// An undetermined local condition is a technical error that stops the whole
/// run, so no broken field may produce one (`local` unwraps).
#[test]
fn nessun_campo_errato_interrompe_la_validazione() {
    let (schema, plan) = (json_file(COMPLETE), compiled());
    for id in TRACES {
        for discharge in [false, true] {
            for field in fields(&schema, id) {
                for fill in *b" X09" {
                    let mut row = record(&schema, id, discharge, &Values::new());
                    row[span(field)].fill(fill);
                    local(&plan, id, &row);
                }
            }
        }
        for fill in *b" X09" {
            local(
                &plan,
                id,
                &vec![fill; record(&schema, id, false, &Values::new()).len()],
            );
        }
    }
}

#[test]
fn lunghezza_del_record() {
    let (schema, plan) = (json_file(COMPLETE), compiled());
    for id in TRACES {
        let row = record(&schema, id, false, &Values::new());
        let longer = [&row[..], b" "].concat();
        for wrong in [&row[1..], &longer[..]] {
            assert_eq!(codes(&local(&plan, id, wrong)), ["E_RECORD_LENGTH"]);
        }
    }
}

#[test]
fn ogni_coppia_di_diagnosi() {
    let (schema, plan) = (json_file(COMPLETE), compiled());
    let distinct = ["I50.9", "I10", "J18.9", "N39.0", "G30.9", "I69.351"];
    for first in 0..6 {
        for second in first + 1..6 {
            let mut changes = Values::new();
            for (n, code) in distinct.iter().enumerate() {
                let code = if n == second { distinct[first] } else { code };
                changes.insert(format!("2.{}", 32 + n), code.to_owned());
            }
            let errors = local(&plan, "2", &record(&schema, "2", false, &changes));
            assert_eq!(codes(&errors), ["E_SIOC_DUPLICATE_DIAGNOSIS"]);
            let expected = format!(
                "Il codice diagnosi {} ripete il codice diagnosi {}.",
                second + 1,
                first + 1
            );
            assert!(errors[0].message.contains(&expected));
        }
    }
}

/// Every field with a value for deceased patients, wrong in both directions:
/// the ordinary value on a death, the death value on an ordinary discharge.
#[test]
fn valori_del_decesso() {
    let archive = Archive::new(OPERATIONAL);
    let cases = cases();
    let (dead, base) = (
        values(&cases["decesso"]),
        values(&cases["base"]["3_dimissione"]),
    );
    let mut checked = 0;
    for (field, value) in dead.iter().filter(|(field, _)| field.starts_with("3.")) {
        checked += 1;
        let mut on_death = dead.clone();
        on_death.insert(field.clone(), base[field].clone());
        let otherwise = Values::from([(field.clone(), value.clone())]);
        // D-15: for 3.21 only the discharge mode counts, not the evaluation.
        let only = if field == "3.21" {
            "solo se il paziente è deceduto"
        } else {
            "solo nella dimissione per decesso"
        };
        for (changes, expected) in [
            (on_death, "Dimissione per decesso (2.7 = 8):"),
            (otherwise, only),
        ] {
            let (_, errors) = archive.run("prova", 1, &archive.rows(true, &changes));
            assert_eq!(codes(&errors), ["E_SIOC_DECEASED_VALUE"], "{field}");
            assert!(
                errors[0].message.contains(expected),
                "{}",
                errors[0].message
            );
            assert_eq!(&errors[0].field.as_ref().unwrap().id.0, field);
        }
    }
    assert_eq!(checked, 18);
}

/// Marked key fields, plus D-06: an evaluation number belongs to one record of
/// the company, even across admissions.
#[test]
fn chiavi() {
    let archive = Archive::new(OPERATIONAL);
    let duplicate = "E_DUPLICATE_RECORD_KEY";
    let row = |id, pairs: &[(&str, &str)]| record(&archive.schema, id, false, &set(pairs));
    for (id, expected) in [
        ("1", vec![duplicate]),
        ("2", vec![duplicate]),
        ("3", vec![duplicate, "E_SIOC_DUPLICATE_EVALUATION"]),
    ] {
        let mut rows = archive.rows(false, &Values::new());
        rows.get_mut(id).unwrap().push(row(id, &[]));
        assert_eq!(codes(&archive.run("prova", 1, &rows).1), expected, "{id}");
    }

    // A second admission of the same structure: only the evaluation number may clash.
    let two = |evaluation: &str, company: &str| {
        let mut rows = archive.rows(false, &Values::new());
        let other = "27000002";
        rows.get_mut("1")
            .unwrap()
            .push(row("1", &[("1.1", other), ("1.17", company)]));
        rows.get_mut("2")
            .unwrap()
            .push(row("2", &[("2.1", other), ("2.49", company)]));
        rows.get_mut("3").unwrap().push(row(
            "3",
            &[("3.1", other), ("3.2", evaluation), ("3.35", company)],
        ));
        codes(&archive.run("prova", 1, &rows).1)
    };
    assert_eq!(two("VAL0001", "050503"), ["E_SIOC_DUPLICATE_EVALUATION"]);
    assert!(two("VAL0009", "050503").is_empty());
    assert!(two("VAL0001", "050504").is_empty());
}

/// Admission and discharge evaluations of one episode, month after month: the
/// year grows, an approved record never changes and never disappears.
#[test]
fn storico_mensile_a_ricopertura() {
    let archive = Archive::new(OPERATIONAL);
    let mut rows = archive.rows(false, &Values::new());
    let discharge = record(&archive.schema, "3", true, &Values::new());
    rows.get_mut("3").unwrap().push(discharge);
    archive.approve("gennaio", 1, &rows);

    let next = set(&[
        ("1.1", "27000002"),
        ("2.1", "27000002"),
        ("3.1", "27000002"),
        ("3.2", "VAL0003"),
    ]);
    for (id, mut new) in archive.rows(false, &next) {
        rows.get_mut(id).unwrap().append(&mut new);
    }
    archive.approve("febbraio", 2, &rows);

    let mut changed = rows.clone();
    changed.get_mut("2").unwrap()[0] =
        record(&archive.schema, "2", false, &set(&[("2.32", "I10")]));
    let (outcome, errors) = archive.run("marzo", 3, &changed);
    // The changed record is no longer the parent of its two evaluations.
    let parent = "E_MISSING_PARENT_RECORD";
    assert_eq!(
        codes(&errors),
        ["E_HISTORICAL_KEY_CONTENT_MISMATCH", parent, parent]
    );
    assert!(matches!(
        outcome,
        HistoricalValidationOutcome::ValidationOnly(_)
    ));

    let mut omitted = rows.clone();
    omitted.get_mut("3").unwrap().pop();
    let (outcome, _) = archive.run("marzo", 3, &omitted);
    assert_eq!(
        summary(outcome).completeness(),
        ValidationCompleteness::Partial
    );
}
