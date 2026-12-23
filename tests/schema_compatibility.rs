use lintra::{
    EngineCapabilities, RawFlowSchema, SchemaFormatVersion as Format, SchemaIssueCode,
    lint_raw_schema,
};
use serde_json::Value;

#[test]
fn current_descriptor_declares_exact_numeric_format_and_package_version() {
    let current = EngineCapabilities::current();
    assert_eq!(current.supported_schema_formats, Format(1)..=Format(3));
    assert_eq!(current.engine_version, env!("CARGO_PKG_VERSION"));
    assert!(current.supports_schema_format(Format(1)));
    for version in [0, 4, u32::MAX] {
        assert!(!current.supports_schema_format(Format(version)));
    }
}

#[test]
fn typed_ranges_have_inclusive_boundaries_without_version_string_comparison() {
    let descriptor = EngineCapabilities {
        supported_schema_formats: Format(9)..=Format(11),
        engine_version: "synthetic-descriptor".into(),
    };
    for version in [9, 10, 11] {
        assert!(descriptor.supports_schema_format(Format(version)));
    }
    for version in [0, 8, 12, u32::MAX] {
        assert!(!descriptor.supports_schema_format(Format(version)));
    }
    assert_eq!(Format(u32::MAX).to_string(), u32::MAX.to_string());
    assert!(Format(10) > Format(9));
}

#[test]
fn caller_descriptor_cannot_enable_an_unimplemented_format_in_lint() {
    let caller = EngineCapabilities {
        supported_schema_formats: Format(1)..=Format(u32::MAX),
        engine_version: "synthetic-descriptor".into(),
    };
    assert!(caller.supports_schema_format(Format(4)));
    let mut value: Value = serde_json::from_str(include_str!(
        "../docs/schema-authoring/examples/schemas/local-flow.json"
    ))
    .unwrap();
    value["schema_format_version"] = serde_json::json!(4);
    let raw: RawFlowSchema = serde_json::from_value(value).unwrap();
    assert!(
        lint_raw_schema(&raw)
            .iter()
            .any(|i| i.code == SchemaIssueCode::UnsupportedSchemaFormat)
    );
    assert!(!EngineCapabilities::current().supports_schema_format(Format(4)));
}

#[test]
fn official_mapping_uses_the_ratified_development_baseline_and_no_future_release() {
    assert_eq!(Format(1).minimum_engine_version(), Some("0.1.0"));
    assert_eq!(Format(2).minimum_engine_version(), Some("0.1.0"));
    assert!(EngineCapabilities::current().supports_schema_format(Format(2)));
    for version in [0, 4, u32::MAX] {
        assert_eq!(Format(version).minimum_engine_version(), None);
        let message = EngineCapabilities::current()
            .incompatibility_message(Format(version))
            .unwrap();
        assert!(
            message.contains("formato non definito: nessuna versione del programma lo supporta")
        );
        assert!(!message.contains("versione minima del programma: 0.1.0"));
    }
    assert_eq!(
        EngineCapabilities::current().incompatibility_message(Format(1)),
        None
    );
    let format_two = EngineCapabilities {
        supported_schema_formats: Format(1)..=Format(1),
        engine_version: "old-format-only-descriptor".into(),
    }
    .incompatibility_message(Format(2))
    .unwrap();
    assert!(format_two.contains("compilatore T-P9-03"));
    assert!(!format_two.contains("compilatore verificato b658e05"));
    // Synthetic descriptor demonstrates that the catalog minimum is independent
    // from the running version and the format-range policy. It does not reconfigure
    // SchemaCompiler or declare another format implemented by this executable.
    let descriptor = EngineCapabilities {
        supported_schema_formats: Format(9)..=Format(11),
        engine_version: "synthetic-current-version".into(),
    };
    assert_eq!(
        descriptor.incompatibility_message(Format(1)).unwrap(),
        "schema_format_version 1 non supportata; versione del motore synthetic-current-version; formati supportati da 9 a 11; versione minima del programma: 0.1.0 (versione di sviluppo; compilatore verificato b658e05)"
    );
}
