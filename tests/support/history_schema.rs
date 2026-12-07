// Synthetic historical snapshot schema (owner trace O, target trace T, C1-like
// history existence join) on the public CAD namespace component. Shared by
// the core tests and the desktop preflight tests (U-CAD-03).
use serde_json::{Value, json};
pub fn raw() -> Value {
    let mut v: Value =
        serde_json::from_str(include_str!("../golden/synthetic/v1/schema.json")).unwrap();
    v["schema_format_version"] = json!(3);
    v["flow_id"] = json!("HISTORY-SYNTHETIC");
    v["required_capabilities"] = json!([
        "local.v1",
        "expressions.v1",
        "joins.v1",
        "joins.sets.v1",
        "persistence.audit.v1",
        "persistence.snapshot.v1",
        "history.existence.v1"
    ]);
    let component: Value = serde_json::from_str(include_str!(
        "../../schemas/cad/components/2024-06.namespace.1/component.json"
    ))
    .unwrap();
    v["parameters"] = component["parameters"].clone();
    v["persistence_policy"] = component["persistence_policy"].clone();
    v["persistence_policy"]["namespace_bindings"] = Value::Null;
    v["persistence_policy"]
        .as_object_mut()
        .unwrap()
        .remove("namespace_bindings");
    v["persistence_policy"]["cross_run_audit"] =
        json!([{"trace":"O","key":"record_key"},{"trace":"T","key":"record_key"}]);
    v["persistence_policy"]["run_uniqueness"] = json!([]);
    let mut owner = v["traces"][0].clone();
    owner["id"] = json!("O");
    owner["record_length"] = json!(3);
    owner["fields"][0]["id"] = json!("event");
    owner["fields"][0]["physical"]["length"] = json!(3);
    owner["fields"][0]["presence"]["base"] = json!("required");
    owner["fields"][0]["constraints"] = json!([{"kind":"regex","match":"required","target":"logical","pattern":"\\A[A-Z][0-9]{2}\\z"}]);
    owner["record_key"]["fields"] = json!(["event"]);
    let mut target = owner.clone();
    target["id"] = json!("T");
    target["record_length"] = json!(7);
    let base = owner["fields"][0].clone();
    let fields = target["fields"].as_array_mut().unwrap();
    for (id, start, len, kind, allowed) in [
        ("seq", 4, 2, "numeric", vec![]),
        ("kind", 6, 1, "numeric", vec!["1", "2"]),
        ("other", 7, 1, "alphanumeric", vec!["A"]),
    ] {
        let mut f = base.clone();
        f["id"] = json!(id);
        f["physical"]["start"] = json!(start);
        f["physical"]["length"] = json!(len);
        f["physical"]["type"] = json!(kind);
        f["constraints"] = if allowed.is_empty() {
            json!([])
        } else {
            json!([{"kind":"allowed_values","target":"logical","values":allowed}])
        };
        fields.push(f);
    }
    target["record_key"]["fields"] = json!(["event", "seq"]);
    owner["joins"] = json!([{"id":"initial","target_trace":"T","source_fields":["event"],"target_fields":["event"],"cardinality":"zero_or_many","scope":"history_including_current","namespace_parameters":["sending_ulss"],
        "on_missing_record":{"policy":"violation","error_code":"E_SYNTHETIC_RELATED_MISSING","diagnostic":{"code":"E_SYNTHETIC_RELATED_MISSING","message_template":"Missing related record."}},
        "on_missing_trace":{"policy":"unknown","diagnostic":{"code":"W_SYNTHETIC_HISTORY_INPUT","message_template":"History input unavailable."}}}]);
    owner["rules"] = json!([{"id":"initial-required","when":{"const":true},"assertions":[{"kind":"set_exists","join":"initial","predicate":{"eq":{"ref":{"field":"kind"},"value":"1"}}}],"error_code":"E_SYNTHETIC_INITIAL_HISTORY","message_template":"Initial evaluation required."}]);
    v["traces"] = json!([owner, target]);
    v
}
