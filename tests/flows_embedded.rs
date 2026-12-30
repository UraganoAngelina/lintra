//! M-FLUSSI-02: the operational CAD and SIOC profiles ship in the embedded
//! bundle, merge with an external bundle by flow and version (D-12), and run
//! LocalOnly through the historical producer path (D-07). Full for them stays
//! the historical engine's: the ordinary Full path keeps refusing them.
#![cfg(feature = "embedded-bundle")]
#[path = "support/cad83_records.rs"]
mod cad83;
use lintra::*;
use std::{fs, path::Path, sync::Arc};

const CAD: &str = "2024-06.runtime-candidate.1";
/// Candidate 1 plus the hospital companies: the layout of 2026 and earlier.
const CAD_2: &str = "2024-06.runtime-candidate.2";
/// ADI November 2026 (ICD-10), default by author decision of 2026-12-22.
const CAD_DEFAULT: &str = "2026-11.runtime-candidate.1";
const COT: &str = "2026-11.runtime-candidate.1";
const HOSPICE: &str = "2026-11.runtime-candidate.1";
const SIAR: &str = "2026-11-03.runtime-candidate.1";
const SIOC: &str = "2026-04-20.cross-run-monthly.1";
/// SIOC November 2026 (ICD-10, CIPI), default by author decision of 2026-12-23.
const SIOC_DEFAULT: &str = "2026-11.runtime-candidate.1";

fn key(flow: &str, version: &str) -> SchemaKey {
    SchemaKey {
        flow_id: FlowId(flow.into()),
        version: SchemaVersion(version.into()),
    }
}

fn service(source: &CatalogSource) -> ValidationService {
    ValidationService::new(Arc::new(SchemaRegistry::new(
        source.repository(),
        SchemaCompiler,
        RawResolvedEncoding::Utf8,
    )))
    .with_reference_data(source.references(), DatasetPreparationPolicy::Strict)
}

fn request(key: SchemaKey, trace: &str, input: &Path, mode: ValidationMode) -> ValidationRequest {
    let trace = TraceValidationInput {
        trace_id: TraceId(trace.into()),
        source: InputSource::Path(input.to_owned()),
    };
    ValidationRequest {
        schema_key: key,
        scope: match mode {
            ValidationMode::LocalOnly => ValidationScope::Trace(trace),
            ValidationMode::Full => ValidationScope::Flow(FlowValidationInput {
                traces: vec![trace],
            }),
        },
        mode,
        options: ValidationOptions {
            record_length_policy: RecordLengthPolicy::StrictSkipRecord,
            newline_policy: NewlinePolicy::AutoLfOrCrlf,
            max_errors: None,
        },
    }
}

fn local_only(
    catalog: &AnalysisBundle,
    key: SchemaKey,
    trace: &str,
    bytes: &[u8],
) -> (ValidationSummary, Vec<ValidationError>) {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input.dat");
    fs::write(&input, bytes).unwrap();
    let mut sink = VecSink::default();
    let outcome = service(catalog.source(&key).expect("key in catalog"))
        .validate(
            request(key, trace, &input, ValidationMode::LocalOnly),
            &mut sink,
            &mut |_| {},
            &CancellationToken::default(),
        )
        .expect("LocalOnly run");
    (outcome.summary, sink.errors().to_vec())
}

fn lines(records: &[Vec<u8>]) -> Vec<u8> {
    records
        .iter()
        .flat_map(|r| r.iter().copied().chain(*b"\n"))
        .collect()
}

#[test]
fn production_catalog_lists_every_flow_with_declared_trace_order() {
    let catalog = AnalysisBundle::builtin().unwrap();
    assert_eq!(
        catalog.traces(&key("CAD", CAD)),
        ["A", "B1", "B2", "C", "D"]
    );
    assert_eq!(catalog.traces(&key("SIOC", SIOC)), ["1", "2", "3"]);
    assert_eq!(catalog.traces(&key("SIAR", SIAR)), ["A", "B", "C"]);
    assert_eq!(catalog.traces(&key("COT", COT)), ["A", "B", "C"]);
    assert_eq!(catalog.traces(&key("HOSPICE", HOSPICE)), ["1", "2"]);
    for (flow, version) in [
        ("CAD", CAD),
        ("CAD", CAD_2),
        ("CAD", CAD_DEFAULT),
        ("COT", COT),
        ("HOSPICE", HOSPICE),
        ("SIAR", SIAR),
        ("SIOC", SIOC),
        ("SIOC", SIOC_DEFAULT),
    ] {
        let source = catalog.source(&key(flow, version));
        let audit = source.unwrap().audit();
        assert_eq!(audit.source(), "embedded");
        assert_eq!(
            audit.bundle_version(),
            Some("operational-embedded-2026-12-30.1")
        );
    }
    assert_eq!(catalog.default_version("CAD").as_deref(), Some(CAD_DEFAULT));
    assert_eq!(catalog.default_version("COT").as_deref(), Some(COT));
    assert_eq!(catalog.default_version("HOSPICE").as_deref(), Some(HOSPICE));
    assert_eq!(catalog.default_version("SIAR").as_deref(), Some(SIAR));
    assert_eq!(
        catalog.default_version("SIOC").as_deref(),
        Some(SIOC_DEFAULT)
    );
}

/// Release builds carry no development snapshot (M-FLUSSI-02 step 1).
#[cfg(not(feature = "synthetic-bundle"))]
#[test]
fn production_catalog_has_no_synthetic_flow() {
    let catalog = AnalysisBundle::builtin().unwrap();
    assert_eq!(catalog.flows(), ["CAD", "COT", "HOSPICE", "SIAR", "SIOC"]);
}

/// Each conforming synthetic record is valid in LocalOnly; history is not
/// read and the cross-record rules of the profile are counted as skipped, so
/// the run is never reported complete.
#[test]
fn local_only_runs_every_trace_from_the_embedded_bundle() {
    let catalog = AnalysisBundle::builtin().unwrap();
    for (trace, records) in cad83::rows("501", 2) {
        if records.is_empty() {
            continue;
        }
        let (summary, errors) = local_only(&catalog, key("CAD", CAD), &trace, &lines(&records));
        assert_eq!(errors, [], "CAD {trace}");
        assert_eq!(summary.records_processed, records.len() as u64);
        assert_eq!(summary.validation_mode, ValidationMode::LocalOnly);
        assert!(summary.full_validation.is_none());
    }
    for (flow, version, trace, records) in [
        ("COT", COT, "A", 1),
        ("COT", COT, "B", 1),
        ("COT", COT, "C", 2),
        ("HOSPICE", HOSPICE, "1", 1),
        ("HOSPICE", HOSPICE, "2", 1),
    ] {
        let fixture = format!("tests/fixtures/{flow}/{trace}/valid.dat");
        let bytes = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture)).unwrap();
        let (summary, errors) = local_only(&catalog, key(flow, version), trace, &bytes);
        assert_eq!(errors, [], "{flow} {trace}");
        assert_eq!(summary.records_processed, records);
    }
    let golden = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/cross-trace/sioc-referential/v1/valid");
    for trace in ["1", "2", "3"] {
        let bytes = fs::read(golden.join(format!("trace-{trace}.dat"))).unwrap();
        let (summary, errors) = local_only(&catalog, key("SIOC", SIOC), trace, &bytes);
        assert_eq!(errors, [], "SIOC {trace}");
        assert!(summary.records_processed > 0);
        let fixture = format!("tests/fixtures/SIOC/2026-11/{trace}/valid.dat");
        let bytes = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture)).unwrap();
        let (summary, errors) = local_only(&catalog, key("SIOC", SIOC_DEFAULT), trace, &bytes);
        assert_eq!(errors, [], "SIOC {trace}, November 2026");
        assert_eq!(summary.records_processed, 1);
    }
}

/// T-UR-077: the embedded CAD keeps the two T70 rules of position 60.
#[test]
fn local_only_applies_the_t70_position_60_rules_of_the_embedded_cad() {
    let catalog = AnalysisBundle::merge(None, None).unwrap();
    for (kind, sixty, valid) in [
        (b'1', b' ', true),
        (b'1', b'1', false),
        (b'2', b'1', true),
        (b'2', b'2', true),
        (b'2', b' ', false),
    ] {
        let (_, errors) = local_only(
            &catalog,
            key("CAD", CAD),
            "B1",
            &lines(&[cad83::evaluation_t70(kind, sixty)]),
        );
        let codes: Vec<_> = errors.iter().map(|e| e.code.as_symbol().unwrap()).collect();
        let expected: &[&str] = if valid { &[] } else { &["E_CROSS_FIELD"] };
        assert_eq!(codes, expected, "{} {:?}", kind as char, sixty as char);
    }
}

/// A broken record is still a normative rejection in LocalOnly.
#[test]
fn local_only_reports_a_record_length_violation_on_cad() {
    let catalog = AnalysisBundle::builtin().unwrap();
    let mut record = cad83::demographic("501");
    record.pop();
    let (summary, errors) = local_only(&catalog, key("CAD", CAD), "A", &lines(&[record]));
    assert_eq!(summary.invalid_records, 1);
    assert_eq!(errors.len(), 1);
}

/// Full on a historical profile is never answered by the ordinary engine,
/// so it can never come out VALID without its history.
#[test]
fn ordinary_full_still_refuses_historical_profiles() {
    let catalog = AnalysisBundle::builtin().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("a.dat");
    fs::write(&input, lines(&[cad83::demographic("501")])).unwrap();
    let key = key("CAD", CAD);
    let error = service(catalog.source(&key).unwrap())
        .validate(
            request(key, "A", &input, ValidationMode::Full),
            &mut VecSink::default(),
            &mut |_| {},
            &CancellationToken::default(),
        )
        .unwrap_err();
    assert!(
        error.to_string().contains("compilazione dello schema"),
        "{error}"
    );
}

fn external_with(schemas: &[(&str, &str, serde_json::Value)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("reference-data")).unwrap();
    for (flow, version, schema) in schemas {
        let path = dir.path().join("schemas").join(flow).join(version);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("flow.json"), serde_json::to_vec(schema).unwrap()).unwrap();
    }
    fs::create_dir_all(dir.path().join("schemas")).unwrap();
    dir
}

fn merged(dir: &Path) -> AnalysisBundle {
    AnalysisBundle::merge(
        Some((&dir.join("schemas"), &dir.join("reference-data"))),
        None,
    )
    .unwrap()
}

/// D-12: the external SIOC of the same version wins and the golden records
/// the embedded profile accepts are now rejected; CAD stays embedded; an
/// extra external flow (ZZTEST) appears; removing the override brings the
/// embedded SIOC back.
#[test]
fn external_same_version_wins_and_removal_restores_the_embedded_profile() {
    let sioc: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../bundles/embedded/schemas/SIOC/2026-04-20.cross-run-monthly.1/flow.json"
    ))
    .unwrap();
    let mut changed = sioc.clone();
    // Field 1.1 forbids only zeros in the embedded profile; the override also
    // forbids a leading `E`, which every golden trace-1 record has.
    changed["traces"][0]["fields"][0]["constraints"][0]["pattern"] =
        serde_json::json!("^(0+|E.*)$");
    let mut zztest = sioc.clone();
    zztest["flow_id"] = serde_json::json!("ZZTEST");
    zztest["schema_version"] = serde_json::json!("2026-12-15.test.1");
    let dir = external_with(&[
        ("SIOC", SIOC, changed),
        ("ZZTEST", "2026-12-15.test.1", zztest),
    ]);
    let golden = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/cross-trace/sioc-referential/v1/valid/trace-1.dat");
    let bytes = fs::read(golden).unwrap();
    let catalog = merged(dir.path());
    let source = catalog.source(&key("SIOC", SIOC)).unwrap();
    assert_eq!(source.audit().source(), "external");
    assert_eq!(
        catalog.source(&key("CAD", CAD)).unwrap().audit().source(),
        "embedded"
    );
    assert!(catalog.flows().contains(&"ZZTEST".to_owned()));
    let (summary, errors) = local_only(&catalog, key("SIOC", SIOC), "1", &bytes);
    assert!(!errors.is_empty());
    assert_eq!(summary.valid_records, 0);
    fs::remove_dir_all(dir.path().join("schemas/SIOC")).unwrap();
    let catalog = merged(dir.path());
    assert_eq!(
        catalog.source(&key("SIOC", SIOC)).unwrap().audit().source(),
        "embedded"
    );
    let (_, errors) = local_only(&catalog, key("SIOC", SIOC), "1", &bytes);
    assert_eq!(errors, []);
}

/// An invalid external source is an error, not a silent fallback.
#[test]
fn invalid_external_source_is_refused() {
    let dir = external_with(&[]);
    let bad = dir.path().join("schemas/CAD").join(CAD);
    fs::create_dir_all(&bad).unwrap();
    fs::write(bad.join("flow.json"), b"{ not json").unwrap();
    assert!(
        AnalysisBundle::merge(
            Some((
                &dir.path().join("schemas"),
                &dir.path().join("reference-data")
            )),
            None,
        )
        .is_err()
    );
}

/// R1.8: every trace of both flows, one valid record and one record per
/// error class, through LocalOnly on the embedded bundle. Each file must
/// produce exactly the diagnostics written by hand in
/// `tests/fixtures/<flow>/expected.json` (code, line, field, start, end),
/// and nothing else; a class the trace cannot express is N.A. there.
#[test]
fn fixtures_per_flow_and_trace_give_exactly_the_hand_written_diagnostics() {
    let catalog = AnalysisBundle::merge(None, None).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut checked = 0;
    for flow in ["CAD", "SIOC"] {
        let expected: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join(flow).join("expected.json")).unwrap())
                .unwrap();
        let version = expected["version"].as_str().unwrap();
        for (trace, cases) in expected["cases"].as_object().unwrap() {
            for (case, wanted) in cases.as_object().unwrap() {
                let bytes =
                    fs::read(root.join(flow).join(trace).join(format!("{case}.dat"))).unwrap();
                let (summary, errors) = local_only(&catalog, key(flow, version), trace, &bytes);
                let got: Vec<serde_json::Value> = errors
                    .iter()
                    .map(|e| {
                        serde_json::json!({"code": e.code.as_symbol().unwrap(), "line": e.line_number,
                            "field": e.field.as_ref().map(|f| f.id.0.clone()),
                            "start": e.field.as_ref().map(|f| f.start_one_based),
                            "end": e.field.as_ref().map(|f| f.end_one_based_inclusive)})
                    })
                    .collect();
                assert_eq!(
                    &serde_json::Value::Array(got),
                    wanted,
                    "{flow} {trace} {case}"
                );
                assert_eq!(summary.records_processed, 1, "{flow} {trace} {case}");
                checked += 1;
            }
        }
    }
    // 5 CAD traces x 5 cases, 3 SIOC traces x 5 cases (no SIOC date field), and
    // the lookups of CAD B1 and D (T-UR-146), the only traces that have one.
    assert_eq!(checked, 42);
}

/// R1.10: an empty file, CRLF and LF, a file of the other flow and accented
/// UTF-8 bytes end as diagnostics or a correct outcome, never a panic.
#[test]
fn robustness_of_localonly_on_both_flows() {
    let catalog = AnalysisBundle::merge(None, None).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let cad_a = fs::read(root.join("CAD/A/valid.dat")).unwrap();
    let sioc_1 = fs::read(root.join("SIOC/1/valid.dat")).unwrap();
    // Empty file: no record, no diagnostic.
    let (summary, errors) = local_only(&catalog, key("CAD", CAD), "A", b"");
    assert_eq!((summary.records_processed, errors.len()), (0, 0));
    // CRLF and LF give the same result for the same record.
    let crlf = [&cad_a[..cad_a.len() - 1], b"\r\n"].concat();
    for bytes in [&cad_a, &crlf] {
        let (summary, errors) = local_only(&catalog, key("CAD", CAD), "A", bytes);
        assert_eq!((summary.records_processed, errors.len()), (1, 0));
    }
    // A SIOC record validated as CAD A: 206 bytes against 218.
    let (_, errors) = local_only(&catalog, key("CAD", CAD), "A", &sioc_1);
    let codes: Vec<_> = errors.iter().map(|e| e.code.as_symbol().unwrap()).collect();
    assert_eq!(codes, ["E_RECORD_LENGTH"]);
    // T-UR-145, the direction R1.10 names: a CAD A record validated as SIOC 1,
    // 218 bytes against 206. One diagnostic of the record, no field is read.
    let (summary, errors) = local_only(&catalog, key("SIOC", SIOC), "1", &cad_a);
    let found: Vec<_> = errors
        .iter()
        .map(|e| {
            (
                e.code.as_symbol().unwrap(),
                e.line_number,
                e.field.is_none(),
            )
        })
        .collect();
    assert_eq!(found, [("E_RECORD_LENGTH", 1, true)]);
    assert_eq!((summary.records_processed, summary.invalid_records), (1, 1));
    // Accented UTF-8 in a free-text field: two bytes for one letter, so the
    // record is one byte too long; then the same letter in place of two
    // spaces keeps the length and is accepted as text.
    let mut accented = cad_a.clone();
    accented.splice(3..4, "È".bytes());
    let (_, errors) = local_only(&catalog, key("CAD", CAD), "A", &accented);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code.as_symbol().unwrap(), "E_RECORD_LENGTH");
    let mut name = cad_a.clone();
    name[24..26].copy_from_slice("È".as_bytes()); // 1.4, optional free text
    let (summary, errors) = local_only(&catalog, key("CAD", CAD), "A", &name);
    assert_eq!(
        (summary.records_processed, errors.len()),
        (1, 0),
        "{errors:?}"
    );
}

/// T-UR-026: a schema the external manifest declares and does not hold makes
/// the external source unusable; the embedded one never answers for it. A key
/// outside the manifest stays with the embedded snapshot.
#[test]
fn a_declared_but_missing_external_schema_never_falls_back() {
    let file = format!("schemas/SIOC/{SIOC}/flow.json");
    let sioc =
        include_bytes!("../bundles/embedded/schemas/SIOC/2026-04-20.cross-run-monthly.1/flow.json");
    let dir = external_with(&[("SIOC", SIOC, serde_json::from_slice(sioc).unwrap())]);
    fs::write(dir.path().join(&file), sioc).unwrap();
    let embedded: serde_json::Value =
        serde_json::from_slice(include_bytes!("../bundles/embedded/MANIFEST.json")).unwrap();
    let declare = |files: serde_json::Value| {
        let mut manifest = embedded.clone();
        manifest["files"] = files;
        fs::write(dir.path().join("MANIFEST.json"), manifest.to_string()).unwrap();
    };
    // A missing reference file stays with the policy of its preparer.
    let reference = "reference-data/data/icd9-membership.json";
    declare(serde_json::json!({
        file.as_str(): embedded["files"][&file],
        reference: embedded["files"][reference],
    }));
    let catalog = merged(dir.path());
    let source = |flow, version| {
        let source = catalog.source(&key(flow, version)).unwrap();
        source.audit().source().to_owned()
    };
    assert_eq!(source("SIOC", SIOC), "external");
    assert_eq!(source("CAD", CAD), "embedded");
    fs::remove_file(dir.path().join(&file)).unwrap();
    let roots = (
        dir.path().join("schemas"),
        dir.path().join("reference-data"),
    );
    let error = AnalysisBundle::merge(Some((&roots.0, &roots.1)), None)
        .err()
        .unwrap();
    assert!(error.to_string().contains(&file), "{error}");
    // No declaration, no file: the embedded profile answers.
    declare(serde_json::json!({ reference: embedded["files"][reference] }));
    assert_eq!(
        merged(dir.path())
            .source(&key("SIOC", SIOC))
            .unwrap()
            .audit()
            .source(),
        "embedded"
    );
}

/// One ICD-10-IM edition for SIAR, CAD/ADI, SIOC, HOSPICE and COT: the revised text, which
/// corrects Z58.3x into Z85.3x (SIOC D-10).
#[test]
fn icd10_is_the_revised_text_for_every_flow() {
    let files = EmbeddedBundle::builtin().unwrap();
    let table = files.file("reference-data/data/icd10-membership.json");
    let table = std::str::from_utf8(table.unwrap()).unwrap();
    let hex = |code: &str| code.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    for last in ["0", "1", "9"] {
        assert!(table.contains(&hex(&format!("Z85.3{last}"))));
        assert!(!table.contains(&hex(&format!("Z58.3{last}"))));
    }
}
