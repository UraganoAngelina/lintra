// Public synthetic CAD83 records (no PHI) of the operational profile
// `CAD/2024-06.runtime-candidate.1`: one event per namespace, quarterly
// T1/T2/T3 files. Shared by the core CAD tests and the desktop end-to-end
// test (U-CAD-08), so both drive the profile with the same bytes.
use serde_json::Value;
use std::collections::BTreeMap;

/// The event identifier every fixture record correlates on.
pub const EVENT: &str = "000000000001";
pub fn declaration() -> Value {
    serde_json::from_str(include_str!(
        "../../schemas/operational/CAD/2024-06.runtime-candidate.1/flow.json"
    ))
    .unwrap()
}
pub fn row(trace: &str, values: &[(&str, &str)]) -> Vec<u8> {
    let schema = declaration();
    let t = schema["traces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == trace)
        .unwrap();
    let mut bytes = vec![b' '; t["record_length"].as_u64().unwrap() as usize];
    for field in t["fields"].as_array().unwrap() {
        let start = field["physical"]["start"].as_u64().unwrap() as usize - 1;
        let width = field["physical"]["length"].as_u64().unwrap() as usize;
        if field["missing_value"]["kind"] == "exact" {
            let missing = field["missing_value"]["raw"].as_str().unwrap();
            assert_eq!(missing.len(), width);
            bytes[start..start + width].copy_from_slice(missing.as_bytes());
        }
        if let Some((_, value)) = values.iter().find(|(id, _)| field["id"] == *id) {
            assert!(value.len() <= width, "{}", field["id"]);
            bytes[start..start + width].fill(b' ');
            bytes[start..start + value.len()].copy_from_slice(value.as_bytes());
        }
    }
    for (id, _) in values {
        assert!(
            t["fields"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["id"] == *id),
            "unknown source field {id}"
        );
    }
    bytes
}
pub fn demographic(unit: &str) -> Vec<u8> {
    row(
        "A",
        &[
            ("1.1", unit),
            ("1.2", "PUBLIC-FIXTURE-00001"),
            ("1.3", "1"),
            ("1.10", "1"),
            ("1.11", "01011980"),
            ("1.12", "999999"),
            ("1.13", "100"),
            ("1.14", "999999"),
            ("1.15", "050501"),
            ("1.19", "1"),
            ("1.20", "01"),
            ("1.21", "1"),
            ("1.22", "1"),
            ("1.23", EVENT),
        ],
    )
}
pub fn evaluation(kind: &str, date: &str, progressive: u64) -> Vec<u8> {
    let sequence = format!("{progressive:012}");
    let bits = format!("{} {}", "2".repeat(59), "2".repeat(10));
    row(
        "B1",
        &[
            ("2.1", EVENT),
            ("2.2", "01"),
            ("2.3", "1"),
            ("2.4", "01012026"),
            ("2.8", kind),
            ("2.9", date),
            ("2.11", "000"),
            ("2.12", "000"),
            ("2.13", "1"),
            ("2.14", "1"),
            ("2.17", "1"),
            ("2.18", "1"),
            ("2.20", "1"),
            ("2.21", "1"),
            ("2.22", &bits),
            ("2.23", "1"),
            ("2.36", &sequence),
        ],
    )
}
/// A valid evaluation of type 2.3 `kind` (2 = UCPDOM, with the fields it
/// requires) whose T70 position 60 holds `sixty`.
#[allow(dead_code)] // The desktop tests include this file and do not use it.
pub fn evaluation_t70(kind: u8, sixty: u8) -> Vec<u8> {
    let mut record = evaluation("1", "01012026", 1);
    record[14] = kind;
    record[66 + 59] = sixty;
    if kind == b'2' {
        record[23] = b'1'; // 2.5
        record[157] = b'2'; // 2.27: outside a network, so 2.28 stays empty
        record[159..164].copy_from_slice(b"2930 "); // 2.29, a listed ICD-9-CM code
        record[184..186].fill(b'1'); // 2.34 and 2.35
    }
    record
}
pub fn access(date: &str) -> Vec<u8> {
    row(
        "C",
        &[
            ("4.1", EVENT),
            ("4.2", date),
            ("4.3", "1"),
            ("4.4", "1"),
            ("4.5", "03"),
            ("4.7", "1"),
            ("4.8", "2"),
            ("4.11", "000000000001"),
        ],
    )
}
pub fn provision(date: &str) -> Vec<u8> {
    row(
        "D",
        &[
            ("5.1", EVENT),
            ("5.2", date),
            ("5.3", "1"),
            ("5.4", "03"),
            ("5.5", "01"),
            ("5.6", "01"),
            ("5.7", "000000000099"),
        ],
    )
}
pub fn rows(unit: &str, quarter: u8) -> BTreeMap<String, Vec<Vec<u8>>> {
    let date = match quarter {
        1 => "01032026",
        2 => "01062026",
        _ => "01092026",
    };
    let mut evaluations = vec![evaluation("1", "01012026", 1)];
    if quarter > 1 {
        evaluations.push(evaluation("2", date, 2));
    }
    BTreeMap::from([
        ("A".into(), vec![demographic(unit)]),
        ("B1".into(), evaluations),
        ("B2".into(), vec![]),
        ("C".into(), vec![access(date)]),
        ("D".into(), vec![provision(date)]),
    ])
}

/// ADI November 2026 (ICD-10): the same records in the layout of the default version.
#[allow(dead_code)] // not every test binary that includes this file uses ADI
pub const ADI: &str = "2026-11.runtime-candidate.1";
#[allow(dead_code)]
pub fn adi() -> Value {
    serde_json::from_str(include_str!(
        "../../schemas/operational/CAD/2026-11.runtime-candidate.1/flow.json"
    ))
    .unwrap()
}
#[allow(dead_code)]
pub fn adi_field<'a>(schema: &'a Value, trace: &str, id: &str) -> &'a Value {
    let mut traces = schema["traces"].as_array().unwrap().iter();
    let trace = traces.find(|t| t["id"] == trace).unwrap();
    let mut fields = trace["fields"].as_array().unwrap().iter();
    fields.find(|f| f["id"] == id).unwrap()
}
#[allow(dead_code)]
/// The CAD fixture record moved to the ADI layout, then changed field by field.
pub fn adi_record(schema: &Value, trace: &str, old: &[u8], changes: &[(&str, &str)]) -> Vec<u8> {
    let span = |f: &Value| {
        let at = |k: &str| f["physical"][k].as_u64().unwrap() as usize;
        at("start") - 1..at("start") - 1 + at("length")
    };
    let before = declaration();
    let mut traces = schema["traces"].as_array().unwrap().iter();
    let layout = traces.find(|t| t["id"] == trace).unwrap();
    let mut row = vec![b' '; layout["record_length"].as_u64().unwrap() as usize];
    let mut traces = before["traces"].as_array().unwrap().iter();
    let fields = traces.find(|t| t["id"] == trace).unwrap()["fields"].clone();
    for f in fields.as_array().unwrap() {
        let to = span(adi_field(schema, trace, f["id"].as_str().unwrap()));
        let value = &old[span(f)];
        row[to.start..to.start + value.len()].copy_from_slice(value);
    }
    for (id, value) in changes {
        let to = span(adi_field(schema, trace, id));
        row[to.clone()].fill(b' ');
        row[to.start..to.start + value.len()].copy_from_slice(value.as_bytes());
    }
    row
}
/// A quarter of `rows` as an ordinary ADI submission: heart failure in both
/// codings, no concomitant pathology.
#[allow(dead_code)]
pub fn adi_rows(files: &BTreeMap<String, Vec<Vec<u8>>>) -> BTreeMap<String, Vec<Vec<u8>>> {
    let schema = adi();
    let mut files = files.clone();
    for (trace, records) in &mut files {
        let changes: &[_] = match trace.as_str() {
            "B1" => &[("2.11", "K77"), ("2.37", "I50.9")],
            _ => &[],
        };
        for record in records {
            *record = adi_record(&schema, trace, record, changes);
        }
    }
    files
}
