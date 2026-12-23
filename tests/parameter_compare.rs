//! `derived_compare` with a run parameter: real compiler and two-pass engine.
use lintra::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs};

#[path = "support/full_schema.rs"]
mod full_schema;

/// Trace S alone, no join: its DATA field is compared with the parameters.
fn schema() -> Value {
    let mut raw = full_schema::raw();
    raw["schema_format_version"] = json!(3);
    raw["required_capabilities"] = json!([
        "local.v1",
        "expressions.v1",
        "derived.substring.v1",
        "parameters.compare.v1"
    ]);
    raw["parameters"] = json!([
        {"id":"month","type":"integer","min":1,"max":12},
        {"id":"unit","type":"string","allowed_values":["A"]}
    ]);
    let source = &mut raw["traces"][0];
    source["joins"] = json!([]);
    source["derived_values"] = json!({"PART":{"kind":"substring","source_ref":{"field":"DATA"},"target":"raw","start":1,"length":2}});
    source["rules"] = json!([{"id":"MONTH","when":{"const":true},"error_code":"E_LATE","message_template":"Mese oltre l’invio.",
        "assertions":[{"kind":"derived_compare","derived_value":"PART","operator":"<=","value":{"parameter":"month"}}]}]);
    raw
}
fn compile(value: Value) -> Result<CompiledFlowSchema, SchemaCompilationError> {
    let mut raw: RawFlowSchema = serde_json::from_value(value).unwrap();
    raw.encoding.resolved = Some(RawResolvedEncoding::Utf8);
    SchemaCompiler.compile(raw)
}
fn month(value: &str) -> BTreeMap<String, JoinParameterValue> {
    let value = JoinParameterValue::Integer(value.parse().unwrap());
    BTreeMap::from([("month".into(), value)])
}
/// Errors as (code, line, field) and the number of undetermined controls.
fn run(rows: &[u8], parameters: &BTreeMap<String, JoinParameterValue>) -> (Vec<String>, u64) {
    run_schema(schema(), rows, parameters)
}
fn run_schema(
    schema: Value,
    rows: &[u8],
    parameters: &BTreeMap<String, JoinParameterValue>,
) -> (Vec<String>, u64) {
    let schema = compile(schema).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let paths = [dir.path().join("S"), dir.path().join("T")];
    fs::write(&paths[0], rows).unwrap();
    fs::write(&paths[1], b"").unwrap();
    let traces = schema.traces().iter().zip(&paths);
    let inputs: Vec<_> = traces
        .map(|(trace, path)| FlowTraceInput {
            trace_id: trace.id(),
            path,
        })
        .collect();
    let mut sink = VecSink::default();
    let ids = schema.traces().iter().map(|t| t.id().clone()).collect();
    let scope = ScopeSummary::Flow { trace_ids: ids };
    let mut summary = ValidationSummaryBuilder::new(schema.key().clone(), scope);
    let artifacts = FlowValidator::new(&schema, NewlinePolicy::AutoLfOrCrlf)
        .unwrap()
        .validate(
            &inputs,
            parameters,
            FlowExecutionPorts {
                sink: &mut sink,
                summary: &mut summary,
                audits: &InputAuditSession::new(),
                control: &mut FlowControl {
                    is_cancelled: &|| false,
                    on_event: &mut |_| {},
                },
                reference_observers: None,
                cross_observer: None,
            },
        )
        .unwrap();
    let errors = sink.errors().iter().map(|e| {
        let field = e.field.as_ref().map_or("-", |f| f.id.0.as_str());
        format!("{} {} {field}", e.code.as_symbol().unwrap(), e.line_number)
    });
    (errors.collect(), artifacts.cross_totals.unknown)
}

#[test]
fn a_substring_is_compared_as_a_number_with_the_run_parameter() {
    // 03 and 3 are the same number; a value that is not a number is undetermined.
    let rows = b"01AA02\n02AA03\n03AA04\n04AA0X";
    assert_eq!(run(rows, &month("3")), (vec!["E_LATE 3 DATA".into()], 1));
    assert_eq!(run(rows, &month("12")), (vec![], 1));
}

#[test]
fn a_missing_parameter_is_refused_before_reading_and_local_only_skips_the_rule() {
    let schema = compile(schema()).unwrap();
    let context = |mode| VerifiedRunContext::new(&schema, BTreeMap::new(), mode).err();
    assert!(matches!(
        context(ValidationMode::Full),
        Some(RelatedContextError::MissingComparedParameter)
    ));
    assert!(context(ValidationMode::LocalOnly).is_none());
    assert!(schema.traces()[0].local_rules().is_empty());
    let plan = schema.cross_record_plan();
    assert_eq!((plan.rules.len(), &plan.required_traces[..]), (1, &[0][..]));
}

#[test]
fn an_integer_derived_value_is_accepted_and_wrong_declarations_are_refused() {
    let edited = |edit: &dyn Fn(&mut Value)| {
        let mut value = schema();
        edit(&mut value);
        compile(value)
    };
    let operand = |id: &'static str| {
        move |v: &mut Value| {
            v["traces"][0]["rules"][0]["assertions"][0]["value"] = json!({"parameter":id})
        }
    };
    for (edit, code) in [
        (
            &operand("absent") as &dyn Fn(&mut Value),
            SchemaIssueCode::InvalidSchemaValue,
        ),
        (&operand("unit"), SchemaIssueCode::InvalidSchemaValue),
        (
            &|v| {
                v["required_capabilities"].as_array_mut().unwrap().pop();
            },
            SchemaIssueCode::MissingCapability,
        ),
        (
            &|v| v["schema_format_version"] = json!(2),
            SchemaIssueCode::UnsupportedConstruct,
        ),
    ] {
        let error = edited(edit).unwrap_err();
        assert!(error.issues.iter().any(|i| i.code == code), "{error:?}");
    }
    edited(&|v| {
        let date = json!({"type":"date","start":7,"length":8,"format":"DDMMYYYY","alignment":{"kind":"exact"}});
        let source = &mut v["traces"][0];
        let mut field = source["fields"][0].clone();
        field["id"] = json!("DAY");
        field["physical"] = date;
        source["fields"].as_array_mut().unwrap().push(field);
        source["record_length"] = json!(14);
        source["derived_values"] = json!({"PART":{"kind":"calendar_year_delta","birth_date_ref":{"field":"DAY"},"reference_date_ref":{"field":"DAY"},"date_format":"DDMMYYYY"}});
        v["required_capabilities"][2] = json!("derived.calendar_year_delta.v1");
    })
    .unwrap();

    // Conditions are also evaluated in the first pass, which has no parameters.
    let mut condition = schema();
    condition["traces"][0]["rules"][0]["when"] = json!({"derived_compare":{"derived_value":"PART","operator":"<=","value":{"parameter":"month"}}});
    assert!(serde_json::from_value::<RawFlowSchema>(condition).is_err());
}

/// `calendar_quarter` of a date, compared with the parameter of the run.
#[test]
fn a_quarter_comes_from_a_valid_date_and_needs_its_capability() {
    let quarter = |edit: &dyn Fn(&mut Value)| {
        let mut value = schema();
        value["required_capabilities"][2] = json!("derived.calendar_quarter.v1");
        value["traces"][0]["record_length"] = json!(14);
        let source = &mut value["traces"][0];
        let mut field = source["fields"][0].clone();
        field["id"] = json!("DAY");
        field["physical"] = json!({"type":"date","start":7,"length":8,"format":"DDMMYYYY","alignment":{"kind":"exact"}});
        source["fields"].as_array_mut().unwrap().push(field);
        source["derived_values"] = json!({"PART":{"kind":"calendar_quarter","source_ref":{"field":"DAY"},"date_format":"DDMMYYYY"}});
        source["rules"][0]["assertions"][0]["operator"] = json!("==");
        edit(&mut value);
        value
    };
    let ends = [
        "0101", "3103", "0104", "3006", "0107", "3009", "0110", "3112",
    ];
    let mut rows: Vec<_> = (1..)
        .zip(ends)
        .map(|(n, day)| format!("{n:02}AA02{day}2027"))
        .collect();
    rows.push("09AA0231022027".into());
    let rows = rows.join("\n");
    for sent in 1..=4 {
        let (errors, unknown) =
            run_schema(quarter(&|_| {}), rows.as_bytes(), &month(&sent.to_string()));
        let outside: Vec<_> = std::iter::once("E_INVALID_DATE 9 DAY".to_owned())
            .chain(
                (1..=8)
                    .filter(|line| (line + 1) / 2 != sent)
                    .map(|line| format!("E_LATE {line} DAY")),
            )
            .collect();
        assert_eq!((errors, unknown), (outside, 1), "{sent}");
    }
    let refused: [&dyn Fn(&mut Value); 3] = [
        &|v| {
            v["required_capabilities"].as_array_mut().unwrap().remove(2);
        },
        &|v| v["schema_format_version"] = json!(2),
        &|v| v["traces"][0]["derived_values"]["PART"]["source_ref"] = json!({"field":"DATA"}),
    ];
    for edit in refused {
        assert!(compile(quarter(edit)).is_err());
    }
}
