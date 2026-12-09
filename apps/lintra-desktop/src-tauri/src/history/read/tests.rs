//! Decoding of the history reads (U-CAD-07); the reads themselves are
//! tested through the real `Configuration` in `history/run/tests.rs`.
use super::*;

fn decode(operation: &str, payload: Value) -> Result<ReadRequest, ErrorCode> {
    ReadRequest::decode(operation, payload.as_object().unwrap())
}

#[test]
fn decode_accepts_only_exact_versioned_dtos() {
    let line = |extra: (&str, Value)| {
        let mut v = json!({"schemaVersion":1,"schema_ref":"s1","archive_ref":"a".repeat(32),
            "values":[]});
        v[extra.0] = extra.1;
        v
    };
    assert!(matches!(
        decode("history_read_snapshots", line(("after", Value::Null))),
        Ok(ReadRequest::Snapshots { after: None, .. })
    ));
    assert!(matches!(
        decode("history_read_diff", line(("revision", json!("12")))),
        Ok(ReadRequest::Diff { revision: 12, .. })
    ));
    assert!(matches!(
        decode("history_read_record", line(("trace_id", json!("C")))),
        Ok(ReadRequest::Record { .. })
    ));
    for bad in [
        json!("0"),
        json!("01"),
        json!("-1"),
        json!("1.0"),
        json!(1),
        json!(""),
        json!("99999999999999999999"),
    ] {
        assert_eq!(
            decode("history_read_diff", line(("revision", bad.clone()))).err(),
            Some(ErrorCode::InvalidMessage),
            "{bad}"
        );
    }
    let mut extra = line(("after", Value::Null));
    extra["path"] = json!("/tmp/x");
    assert_eq!(
        decode("history_read_snapshots", extra).err(),
        Some(ErrorCode::InvalidMessage)
    );
    assert_eq!(
        decode("history_read_snapshots", line(("revision", json!("1")))).err(),
        Some(ErrorCode::InvalidMessage)
    );
    assert_eq!(
        decode("history_read_diff_state", json!({"schemaVersion":2})).err(),
        Some(ErrorCode::UnsupportedVersion)
    );
    assert!(matches!(
        decode(
            "history_read_diff_export",
            json!({"schemaVersion":1,"archive_ref":"b".repeat(32),"revision":"3"})
        ),
        Ok(ReadRequest::DiffExport { revision: 3, .. })
    ));
    assert_eq!(
        decode("history_read_everything", json!({"schemaVersion":1})).err(),
        Some(ErrorCode::UnknownOperation)
    );
}
