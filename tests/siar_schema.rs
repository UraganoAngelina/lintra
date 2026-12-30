//! SIAR candidate schema: synthetic records only, real compiler and services.
//! Expected codes in cases.json come from the source document, not the engine.
use lintra::*;
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path, sync::Arc};

const SCHEMA: &str =
    include_str!("../schemas/operational/SIAR/2026-11-03.runtime-candidate.1/flow.json");
const KEY: &str = "public-siar-fixture";
const CASES: &str = include_str!("fixtures/SIAR/cases.json");

type Values = BTreeMap<String, String>;

fn raw() -> Value {
    serde_json::from_str(SCHEMA).unwrap()
}
fn cases() -> Value {
    serde_json::from_str(CASES).unwrap()
}
/// Local checks only: history and ICD-10 lookups need the service, used below.
fn compiled() -> CompiledFlowSchema {
    let mut schema = raw();
    schema["reference_data"] = serde_json::json!([]);
    for trace in schema["traces"].as_array_mut().unwrap() {
        let rules = trace["rules"].as_array_mut().unwrap();
        rules.retain(|r| !r["id"].as_str().unwrap().contains("-ICD10-"));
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
fn fields(schema: &Value, id: &str) -> Vec<Value> {
    trace(schema, id)["fields"].as_array().unwrap().clone()
}
fn values(value: &Value) -> Values {
    serde_json::from_value(value.clone()).unwrap()
}
fn base(id: &str, changes: &Values) -> Values {
    let mut all = values(&cases()["base"][id]);
    all.extend(changes.clone());
    all
}
fn span(field: &Value) -> std::ops::Range<usize> {
    let at = |key: &str| field["physical"][key].as_u64().unwrap() as usize;
    at("start") - 1..at("start") - 1 + at("length")
}
/// Left-aligned bytes, blanks elsewhere: numeric values must bring their zeros.
fn record(schema: &Value, id: &str, values: &Values) -> Vec<u8> {
    let mut row = vec![b' '; trace(schema, id)["record_length"].as_u64().unwrap() as usize];
    let fields = fields(schema, id);
    for (field, value) in values {
        let span = span(fields.iter().find(|f| f["id"] == **field).unwrap());
        assert!(value.len() <= span.len(), "{field}");
        row[span.start..span.start + value.len()].copy_from_slice(value.as_bytes());
    }
    row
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
    RecordValidator::new(schema, &trace_id)
        .unwrap()
        .validate_local(
            RawRecord {
                line_number: 1,
                bytes,
            },
            &mut sink,
            &mut summary,
        )
        .unwrap();
    sink.errors().to_vec()
}
fn codes(errors: &[ValidationError]) -> Vec<String> {
    let mut codes: Vec<_> = errors
        .iter()
        .map(|e| e.code.as_symbol().unwrap().to_owned())
        .collect();
    codes.sort();
    codes
}
fn expected(case: &Value) -> Vec<String> {
    let mut codes: Vec<String> = serde_json::from_value(case["expect"].clone()).unwrap();
    codes.sort();
    codes
}
/// The base record of a trace with some fields changed.
fn variant(schema: &Value, id: &str, set: &[(&str, &str)]) -> Vec<u8> {
    let set = set
        .iter()
        .map(|(k, v)| ((*k).into(), (*v).into()))
        .collect();
    record(schema, id, &base(id, &set))
}
struct Keys;
impl PersistenceKeyProvider for Keys {
    fn resolve(&self, id: &str) -> Result<Arc<PersistenceKey>, ProtectionError> {
        assert_eq!(id, KEY);
        Ok(Arc::new(PersistenceKey::new(vec![0xaa; 32])?))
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
type Rows<'a> = &'a [(&'a str, Vec<Vec<u8>>)];
/// Real quarterly pipeline over one archive: validate, review, approve.
struct Archive {
    dir: tempfile::TempDir,
    repo: SQLitePersistenceAdapter,
    schemas: std::path::PathBuf,
    errors: std::cell::RefCell<Vec<ValidationError>>,
}
type Run<'a> = Result<
    (
        HistoricalValidationOutcome<'a>,
        Vec<String>,
        Vec<HistoricalDiff>,
    ),
    HistoricalValidationError,
>;
impl Archive {
    fn new() -> Self {
        Self::with_schemas(Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas/operational"))
    }
    fn with_schemas(schemas: std::path::PathBuf) -> Self {
        let dir = tempfile::tempdir_in("target").unwrap();
        let path = dir.path().join("archive");
        let repo = SQLitePersistenceAdapter::create(&path, Some(KEY), &Keys).unwrap();
        Self {
            dir,
            repo,
            schemas,
            errors: Default::default(),
        }
    }
    fn run(&self, unit: &str, quarter: i64, rows: Rows, absent: &[&str]) -> Run<'_> {
        let version = SchemaVersion(raw()["schema_version"].as_str().unwrap().into());
        let references = self.schemas.join("SIAR").join(&version.0);
        let service = ValidationService::new(Arc::new(SchemaRegistry::new(
            Arc::new(FileSystemSchemaRepository::new(self.schemas.clone()).unwrap()),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        )))
        .with_reference_data(
            Arc::new(FileSystemReferenceDataPreparer::new(references).unwrap()),
            DatasetPreparationPolicy::Strict,
        );
        let traces = rows
            .iter()
            .map(|(id, rows)| {
                let path = self.dir.path().join(id);
                fs::write(&path, rows.join(&b'\n')).unwrap();
                TraceValidationInput {
                    trace_id: TraceId((*id).into()),
                    source: InputSource::Path(path),
                }
            })
            .collect();
        let consent = (!absent.is_empty()).then(|| {
            let absent = absent.iter().map(|id| TraceId((*id).into())).collect();
            MissingTraceProceedConsent::new(absent, std::time::SystemTime::now().into()).unwrap()
        });
        let request = HistoricalSnapshotValidationRequest {
            validation: HistoricalValidationRequest {
                validation: ValidationRequest {
                    schema_key: SchemaKey {
                        flow_id: FlowId("SIAR".into()),
                        version,
                    },
                    scope: ValidationScope::Flow(FlowValidationInput { traces }),
                    mode: ValidationMode::Full,
                    options: ValidationOptions {
                        record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                        newline_policy: NewlinePolicy::AutoLfOrCrlf,
                        max_errors: None,
                    },
                },
                parameters: BTreeMap::from([
                    ("sending_ulss".into(), NamespaceValue::String(unit.into())),
                    ("year".into(), NamespaceValue::Integer(2027)),
                    ("quarter".into(), NamespaceValue::Integer(quarter)),
                ]),
                submission_id: format!("{unit}-2027-T{quarter}"),
            },
            proceed_consent: consent,
            origins: Vec::new(),
        };
        let protector = IdentityProtector::preflight(Some(KEY), &Keys, None).unwrap();
        let (mut sink, mut audit) = (VecSink::default(), Audit::default());
        let outcome = HistoricalValidationService::new(&service, &self.repo, &protector)
            .validate_snapshot(
                request,
                &mut sink,
                &mut audit,
                &mut |_| {},
                &CancellationToken::default(),
            )?;
        self.errors.replace(sink.errors().to_vec());
        Ok((outcome, codes(sink.errors()), audit.0))
    }
    fn approve(&self, quarter: i64, rows: Rows) -> Vec<HistoricalDiff> {
        let (outcome, codes, diffs) = self.run("503", quarter, rows, &[]).unwrap();
        assert!(codes.is_empty(), "{codes:?}");
        let HistoricalValidationOutcome::Preview(mut preview) = outcome else {
            panic!("a clean submission must be offered for approval")
        };
        let review = preview.review();
        preview
            .approve_reviewed(&review, &CancellationToken::default(), |_, _, _| Ok(()))
            .unwrap();
        diffs
    }
    fn generation(&self) -> Option<SnapshotRevision> {
        let unit = NamespaceValue::String("503".into());
        let namespace = PersistenceNamespace::new(vec![("sending_ulss".into(), unit)]).unwrap();
        self.repo.current_generation(&namespace).unwrap()
    }
}
fn summary(outcome: HistoricalValidationOutcome) -> ValidationSummary {
    match outcome {
        HistoricalValidationOutcome::Preview(p) => p.outcome().summary.clone(),
        HistoricalValidationOutcome::ValidationOnly(o) => o.summary,
    }
}
fn full(_: &Value, rows: Rows) -> (ValidationSummary, Vec<String>) {
    let archive = Archive::new();
    let (outcome, codes, _) = archive.run("503", 1, rows, &[]).unwrap();
    (summary(outcome), codes)
}

#[test]
fn tracciato_censito_per_intero() {
    let schema = raw();
    for (id, count, length) in [("A", 77, 257), ("B", 46, 189), ("C", 17, 94)] {
        let fields = fields(&schema, id);
        assert_eq!(fields.len(), count);
        let mut next = 0;
        for field in &fields {
            assert_eq!(span(field).start, next, "{id} {}", field["id"]);
            next = span(field).end;
        }
        assert_eq!(next, length);
        assert_eq!(trace(&schema, id)["record_length"], length);
    }
    // D-04: two bytes at 157, everything after moves by one, nothing before.
    for field in fields(&schema, "A") {
        let source = field["regulatory_metadata"]["source_start"]
            .as_u64()
            .unwrap() as usize;
        assert_eq!(span(&field).start + 1, source + usize::from(source > 157));
    }
}

#[test]
fn casi_locali() {
    let (schema, plan) = (raw(), compiled());
    for case in cases()["cases"].as_array().unwrap() {
        if case.get("full").is_some() {
            continue;
        }
        let id = case["trace"].as_str().unwrap();
        let row = record(&schema, id, &base(id, &values(&case["set"])));
        let errors = local(&plan, id, &row);
        assert_eq!(
            codes(&errors),
            expected(case),
            "{}: {errors:#?}",
            case["id"]
        );
    }
}

#[test]
fn ogni_campo_obbligatorio_vuoto() {
    let (schema, plan) = (raw(), compiled());
    for id in ["A", "B", "C"] {
        for field in fields(&schema, id) {
            if field["presence"]["base"] != "required" {
                continue;
            }
            let mut row = record(&schema, id, &base(id, &Values::new()));
            row[span(&field)].fill(b' ');
            let errors = local(&plan, id, &row);
            assert_eq!(codes(&errors), ["E_REQUIRED_FIELD"], "{}", field["id"]);
            assert_eq!(errors[0].field.as_ref().unwrap().id.0, field["id"]);
        }
    }
}

#[test]
fn ogni_dominio_chiuso() {
    let (schema, plan) = (raw(), compiled());
    let mut checked = 0;
    for id in ["A", "B", "C"] {
        for field in fields(&schema, id) {
            let Some(allowed) = field["constraints"][0]["values"].as_array() else {
                continue;
            };
            checked += 1;
            let width = span(&field).len();
            let outside = |value: &String| !allowed.iter().any(|v| v == value.as_str());
            let mut tries: Vec<_> = allowed
                .iter()
                .map(|v| (v.as_str().unwrap().to_owned(), false))
                .collect();
            let wrong = (0..10usize.pow(width as u32)).map(|n| format!("{n:0width$}"));
            tries.extend(wrong.filter(outside).map(|v| (v, true)));
            assert!(tries.iter().any(|(_, wrong)| *wrong), "{}", field["id"]);
            for (value, wrong) in tries.iter().take(200) {
                let mut row = record(&schema, id, &base(id, &Values::new()));
                row[span(&field)].copy_from_slice(value.as_bytes());
                let found = local(&plan, id, &row).iter().any(|e| {
                    e.code == ValidationCode::InvalidDomain
                        && e.field.as_ref().is_some_and(|f| field["id"] == *f.id.0)
                });
                assert_eq!(found, *wrong, "{} {value}", field["id"]);
            }
        }
    }
    assert!(checked > 40);
}

#[test]
fn ogni_campo_numerico_o_data() {
    let (schema, plan) = (raw(), compiled());
    for id in ["A", "B", "C"] {
        for field in fields(&schema, id) {
            let (bad, code) = match field["physical"]["type"].as_str().unwrap() {
                "numeric" => ("X", ValidationCode::InvalidType),
                "date" => ("31022027", ValidationCode::InvalidDate),
                _ => continue,
            };
            let mut row = record(&schema, id, &base(id, &Values::new()));
            row[span(&field)]
                .copy_from_slice(&bad.as_bytes().repeat(span(&field).len())[..span(&field).len()]);
            let errors = local(&plan, id, &row);
            let found = errors.iter().any(|e| {
                e.code == code && e.field.as_ref().is_some_and(|f| field["id"] == *f.id.0)
            });
            assert!(found, "{} {errors:#?}", field["id"]);
        }
    }
}

/// An undetermined local condition is a technical error that stops the whole
/// run, so no single broken field may produce one (`local` unwraps).
#[test]
fn nessun_campo_errato_interrompe_la_validazione() {
    let (schema, plan) = (raw(), compiled());
    for id in ["A", "B", "C"] {
        for field in fields(&schema, id) {
            for fill in *b" X09" {
                let mut row = record(&schema, id, &base(id, &Values::new()));
                row[span(&field)].fill(fill);
                local(&plan, id, &row);
            }
        }
        for fill in *b" X09" {
            let row = vec![fill; trace(&schema, id)["record_length"].as_u64().unwrap() as usize];
            local(&plan, id, &row);
        }
    }
}

#[test]
fn lunghezza_del_record() {
    let (schema, plan) = (raw(), compiled());
    for id in ["A", "B", "C"] {
        let mut row = record(&schema, id, &base(id, &Values::new()));
        row.pop();
        // For A this is the 256-byte layout printed in the PDF (D-04).
        assert_eq!(codes(&local(&plan, id, &row)), ["E_RECORD_LENGTH"]);
    }
}

#[test]
fn casi_fra_tracciati() {
    let schema = raw();
    for case in cases()["cases"].as_array().unwrap() {
        let Some(a) = case.get("full") else { continue };
        let rows = [
            ("A", vec![record(&schema, "A", &base("A", &values(a)))]),
            (
                "B",
                vec![record(&schema, "B", &base("B", &values(&case["set"])))],
            ),
            ("C", vec![record(&schema, "C", &base("C", &Values::new()))]),
        ];
        let (summary, codes) = full(&schema, &rows);
        assert_eq!(codes, expected(case), "{}", case["id"]);
        let mut unknown: Vec<_> = summary
            .full_validation
            .unwrap()
            .controls
            .into_iter()
            .filter(|c| c.unknown > 0)
            .map(|c| c.rule_id)
            .collect();
        unknown.sort();
        assert_eq!(
            serde_json::json!(unknown),
            case["unknown"],
            "{}",
            case["id"]
        );
    }
}

/// Keys decided in D-02.
#[test]
fn chiavi() {
    let schema = raw();
    let row = |id: &str, set: &[(&str, &str)]| variant(&schema, id, set);
    let run = |a: Vec<Vec<u8>>, b: Vec<Vec<u8>>, c: Vec<Vec<u8>>| {
        full(&schema, &[("A", a), ("B", b), ("C", c)])
    };
    let one = |id: &str| vec![row(id, &[])];
    let duplicate = ["E_DUPLICATE_RECORD_KEY"];
    let event = "000000000002";

    // Another patient and event, same unit and opening day: two valid records.
    let other = || row("A", &[("1.35", "ANOTHERPATIENT00"), ("1.68", event)]);
    let both = || vec![row("A", &[]), other()];
    let (_, codes) = run(both(), one("B"), one("C"));
    assert!(codes.is_empty(), "{codes:?}");
    let (_, codes) = run(vec![row("A", &[]), other(), other()], one("B"), one("C"));
    assert_eq!(codes, [duplicate[0], "E_SIAR_DUPLICATE_EVENT"]);
    let (_, codes) = run(one("A"), one("B"), vec![row("C", &[]), row("C", &[])]);
    assert_eq!(codes, duplicate);

    // B: the event separates two records, the record progressive does not.
    let next = row("B", &[("2.38", event), ("2.39", event)]);
    let (_, codes) = run(both(), vec![row("B", &[]), next], one("C"));
    assert!(codes.is_empty(), "{codes:?}");
    let next = row("B", &[("2.39", event)]);
    let (_, codes) = run(one("A"), vec![row("B", &[]), next], one("C"));
    assert_eq!(codes, duplicate);

    // The optional end of treatment is not in the key: blanks are still checked.
    let blank = row("B", &[("2.6", "")]);
    let (summary, codes) = run(one("A"), vec![blank.clone(), blank], one("C"));
    assert_eq!(codes, [duplicate[0], "E_SIAR_DUPLICATE_PROGRESSIVE"]);
    assert_eq!(summary.completeness(), ValidationCompleteness::Complete);
}

/// D-18: one event per A record and one progressive per B record, on the line
/// that repeats them, in a complete submission and in a single file.
#[test]
fn univocita_di_evento_e_progressivo() {
    let (schema, plan) = (raw(), compiled());
    // Neither pair repeats the record key: another unit, another date.
    let other_patient = [("1.35", "ANOTHERPATIENT00"), ("1.6", "999999")];
    let a = vec![
        variant(&schema, "A", &[]),
        variant(&schema, "A", &other_patient),
    ];
    let b = vec![
        variant(&schema, "B", &[]),
        variant(&schema, "B", &[("2.10", "15022027")]),
    ];
    for (id, field, code, rows) in [
        ("A", "1.68", "E_SIAR_DUPLICATE_EVENT", a),
        ("B", "2.39", "E_SIAR_DUPLICATE_PROGRESSIVE", b),
    ] {
        let mut files = ["A", "B", "C"].map(|t| (t, vec![variant(&schema, t, &[])]));
        files.iter_mut().find(|(t, _)| *t == id).unwrap().1 = rows.clone();
        let (summary, codes) = full(&schema, &files);
        assert_eq!(codes, [code]);
        assert_eq!((summary.valid_records, summary.invalid_records), (3, 1));

        let trace = TraceId(id.into());
        let scope = ScopeSummary::Trace {
            trace_id: trace.clone(),
        };
        let mut summary = ValidationSummaryBuilder::new(plan.key().clone(), scope);
        let mut sink = VecSink::default();
        validate_reader(
            rows.join(&b'\n').as_slice(),
            &plan,
            &trace,
            NewlinePolicy::AutoLfOrCrlf,
            &mut sink,
            &mut summary,
            &mut TraceControl {
                is_cancelled: &|| false,
                on_event: &mut |_| {},
            },
        )
        .unwrap();
        assert_eq!(self::codes(sink.errors()), [code]);
        let error = &sink.errors()[0];
        assert_eq!(error.line_number, 2);
        assert_eq!(error.field.as_ref().unwrap().id.0, field);
        assert!(error.message.ends_with("alla riga 1."), "{}", error.message);
    }
}

/// D-15: the CAD cycle on SIAR. Cumulative quarters, explicit approval, an
/// absent record annulled, a progressive bound to its event for good.
#[test]
fn storico_trimestrale_con_approvazione() {
    let schema = raw();
    let event = "000000000002";
    let a = |set: &[(&str, &str)]| variant(&schema, "A", set);
    let b = |set: &[(&str, &str)]| variant(&schema, "B", set);
    let c = || vec![variant(&schema, "C", &[])];
    let second_a = || a(&[("1.35", "ANOTHERPATIENT00"), ("1.68", event)]);
    let second_b = || b(&[("2.38", event), ("2.39", event)]);

    let archive = Archive::new();
    assert_eq!(archive.generation(), None);
    let first = [("A", vec![a(&[])]), ("B", vec![b(&[])]), ("C", c())];
    archive.approve(1, &first);
    assert_eq!(archive.generation(), Some(SnapshotRevision::new(1)));
    let both = [
        ("A", vec![a(&[]), second_a()]),
        ("B", vec![b(&[]), second_b()]),
        ("C", c()),
    ];
    archive.approve(2, &both);
    assert_eq!(archive.generation(), Some(SnapshotRevision::new(2)));

    // The first event leaves the third submission: annulled, not forgotten.
    let only_second = [("A", vec![second_a()]), ("B", vec![second_b()]), ("C", c())];
    let diffs = archive.approve(3, &only_second);
    let removed: Vec<_> = diffs
        .iter()
        .filter(|d| d.change() == HistoricalChange::Removed)
        .map(|d| d.identity().trace_id().0.as_str())
        .collect();
    assert_eq!(removed, ["B"]);
    assert_eq!(archive.generation(), Some(SnapshotRevision::new(3)));

    // Its progressive cannot move to another event, even after the annulment.
    let stolen = [
        ("A", vec![second_a()]),
        ("B", vec![b(&[("2.38", event)])]),
        ("C", c()),
    ];
    let (outcome, found, _) = archive.run("503", 4, &stolen, &[]).unwrap();
    assert_eq!(found, ["E_SIAR_HISTORICAL_PROGRESSIVE_REUSE"]);
    assert!(matches!(
        outcome,
        HistoricalValidationOutcome::ValidationOnly(_)
    ));
    let errors = archive.errors.take();
    assert_eq!(
        (errors[0].trace_id.0.as_str(), errors[0].line_number),
        ("B", 1)
    );
    assert_eq!(archive.generation(), Some(SnapshotRevision::new(3)));

    // A missing file needs consent. C feeds no rule, so the rest can still be
    // approved; B needs A, so without A the run is refused even with consent.
    let without_c = [("A", vec![a(&[])]), ("B", vec![b(&[])])];
    assert!(archive.run("503", 4, &without_c, &[]).is_err());
    let (outcome, codes, _) = archive.run("503", 4, &without_c, &["C"]).unwrap();
    assert!(codes.is_empty());
    assert!(matches!(outcome, HistoricalValidationOutcome::Preview(_)));
    let without_a = [("B", vec![b(&[])]), ("C", c())];
    assert!(archive.run("503", 4, &without_a, &["A"]).is_err());

    // Records of another company do not enter this company's archive.
    let (_, codes, _) = archive.run("901", 1, &first, &[]).unwrap();
    assert!(!codes.is_empty() && codes.iter().all(|c| c == "E_NAMESPACE_VALUE_MISMATCH"));
}

/// Il messaggio nomina la condizione anche quando dipende da un valore calcolato.
#[test]
fn il_messaggio_spiega_il_passaggio_a_icd10() {
    let (schema, plan) = (raw(), compiled());
    let why = "perché 1.7 (Data apertura PIC, caratteri 5-8) è maggiore o uguale a \"2027\"";
    for (field, value, text) in [
        ("1.76", "", format!("Obbligatorio {why}")),
        ("1.11", "43820", format!("Vietato {why}")),
    ] {
        let errors = local(&plan, "A", &variant(&schema, "A", &[(field, value)]));
        let [error] = &errors[..] else {
            panic!("{errors:#?}")
        };
        assert!(error.message.contains(&text), "{}", error.message);
    }
}
