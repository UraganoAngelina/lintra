//! Native catalog/selection only; schema compilation stays in the existing library.
use crate::ipc::{self, ErrorCode};
use lintra::*;
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

mod structural;
pub(crate) use structural::ImportRequest;
const PAGE_SIZE: usize = 64;

/// The embedded SYNTHETIC/v1 development source (tests only).
#[cfg(test)]
pub(crate) fn synthetic_source() -> Arc<CatalogSource> {
    AnalysisBundle::builtin()
        .unwrap()
        .source(&SchemaKey {
            flow_id: FlowId("SYNTHETIC".into()),
            version: SchemaVersion("v1".into()),
        })
        .unwrap()
        .clone()
}

/// One catalog entry as acquired: key, source and bundle version, schema
/// hash (`None` when the schema could not be read).
type ListingEntry = (
    SchemaKey,
    Option<(String, Option<String>)>,
    Option<Sha256Digest>,
);

/// The identity of a listing, read once when the bundle is acquired.
fn listing_identity(bundle: &AnalysisBundle) -> Vec<ListingEntry> {
    (0..bundle.entries().len())
        .map(|index| {
            let key = bundle.entries()[index].key.clone();
            let source = bundle.source_at(index);
            let audit = source.map(|s| {
                (
                    s.audit().source().to_owned(),
                    s.audit().bundle_version().map(str::to_owned),
                )
            });
            let hash = source
                .and_then(|s| s.repository().load_raw(&key).ok())
                .and_then(|raw| schema_fingerprint(&raw).ok());
            (key, audit, hash)
        })
        .collect()
}

/// Builds the merged catalog from the configured sources (D-11, D-12).
pub(crate) type Loader =
    Arc<dyn Fn() -> Result<AnalysisBundle, Box<dyn std::error::Error + Send + Sync>> + Send + Sync>;

/// One rescan of the schema sources (D-11), to run without the configuration:
/// a slow source must not hold the thread of the window (T-UR-108).
pub(crate) struct Scan {
    pub(crate) request_id: String,
    number: u64,
    loader: Option<Loader>,
}
/// The catalog a scan read, with its identity.
type Read = (AnalysisBundle, Vec<ListingEntry>);
/// What a scan read, not yet in use.
pub(crate) struct Scanned {
    pub(crate) request_id: String,
    number: u64,
    found: Result<Option<Box<Read>>, ErrorCode>,
}
impl Scan {
    /// All the reading of a rescan. A source that panics is a source that
    /// fails: the request is always answered.
    pub(crate) fn run(self) -> Scanned {
        let found = self.loader.map(|loader| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let bundle = loader().map_err(|_| ErrorCode::TechnicalFailure)?;
                let identity = listing_identity(&bundle);
                Ok(Box::new((bundle, identity)))
            }))
            .unwrap_or(Err(ErrorCode::TechnicalFailure))
        });
        Scanned {
            request_id: self.request_id,
            number: self.number,
            found: found.transpose(),
        }
    }
}

pub(crate) enum ConfigurationRequest {
    Catalog {
        offset: usize,
    },
    /// Rescan the schema sources (M-FLUSSI-02, D-11).
    Refresh,
    Select {
        schema_ref: String,
    },
    Descriptors {
        configuration_ref: String,
        offset: usize,
    },
    CreatePlan {
        configuration_ref: String,
        mode: ValidationMode,
        trace_ref: Option<String>,
    },
    ChooseInput {
        plan_ref: String,
        trace_ref: String,
    },
    SetParameter {
        plan_ref: String,
        parameter_ref: String,
        value: JoinParameterValue,
    },
    Prepare {
        plan_ref: String,
    },
}

pub(crate) fn fields(payload: &Map<String, Value>, names: &[&str]) -> Result<(), ErrorCode> {
    if payload.len() == names.len() + 1 && names.iter().all(|name| payload.contains_key(*name)) {
        Ok(())
    } else {
        Err(ErrorCode::InvalidMessage)
    }
}

/// Typed parameter value `{schemaVersion, kind: text|integer, text}`; an
/// integer keeps its exact decimal literal (no float, no coercion).
/// Counters of a chosen input as the renderer sees them, never its bytes or
/// path; shared by the plan and the historical run (U-CAD-05).
pub(crate) fn preview_dto(preview: &InputPreview) -> Value {
    json!({"schemaVersion":1,"file_size":preview.file_size.to_string(),
        "sampled_bytes":preview.sampled_bytes.to_string(),"lf":preview.lf.to_string(),"crlf":preview.crlf.to_string(),
        "lone_cr":preview.lone_cr.to_string(),"reached_eof":preview.reached_eof})
}

pub(crate) fn parameter_value(value: &Value) -> Result<JoinParameterValue, ErrorCode> {
    let value = value.as_object().ok_or(ErrorCode::InvalidMessage)?;
    ipc::version(value)?;
    fields(value, &["kind", "text"])?;
    let text = value["text"].as_str().ok_or(ErrorCode::InvalidMessage)?;
    Ok(match value["kind"].as_str() {
        Some("text") => JoinParameterValue::Text(text.to_owned()),
        Some("integer") => {
            JoinParameterValue::Integer(text.parse().map_err(|_| ErrorCode::InvalidMessage)?)
        }
        _ => return Err(ErrorCode::InvalidMessage),
    })
}

pub(crate) fn handle(payload: &Map<String, Value>, key: &str) -> Result<String, ErrorCode> {
    payload
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| {
            !text.is_empty()
                && text.len() <= 128
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
        })
        .map(str::to_owned)
        .ok_or(ErrorCode::InvalidMessage)
}

fn offset(payload: &Map<String, Value>) -> Result<usize, ErrorCode> {
    let text = payload
        .get("offset")
        .and_then(Value::as_str)
        .ok_or(ErrorCode::InvalidMessage)?;
    if text.is_empty()
        || text.len() > 20
        || !text.bytes().all(|b| b.is_ascii_digit())
        || (text.len() > 1 && text.starts_with('0'))
    {
        return Err(ErrorCode::InvalidMessage);
    }
    text.parse().map_err(|_| ErrorCode::InvalidMessage)
}

impl ConfigurationRequest {
    /// Decode exact purpose-specific DTOs before catalog acquisition or other I/O.
    pub(crate) fn decode(operation: &str, payload: &Map<String, Value>) -> Result<Self, ErrorCode> {
        ipc::version(payload)?;
        match operation {
            "plan_parameter_set" => {
                fields(payload, &["plan_ref", "parameter_ref", "value"])?;
                let value = parameter_value(&payload["value"])?;
                Ok(Self::SetParameter {
                    plan_ref: handle(payload, "plan_ref")?,
                    parameter_ref: handle(payload, "parameter_ref")?,
                    value,
                })
            }
            "plan_prepare" => {
                fields(payload, &["plan_ref"])?;
                Ok(Self::Prepare {
                    plan_ref: handle(payload, "plan_ref")?,
                })
            }
            "plan_create" => {
                fields(payload, &["configuration_ref", "mode", "trace_ref"])?;
                let mode = match payload["mode"].as_str() {
                    Some("local_only") => ValidationMode::LocalOnly,
                    Some("full") => ValidationMode::Full,
                    _ => return Err(ErrorCode::InvalidMessage),
                };
                let trace_ref = if payload["trace_ref"].is_null() {
                    None
                } else {
                    Some(handle(payload, "trace_ref")?)
                };
                Ok(Self::CreatePlan {
                    configuration_ref: handle(payload, "configuration_ref")?,
                    mode,
                    trace_ref,
                })
            }
            "plan_input_choose" => {
                fields(payload, &["plan_ref", "trace_ref"])?;
                Ok(Self::ChooseInput {
                    plan_ref: handle(payload, "plan_ref")?,
                    trace_ref: handle(payload, "trace_ref")?,
                })
            }
            "catalog_refresh" => {
                fields(payload, &[])?;
                Ok(Self::Refresh)
            }
            "catalog_page" => {
                fields(payload, &["offset"])?;
                Ok(Self::Catalog {
                    offset: offset(payload)?,
                })
            }
            "configuration_select" => {
                fields(payload, &["schema_ref", "encoding"])?;
                if payload["encoding"] != "utf8" {
                    return Err(ErrorCode::InvalidMessage);
                }
                Ok(Self::Select {
                    schema_ref: handle(payload, "schema_ref")?,
                })
            }
            "configuration_page" => {
                fields(payload, &["configuration_ref", "offset"])?;
                Ok(Self::Descriptors {
                    configuration_ref: handle(payload, "configuration_ref")?,
                    offset: offset(payload)?,
                })
            }
            _ => Err(ErrorCode::UnknownOperation),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    mod full_schema {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../tests/support/full_schema.rs"
        ));
    }

    mod history_schema {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../tests/support/history_schema.rs"
        ));
    }

    fn no_picker() -> Result<Option<PathBuf>, ErrorCode> {
        Err(ErrorCode::TechnicalFailure)
    }

    fn request(operation: &str, value: Value) -> ConfigurationRequest {
        ConfigurationRequest::decode(operation, value.as_object().unwrap()).unwrap()
    }
    fn call(configuration: &mut Configuration, request: ConfigurationRequest) -> Value {
        serde_json::from_slice(
            &configuration
                .dispatch(request, "test_1", &no_picker)
                .unwrap(),
        )
        .unwrap()
    }
    fn fixture(count: usize) -> (tempfile::TempDir, Configuration) {
        let embedded = EmbeddedBundle::synthetic().unwrap();
        let sample: Value =
            serde_json::from_slice(embedded.file("schemas/SYNTHETIC/v1/flow.json").unwrap())
                .unwrap();
        fixture_model(count, sample)
    }
    fn fixture_model(count: usize, sample: Value) -> (tempfile::TempDir, Configuration) {
        let directory = tempfile::tempdir().unwrap();
        let schemas = directory.path().join("schemas");
        let reference = directory.path().join("reference-data");
        fs::create_dir(&schemas).unwrap();
        fs::create_dir(&reference).unwrap();
        for index in 0..count {
            let version = format!("v{index:03}");
            let folder = schemas.join("SYNTHETIC").join(&version);
            fs::create_dir_all(&folder).unwrap();
            let mut raw = sample.clone();
            raw["schema_version"] = json!(version);
            fs::write(folder.join("flow.json"), serde_json::to_vec(&raw).unwrap()).unwrap();
        }
        let bundle = AnalysisBundle::from_selection(BundleSelection::External {
            schema_root: schemas,
            reference_data_root: reference,
        })
        .unwrap();
        (directory, Configuration::new(bundle).unwrap())
    }

    /// The merged catalog (D-12): embedded CAD (default first), COT, HOSPICE, SIAR and SIOC, then the external
    /// SYNTHETIC versions and the embedded SYNTHETIC/v1 of the test build,
    /// each row with its own source; no path crosses the IPC.
    #[test]
    fn catalog_is_paged_by_flow_with_per_entry_provenance_and_no_paths() {
        let (directory, mut state) = fixture(70);
        let page = call(&mut state, ConfigurationRequest::Catalog { offset: 0 });
        let rows = page["payload"]["entries"].as_array().unwrap();
        assert_eq!(rows.len(), PAGE_SIZE);
        assert_eq!(rows[0]["flow_id"], "CAD");
        assert_eq!(rows[0]["default"], true);
        assert_eq!(rows[0]["provenance"]["bundle_source"], "embedded");
        assert_eq!(rows[0]["schema_version"], "2026-11.runtime-candidate.1");
        assert_eq!(rows[1]["schema_version"], "2024-06.runtime-candidate.2");
        assert_eq!(rows[1]["default"], false);
        assert_eq!(rows[2]["schema_version"], "2024-06.runtime-candidate.1");
        assert_eq!(rows[2]["default"], false);
        assert_eq!(rows[3]["flow_id"], "COT");
        assert_eq!(rows[3]["default"], true);
        assert_eq!(rows[4]["flow_id"], "HOSPICE");
        assert_eq!(rows[4]["default"], true);
        assert_eq!(rows[5]["flow_id"], "SIAR");
        assert_eq!(rows[5]["default"], true);
        assert_eq!(rows[6]["flow_id"], "SIOC");
        assert_eq!(rows[6]["default"], true);
        assert_eq!(rows[6]["schema_version"], "2026-11.runtime-candidate.1");
        assert_eq!(rows[7]["schema_version"], "2026-04-20.cross-run-monthly.1");
        assert_eq!(rows[7]["default"], false);
        assert_eq!(rows[8]["schema_version"], "v000");
        // Out-of-convention versions are never the default (D-13).
        assert_eq!(rows[8]["default"], false);
        assert_eq!(
            rows[8]["provenance"],
            json!({"schemaVersion":1,"bundle_source":"external","bundle_version":null,"bundle_manifest_status":"absent"})
        );
        assert_eq!(page["payload"]["next_offset"], "64");
        assert!(
            !page
                .to_string()
                .contains(directory.path().to_str().unwrap())
        );
        let page = call(&mut state, ConfigurationRequest::Catalog { offset: 64 });
        let rows = page["payload"]["entries"].as_array().unwrap();
        assert_eq!(rows.len(), 15);
        assert_eq!(rows[14]["schema_version"], "v1");
        assert_eq!(rows[14]["provenance"]["bundle_source"], "embedded");
        assert_eq!(page["payload"]["next_offset"], Value::Null);
        assert_eq!(
            call(&mut state, ConfigurationRequest::Catalog { offset: 79 })["payload"]["entries"],
            json!([])
        );
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::Catalog { offset: 80 },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::InvalidMessage)
        );
        assert!(state.selected.is_none());
    }

    /// D-11: a refresh rescans the sources. ZZTEST copied in appears, an
    /// invalid source is refused with the previous listing kept, removal
    /// makes it disappear; refs of an older listing are stale; a selection
    /// whose schema did not change is kept, one that changed is dropped.
    #[test]
    fn refresh_rescans_sources_atomically_and_never_leaves_an_orphan_selection() {
        let (directory, state) = fixture(1);
        let schemas = directory.path().join("schemas");
        let reference = directory.path().join("reference-data");
        let loader: Loader = {
            let (schemas, reference) = (schemas.clone(), reference.clone());
            Arc::new(move || AnalysisBundle::merge(Some((&schemas, &reference)), None))
        };
        let mut state = state.with_loader(loader);
        let flows = |state: &mut Configuration| {
            call(state, ConfigurationRequest::Catalog { offset: 0 })["payload"]["entries"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    format!(
                        "{}/{}",
                        e["flow_id"].as_str().unwrap(),
                        e["schema_version"].as_str().unwrap()
                    )
                })
                .collect::<Vec<_>>()
        };
        let before = state.catalog_ref();
        let old_ref = state.synthetic_ref(0);
        call(
            &mut state,
            ConfigurationRequest::Select {
                schema_ref: old_ref.clone(),
            },
        );
        // Nothing changed on disk: the listing and its references stay, so a
        // selection sent while Analisi rescans is never stale.
        let unchanged = call(&mut state, ConfigurationRequest::Refresh);
        assert_eq!(unchanged["payload"]["catalog_ref"], before);
        assert_eq!(unchanged["payload"]["selection_kept"], true);
        call(
            &mut state,
            ConfigurationRequest::Select {
                schema_ref: old_ref.clone(),
            },
        );
        let sample = fs::read(schemas.join("SYNTHETIC/v000/flow.json")).unwrap();
        let mut zztest: Value = serde_json::from_slice(&sample).unwrap();
        zztest["flow_id"] = json!("ZZTEST");
        zztest["schema_version"] = json!("2026-12-15.test.1");
        let folder = schemas.join("ZZTEST/2026-12-15.test.1");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join("flow.json"),
            serde_json::to_vec(&zztest).unwrap(),
        )
        .unwrap();
        let refreshed = call(&mut state, ConfigurationRequest::Refresh);
        assert_eq!(refreshed["payload"]["selection_kept"], true);
        assert_ne!(refreshed["payload"]["catalog_ref"], before);
        assert!(flows(&mut state).contains(&"ZZTEST/2026-12-15.test.1".to_owned()));
        // A ref of the older listing names nothing now.
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::Select {
                    schema_ref: old_ref
                },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::StaleContext)
        );
        // Invalid source: refused, previous listing kept.
        fs::write(folder.join("flow.json"), b"{ broken").unwrap();
        let listing = state.catalog_ref();
        assert_eq!(
            state.dispatch(ConfigurationRequest::Refresh, "test_1", &no_picker),
            Err(ErrorCode::TechnicalFailure)
        );
        assert_eq!(state.catalog_ref(), listing);
        assert!(flows(&mut state).contains(&"ZZTEST/2026-12-15.test.1".to_owned()));
        // Removal: ZZTEST disappears.
        fs::remove_dir_all(schemas.join("ZZTEST")).unwrap();
        call(&mut state, ConfigurationRequest::Refresh);
        assert!(!flows(&mut state).iter().any(|f| f.starts_with("ZZTEST/")));
        // The selected schema changes on disk: selection and plan go.
        let mut changed: Value = serde_json::from_slice(&sample).unwrap();
        changed["traces"][0]["fields"][0]["id"] = json!("CHANGED");
        fs::write(
            schemas.join("SYNTHETIC/v000/flow.json"),
            serde_json::to_vec(&changed).unwrap(),
        )
        .unwrap();
        let refreshed = call(&mut state, ConfigurationRequest::Refresh);
        assert_eq!(refreshed["payload"]["selection_kept"], false);
        assert!(state.selected.is_none() && state.plan.is_none());
    }

    /// T-UR-108: a scan reads apart from the configuration, which stays
    /// usable meanwhile; overtaken scans and failing sources change nothing.
    #[test]
    fn a_scan_published_late_never_brings_an_older_listing_back() {
        let (directory, state) = fixture(1);
        let schemas = directory.path().join("schemas");
        let reference = directory.path().join("reference-data");
        let sources = (schemas.clone(), reference);
        let mut state = state.with_loader(Arc::new(move || {
            AnalysisBundle::merge(Some((&sources.0, &sources.1)), None)
        }));
        let sample = fs::read(schemas.join("SYNTHETIC/v000/flow.json")).unwrap();
        let add = |flow: &str| {
            let mut schema: Value = serde_json::from_slice(&sample).unwrap();
            schema["flow_id"] = json!(flow);
            let folder = schemas.join(flow).join("v000");
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("flow.json"), schema.to_string()).unwrap();
        };
        let kept = |bytes: Vec<u8>| {
            serde_json::from_slice::<Value>(&bytes).unwrap()["payload"]["selection_kept"].clone()
        };
        let before = state.bundle.entries().len();
        let (first, second) = (state.scan("one"), state.scan("two"));
        let older = first.run();
        add("ZZTEST");
        let newer = second.run();
        // The choice made while the sources were read is the one compared.
        let chosen = state.synthetic_ref(0);
        call(
            &mut state,
            ConfigurationRequest::Select { schema_ref: chosen },
        );
        assert_eq!(kept(state.publish_scan(newer).unwrap()), true);
        let listing = (state.catalog_ref(), state.bundle.entries().len());
        assert_eq!(listing.1, before + 1);
        assert_eq!(kept(state.publish_scan(older).unwrap()), true);
        assert_eq!((state.catalog_ref(), state.bundle.entries().len()), listing);
        // A source that panics is refused like one that cannot be read.
        state.loader = Some(Arc::new(|| panic!("simulated source")));
        let failed = state.scan("three").run();
        assert_eq!(state.publish_scan(failed), Err(ErrorCode::TechnicalFailure));
        assert_eq!(state.catalog_ref(), listing.0);
        assert!(state.selected.is_some());
    }

    #[test]
    fn selected_snapshot_hash_and_descriptors_survive_external_change_but_old_refs_expire() {
        let (directory, mut state) = fixture(2);
        let schema_ref = state.synthetic_ref(0);
        let selected = call(
            &mut state,
            request(
                "configuration_select",
                json!({"schemaVersion":1,"schema_ref":schema_ref,"encoding":"utf8"}),
            ),
        );
        let selected_ref = selected["payload"]["configuration_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let expected = schema_fingerprint(&state.selected.as_ref().unwrap().raw)
            .unwrap()
            .to_string();
        assert_eq!(selected["payload"]["schema_hash"], expected);
        fs::remove_file(directory.path().join("schemas/SYNTHETIC/v000/flow.json")).unwrap();
        let page = call(
            &mut state,
            ConfigurationRequest::Descriptors {
                configuration_ref: selected_ref.clone(),
                offset: 0,
            },
        );
        assert_eq!(page["payload"]["descriptors"][0]["trace_id"], "T1");
        assert_eq!(page["payload"]["descriptors"][0]["kind"], "trace");
        let next = state.synthetic_ref(1);
        call(
            &mut state,
            ConfigurationRequest::Select { schema_ref: next },
        );
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::Descriptors {
                    configuration_ref: selected_ref,
                    offset: 0
                },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::StaleContext)
        );
    }

    #[test]
    fn failed_selection_overflow_and_foreign_handles_preserve_current_configuration() {
        let (_directory, mut state) = fixture(1);
        let schema_ref = state.synthetic_ref(0);
        let selected = call(
            &mut state,
            ConfigurationRequest::Select {
                schema_ref: schema_ref.clone(),
            },
        );
        let before = selected["payload"]["configuration_ref"].as_str().unwrap();
        let (_other_directory, other) = fixture(1);
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::Select {
                    schema_ref: other.synthetic_ref(0)
                },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::StaleContext)
        );
        assert_eq!(state.selected.as_ref().unwrap().reference, before);
        state.generation = u64::MAX;
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::Select { schema_ref },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::TechnicalFailure)
        );
        assert_eq!(state.selected.as_ref().unwrap().reference, before);
    }

    #[test]
    fn malformed_dtos_and_forged_path_or_owner_never_reach_acquisition() {
        for payload in [
            json!({"schemaVersion":1,"offset":0}),
            json!({"schemaVersion":1,"offset":"01"}),
            json!({"schemaVersion":1,"offset":"-1"}),
            json!({"schemaVersion":1,"offset":"18446744073709551616"}),
            json!({"schemaVersion":1,"offset":"0","path":"SYNTHETIC"}),
            json!({"offset":"0","owner":"main"}),
        ] {
            assert!(
                ConfigurationRequest::decode("catalog_page", payload.as_object().unwrap()).is_err()
            );
        }
        for payload in [
            json!({"schemaVersion":1,"schema_ref":"x","encoding":"utf8","owner":"main"}),
            json!({"schemaVersion":1,"schema_ref":"x","encoding":"auto"}),
            json!({"schemaVersion":1,"schema_ref":"../file","encoding":"utf8"}),
        ] {
            assert!(
                ConfigurationRequest::decode("configuration_select", payload.as_object().unwrap())
                    .is_err()
            );
        }
    }

    fn local_plan(state: &mut Configuration) -> (String, String) {
        let schema_ref = state.synthetic_ref(0);
        let selected = call(state, ConfigurationRequest::Select { schema_ref });
        let reference = selected["payload"]["configuration_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let trace_ref = format!("{reference}_trace_0");
        let plan = call(
            state,
            ConfigurationRequest::CreatePlan {
                configuration_ref: reference,
                mode: ValidationMode::LocalOnly,
                trace_ref: Some(trace_ref.clone()),
            },
        );
        (
            plan["payload"]["plan_ref"].as_str().unwrap().to_owned(),
            trace_ref,
        )
    }

    #[test]
    fn native_choice_returns_only_probe_counters_and_rejects_old_plan_before_picker() {
        let (directory, mut state) = fixture(1);
        let (plan_ref, trace_ref) = local_plan(&mut state);
        let path = directory.path().join("synthetic input = file.txt");
        fs::write(&path, b"001A  \r\n").unwrap();
        let bytes = state
            .dispatch(
                ConfigurationRequest::ChooseInput {
                    plan_ref: plan_ref.clone(),
                    trace_ref: trace_ref.clone(),
                },
                "test_1",
                &|| Ok(Some(path.clone())),
            )
            .unwrap();
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value["payload"]["disposition"], "selected");
        assert_eq!(value["payload"]["preview"]["file_size"], "8");
        assert_eq!(value["payload"]["preview"]["crlf"], "1");
        assert_eq!(value["payload"]["assigned_input_count"], "1");
        assert_ne!(value["payload"]["plan_ref"], plan_ref);
        assert!(
            !String::from_utf8(bytes)
                .unwrap()
                .contains("synthetic input")
        );
        assert_eq!(fs::read(&path).unwrap(), b"001A  \r\n");
        let called = std::cell::Cell::new(false);
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::ChooseInput {
                    plan_ref,
                    trace_ref
                },
                "test_1",
                &|| {
                    called.set(true);
                    Ok(Some(path.clone()))
                }
            ),
            Err(ErrorCode::StaleContext)
        );
        assert!(!called.get());
    }

    #[test]
    fn cancellation_bom_failure_and_forged_fields_do_not_replace_the_plan() {
        let (directory, mut state) = fixture(1);
        let (plan_ref, trace_ref) = local_plan(&mut state);
        let response = state
            .dispatch(
                ConfigurationRequest::ChooseInput {
                    plan_ref: plan_ref.clone(),
                    trace_ref: trace_ref.clone(),
                },
                "test_1",
                &|| Ok(None),
            )
            .unwrap();
        let value: Value = serde_json::from_slice(&response).unwrap();
        assert_eq!(value["payload"]["disposition"], "cancelled");
        assert_eq!(state.plan.as_ref().unwrap().reference, plan_ref);
        let path = directory.path().join("synthetic-bom.txt");
        fs::write(&path, [0xff, 0xfe, 0, 0]).unwrap();
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::ChooseInput {
                    plan_ref: plan_ref.clone(),
                    trace_ref: trace_ref.clone()
                },
                "test_1",
                &|| Ok(Some(path.clone()))
            ),
            Err(ErrorCode::TechnicalFailure)
        );
        assert_eq!(state.plan.as_ref().unwrap().reference, plan_ref);
        assert_eq!(state.plan.as_ref().unwrap().assigned(), 0);
        assert!(ConfigurationRequest::decode("plan_input_choose",json!({"schemaVersion":1,"plan_ref":plan_ref,"trace_ref":trace_ref,"path":"forged"}).as_object().unwrap()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn native_non_utf8_input_path_is_retained_without_a_lossy_wire_conversion() {
        use std::os::unix::ffi::OsStringExt;
        let (directory, mut state) = fixture(1);
        let (plan_ref, trace_ref) = local_plan(&mut state);
        let path = directory
            .path()
            .join(std::ffi::OsString::from_vec(b"synthetic-\xff.txt".to_vec()));
        fs::write(&path, b"001A  \n").unwrap();
        state
            .dispatch(
                ConfigurationRequest::ChooseInput {
                    plan_ref,
                    trace_ref,
                },
                "test_1",
                &|| Ok(Some(path.clone())),
            )
            .unwrap();
        assert_eq!(
            state.plan.as_ref().unwrap().inputs[0]
                .as_ref()
                .unwrap()
                .path,
            path
        );
    }

    #[test]
    fn prepared_intent_is_frozen_and_new_selection_cannot_change_its_schema_or_request() {
        let (directory, mut state) = fixture(2);
        let (plan_ref, trace_ref) = local_plan(&mut state);
        let path = directory.path().join("synthetic.txt");
        fs::write(&path, b"001A  \n").unwrap();
        let response: Value = serde_json::from_slice(
            &state
                .dispatch(
                    ConfigurationRequest::ChooseInput {
                        plan_ref,
                        trace_ref,
                    },
                    "test_1",
                    &|| Ok(Some(path.clone())),
                )
                .unwrap(),
        )
        .unwrap();
        let plan_ref = response["payload"]["plan_ref"].as_str().unwrap().to_owned();
        let ready = call(
            &mut state,
            ConfigurationRequest::Prepare {
                plan_ref: plan_ref.clone(),
            },
        );
        assert_eq!(ready["payload"]["ready"], true);
        let captured = state
            .plan
            .as_ref()
            .unwrap()
            .prepared
            .as_ref()
            .unwrap()
            .clone();
        fs::remove_file(directory.path().join("schemas/SYNTHETIC/v000/flow.json")).unwrap();
        let next = state.synthetic_ref(1);
        call(
            &mut state,
            ConfigurationRequest::Select { schema_ref: next },
        );
        assert!(state.plan.is_none());
        assert_eq!(captured.raw.schema_version, "v000");
        assert_eq!(
            captured.request.schema_key.version,
            SchemaVersion("v000".into())
        );
        assert_eq!(captured.request.mode, ValidationMode::LocalOnly);
        assert!(
            matches!(&captured.request.scope,ValidationScope::Trace(input) if input.source==InputSource::Path(path.clone()))
        );
        assert_eq!(
            schema_fingerprint(&captured.raw).unwrap().to_string(),
            ready["payload"]["schema_hash"]
        );
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::Prepare { plan_ref },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::StaleContext)
        );
        assert_eq!(fs::read(&path).unwrap(), b"001A  \n");
    }

    #[test]
    fn full_preparation_uses_all_required_inputs_and_never_downgrades_to_local_only() {
        let (directory, mut state) = fixture_model(1, full_schema::raw());
        let reference = state.synthetic_ref(0);
        call(
            &mut state,
            ConfigurationRequest::Select {
                schema_ref: reference,
            },
        );
        let selected = state.selected.as_ref().unwrap().reference.clone();
        let draft = call(
            &mut state,
            ConfigurationRequest::CreatePlan {
                configuration_ref: selected.clone(),
                mode: ValidationMode::Full,
                trace_ref: None,
            },
        );
        let mut plan_ref = draft["payload"]["plan_ref"].as_str().unwrap().to_owned();
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::Prepare {
                    plan_ref: plan_ref.clone()
                },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::InvalidState)
        );
        for index in 0..2 {
            let path = directory.path().join(format!("synthetic-{index}.txt"));
            fs::write(&path, b"01AAXX\n").unwrap();
            let trace_ref = format!("{selected}_trace_{index}");
            let response: Value = serde_json::from_slice(
                &state
                    .dispatch(
                        ConfigurationRequest::ChooseInput {
                            plan_ref,
                            trace_ref,
                        },
                        "test_1",
                        &|| Ok(Some(path.clone())),
                    )
                    .unwrap(),
            )
            .unwrap();
            plan_ref = response["payload"]["plan_ref"].as_str().unwrap().to_owned();
            if index == 0 {
                assert_eq!(
                    state.dispatch(
                        ConfigurationRequest::Prepare {
                            plan_ref: plan_ref.clone()
                        },
                        "test_1",
                        &no_picker
                    ),
                    Err(ErrorCode::InvalidState)
                );
            }
        }
        let response = call(&mut state, ConfigurationRequest::Prepare { plan_ref });
        assert_eq!(response["payload"]["mode"], "full");
        assert_eq!(response["payload"]["input_count"], "2");
        let prepared = state.plan.as_ref().unwrap().prepared.as_ref().unwrap();
        assert!(
            matches!(&prepared.request.scope,ValidationScope::Flow(flow) if flow.traces.iter().map(|t|t.trace_id.0.as_str()).collect::<Vec<_>>()==["S","T"])
        );
        // P5-10: progress names traces with the descriptor handles, in scope order.
        assert_eq!(
            prepared.trace_refs,
            [format!("{selected}_trace_0"), format!("{selected}_trace_1")]
        );
    }

    /// Prepare a real Full plan through the native broker, assigning the
    /// synthetic `S` and `T` inputs in schema order, and return its plan_ref.
    fn prepared_full_plan(
        state: &mut Configuration,
        directory: &std::path::Path,
        data: [&[u8]; 2],
    ) -> String {
        let reference = state.synthetic_ref(0);
        call(
            state,
            ConfigurationRequest::Select {
                schema_ref: reference,
            },
        );
        let selected = state.selected.as_ref().unwrap().reference.clone();
        let draft = call(
            state,
            ConfigurationRequest::CreatePlan {
                configuration_ref: selected.clone(),
                mode: ValidationMode::Full,
                trace_ref: None,
            },
        );
        let mut plan_ref = draft["payload"]["plan_ref"].as_str().unwrap().to_owned();
        for (index, bytes) in data.into_iter().enumerate() {
            let path = directory.join(format!("bridge-{index}.txt"));
            fs::write(&path, bytes).unwrap();
            let response: Value = serde_json::from_slice(
                &state
                    .dispatch(
                        ConfigurationRequest::ChooseInput {
                            plan_ref,
                            trace_ref: format!("{selected}_trace_{index}"),
                        },
                        "choose",
                        &|| Ok(Some(path.clone())),
                    )
                    .unwrap(),
            )
            .unwrap();
            plan_ref = response["payload"]["plan_ref"].as_str().unwrap().to_owned();
        }
        let prepared = call(
            state,
            ConfigurationRequest::Prepare {
                plan_ref: plan_ref.clone(),
            },
        );
        assert_eq!(prepared["payload"]["mode"], "full");
        plan_ref
    }

    /// P4-11 acceptance through the bridge dispatcher: a prepared Full plan
    /// starts one Full run whose terminal outcome equals a direct call to the
    /// public service on the same captured request. A mode mismatch is
    /// rejected before any worker exists, in both directions.
    #[test]
    fn full_bridge_runs_prepared_flow_once_and_matches_direct_service_outcome() {
        use crate::jobs::JobRequest;
        for (data, status, completeness) in [
            (
                [&b"01AAOK\n"[..], &b"11AAOK\n"[..]],
                "completed_valid",
                "complete",
            ),
            (
                [&b"01AANO\n02BBOK\n"[..], &b"11AAOK\n12BBOK\n"[..]],
                "completed_invalid",
                "complete",
            ),
            // Malformed related context: Unknown keeps the run Partial.
            (
                [&b"01AAOK\n"[..], &b"bad\n11BBOK\n"[..]],
                "completed_invalid",
                "partial",
            ),
        ] {
            let (directory, mut state) = fixture_model(1, full_schema::raw());
            let plan = prepared_full_plan(&mut state, directory.path(), data);
            assert_eq!(
                state.job(
                    JobRequest::Start {
                        plan: plan.clone(),
                        mode: ValidationMode::LocalOnly
                    },
                    "start_local"
                ),
                Err(ErrorCode::InvalidState)
            );
            let idle: Value =
                serde_json::from_slice(&state.job(JobRequest::State { run: None }, "s").unwrap())
                    .unwrap();
            assert_eq!(idle["payload"]["state"], "idle", "no downgraded run");
            let run: Value = serde_json::from_slice(
                &state
                    .job(
                        JobRequest::Start {
                            plan: plan.clone(),
                            mode: ValidationMode::Full,
                        },
                        "start_full",
                    )
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(run["payload"]["run_id"], "1");
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            let terminal = loop {
                let bytes = state.job(JobRequest::State { run: None }, "state").unwrap();
                let response: Value = serde_json::from_slice(&bytes).unwrap();
                if response["payload"]["state"] == "terminal" {
                    break response["payload"].clone();
                }
                assert!(std::time::Instant::now() < deadline);
                std::thread::yield_now();
            };
            assert_eq!(terminal["mode"], "full");
            assert_eq!(terminal["plan_ref"], plan);
            assert_eq!(terminal["outcome"]["status"], status);
            assert_eq!(terminal["outcome"]["completeness"], completeness);
            assert_eq!(terminal["outcome"]["truncated"], false);
            assert_eq!(terminal["outcome"]["report_available"], true);
            assert!(
                !terminal
                    .to_string()
                    .contains(directory.path().to_str().unwrap())
            );
            // Direct invocation of the same public service on the captured intent.
            let intent = state.plan.as_ref().unwrap().prepared.clone().unwrap();
            let mut repository = InMemorySchemaRepository::new();
            repository.insert((*intent.raw).clone()).unwrap();
            let service = ValidationService::new(Arc::new(SchemaRegistry::new(
                Arc::new(repository),
                SchemaCompiler,
                RawResolvedEncoding::Utf8,
            )))
            .with_reference_data(
                intent.source.references(),
                DatasetPreparationPolicy::ContinueWithAvailableEvidence,
            );
            let direct = service
                .validate_with_typed_parameters(
                    intent.request.clone(),
                    intent.parameters.clone(),
                    &mut JsonlSink::new(Vec::new()),
                    &mut |_| {},
                    &CancellationToken::default(),
                )
                .unwrap();
            assert_eq!(
                serde_json::to_value(direct.status).unwrap(),
                terminal["outcome"]["status"]
            );
            assert_eq!(
                serde_json::to_value(direct.summary.completeness()).unwrap(),
                terminal["outcome"]["completeness"]
            );
        }
    }

    /// U-CAD-03: a CAD schema is refused by the ordinary plan compiler, so the
    /// namespace preflight resolves the catalog entry as a historical
    /// snapshot and binds the values through the core, on the verified archive.
    #[test]
    fn history_namespace_preflight_resolves_the_catalog_schema_as_history() {
        use crate::history::preflight::{
            PreflightRequest as P,
            fixture::{KEY_ID, Picks, files},
        };
        let files = files();
        let picks = Picks {
            key: Some(files.key.clone()),
            archive: Some(files.archive.clone()),
        };
        let pre = |state: &mut Configuration, request| {
            state
                .history_preflight(request, "t", &picks)
                .map(|bytes| serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
        };
        let mut raw = history_schema::raw();
        raw["flow_id"] = json!("SYNTHETIC");
        let (_directory, mut state) = fixture_model(1, raw);
        let schema_ref = state.synthetic_ref(0);
        // D-07 (M-FLUSSI-02): Analisi can select it; LocalOnly compiles it
        // through the historical producer path, Full stays historical.
        assert!(
            state
                .dispatch(
                    ConfigurationRequest::Select {
                        schema_ref: schema_ref.clone()
                    },
                    "t",
                    &no_picker
                )
                .is_ok()
        );
        let declared = pre(
            &mut state,
            P::Parameters {
                schema_ref: schema_ref.clone(),
            },
        )
        .unwrap();
        let ids: Vec<_> = declared["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    p["parameter_id"].clone(),
                    p["value_kind"].clone(),
                    p["namespace"].clone(),
                )
            })
            .collect();
        // Only the unit names the history line; the period belongs to a run.
        assert_eq!(
            ids,
            [
                (json!("sending_ulss"), json!("text"), json!(true)),
                (json!("year"), json!("integer"), json!(false)),
                (json!("quarter"), json!("integer"), json!(false))
            ]
        );
        pre(
            &mut state,
            P::ChooseKey {
                key_id: KEY_ID.into(),
            },
        )
        .unwrap();
        let archive_ref = pre(&mut state, P::ChooseArchive).unwrap()["archive"]["archive_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        let values = |unit: &str, year: &str, quarter: &str| {
            BTreeMap::from([
                (
                    "sending_ulss".to_owned(),
                    JoinParameterValue::Text(unit.into()),
                ),
                (
                    "year".to_owned(),
                    JoinParameterValue::Integer(year.parse().unwrap()),
                ),
                (
                    "quarter".to_owned(),
                    JoinParameterValue::Integer(quarter.parse().unwrap()),
                ),
            ])
        };
        let check = |schema_ref: &str, archive_ref: &str, id: &str, values| P::Namespace {
            schema_ref: schema_ref.into(),
            archive_ref: archive_ref.into(),
            submission_id: id.into(),
            values,
        };
        let found = pre(
            &mut state,
            check(&schema_ref, &archive_ref, "T1", values("501", "2026", "1")),
        )
        .unwrap();
        assert_eq!(
            found,
            json!({"schemaVersion":1,"preflight":{"schemaVersion":2,"archive_ref":archive_ref,
                "kind":"snapshot","base_generation":null,"year":2026,"quarter":1,"month":null},
                "rejection":null})
        );
        assert!(
            !found
                .to_string()
                .contains(files.dir.path().to_str().unwrap())
        );
        // Bindings the core refuses, with its own rules: a unit outside the
        // declared domain, a quarter out of range, a missing value, a value
        // beyond i64, a submission ID with surrounding space.
        let mut missing = values("501", "2026", "1");
        missing.remove("quarter");
        for (values, id, reason) in [
            (values("599", "2026", "1"), "T1", "invalid_binding"),
            (values("501", "2026", "5"), "T1", "invalid_binding"),
            (missing, "T1", "invalid_binding"),
            (
                values("501", "99999999999999999999", "1"),
                "T1",
                "invalid_binding",
            ),
            (values("501", "2026", "1"), " T1", "invalid_request"),
        ] {
            assert_eq!(
                pre(&mut state, check(&schema_ref, &archive_ref, id, values)).unwrap()["rejection"],
                reason
            );
        }
        for (schema, archive) in [
            ("other_schema_0", archive_ref.as_str()),
            (schema_ref.as_str(), &"f".repeat(32)),
        ] {
            assert_eq!(
                pre(
                    &mut state,
                    check(schema, archive, "T1", values("501", "2026", "1"))
                )
                .err(),
                Some(ErrorCode::StaleContext)
            );
        }

        // An ordinary Full schema has no historical profile.
        let (_directory, mut other) = fixture_model(1, full_schema::raw());
        let schema_ref = other.synthetic_ref(0);
        assert_eq!(
            pre(
                &mut other,
                P::Parameters {
                    schema_ref: schema_ref.clone()
                }
            )
            .unwrap(),
            json!({"schemaVersion":1,"schema_ref":schema_ref,"kind":null,"parameters":null,"rejection":"not_historical"})
        );
        pre(
            &mut other,
            P::ChooseKey {
                key_id: KEY_ID.into(),
            },
        )
        .unwrap();
        let archive_ref = pre(&mut other, P::ChooseArchive).unwrap()["archive"]["archive_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(
            pre(
                &mut other,
                check(&schema_ref, &archive_ref, "T1", BTreeMap::new())
            )
            .unwrap()["rejection"],
            "not_historical"
        );
    }

    /// Codex U-CAD-03 R1-01: the file loaded as persistence key never becomes
    /// an ordinary input, in either order and through no alias, and is
    /// refused before any ordinary read (no preview, no plan, no run).
    #[test]
    fn the_key_file_is_never_an_ordinary_input() {
        use crate::history::preflight::{
            PreflightRequest as P,
            fixture::{KEY_ID, Picks, files},
        };
        use crate::jobs::JobRequest;
        let files = files();
        let load = |state: &mut Configuration, key: &std::path::Path| -> Value {
            let picks = Picks {
                key: Some(key.to_owned()),
                archive: None,
            };
            let bytes = state
                .history_preflight(
                    P::ChooseKey {
                        key_id: KEY_ID.into(),
                    },
                    "t",
                    &picks,
                )
                .unwrap();
            serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone()
        };
        let choose =
            |state: &mut Configuration, plan: &str, trace: &str, path: &std::path::Path| {
                let path = path.to_owned();
                state
                    .dispatch(
                        ConfigurationRequest::ChooseInput {
                            plan_ref: plan.into(),
                            trace_ref: trace.into(),
                        },
                        "choose",
                        &move || Ok(Some(path.clone())),
                    )
                    .map(|bytes| {
                        serde_json::from_slice::<Value>(&bytes).unwrap()["payload"]["plan_ref"]
                            .as_str()
                            .unwrap()
                            .to_owned()
                    })
            };

        // Key first: the key and its aliases are refused as input.
        let (_directory, mut state) = fixture(1);
        assert_eq!(load(&mut state, &files.key)["rejection"], Value::Null);
        let (plan, trace) = local_plan(&mut state);
        // The core refuses a key with two links at load, not a link made
        // later: a hard link is an alias on Windows too (R3-02). The list is
        // built per target, so no binding is mutable only on Unix (R2-02).
        let hard = files.dir.path().join("hard-alias");
        fs::hard_link(&files.key, &hard).unwrap();
        #[cfg(not(unix))]
        let aliases = [files.key.clone(), hard];
        #[cfg(unix)]
        let aliases = {
            let soft = files.dir.path().join("soft-alias");
            std::os::unix::fs::symlink(&files.key, &soft).unwrap();
            [files.key.clone(), soft, hard]
        };
        for alias in &aliases {
            assert_eq!(
                choose(&mut state, &plan, &trace, alias),
                Err(ErrorCode::InvalidState)
            );
        }
        let current = state.plan.as_ref().unwrap();
        assert_eq!(current.reference, plan);
        assert!(current.inputs.iter().all(Option::is_none));
        // A rejected key choice and a successful one both drop the loaded
        // key, never the protection of a file once loaded as key (R2-01).
        let missing = files.dir.path().join("missing.key");
        let rejected = load(&mut state, &missing);
        assert_eq!(rejected["rejection"], "key_unavailable");
        assert_eq!(rejected["key"], Value::Null);
        let other = files.key_file("other", crate::history::preflight::fixture::KEY);
        assert_eq!(load(&mut state, &other)["rejection"], Value::Null);
        for path in [&files.key, &other] {
            assert_eq!(
                choose(&mut state, &plan, &trace, path),
                Err(ErrorCode::InvalidState)
            );
        }
        // An input that becomes an alias of the key after it was prepared is
        // refused right before the run.
        #[cfg(unix)]
        {
            let input = files.dir.path().join("input.txt");
            fs::write(&input, b"001A  \n").unwrap();
            let plan = choose(&mut state, &plan, &trace, &input).unwrap();
            call(
                &mut state,
                ConfigurationRequest::Prepare {
                    plan_ref: plan.clone(),
                },
            );
            fs::remove_file(&input).unwrap();
            std::os::unix::fs::symlink(&files.key, &input).unwrap();
            assert_eq!(
                state.job(
                    JobRequest::Start {
                        plan,
                        mode: ValidationMode::LocalOnly
                    },
                    "start"
                ),
                Err(ErrorCode::InvalidState)
            );
        }

        // Input first: a prepared input is refused as key, and so is the
        // input of a run already executed, after the plan moved on.
        let (_directory, mut state) = fixture(1);
        let data = files.key_file("data", b"001A  \n001A  \n001A  \n001A  \n001A");
        let (plan, trace) = local_plan(&mut state);
        let plan = choose(&mut state, &plan, &trace, &data).unwrap();
        call(
            &mut state,
            ConfigurationRequest::Prepare {
                plan_ref: plan.clone(),
            },
        );
        let refused = load(&mut state, &data);
        assert_eq!(
            refused,
            json!({"schemaVersion":1,"key":null,"archive":null,"rejection":"key_is_input"})
        );
        state
            .job(
                JobRequest::Start {
                    plan,
                    mode: ValidationMode::LocalOnly,
                },
                "start",
            )
            .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let run = loop {
            let bytes = state.job(JobRequest::State { run: None }, "state").unwrap();
            let response: Value = serde_json::from_slice(&bytes).unwrap();
            if response["payload"]["state"] == "terminal" {
                break response["payload"]["run"].clone();
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        };
        local_plan(&mut state);
        assert!(
            state
                .plan
                .as_ref()
                .unwrap()
                .inputs
                .iter()
                .all(Option::is_none)
        );
        assert_eq!(load(&mut state, &data)["rejection"], "key_is_input");
        // An unrelated key file is still accepted (a fresh one: the hard link
        // made above keeps `files.key` unloadable, as the core requires).
        let fresh = files.key_file("fresh", crate::history::preflight::fixture::KEY);
        assert_eq!(load(&mut state, &fresh)["rejection"], Value::Null);

        // R3-01: no export writes over a file loaded as key, as report or as
        // summary sidecar, even when prepared before the key was loaded, and
        // after another key replaced it.
        struct Save(std::cell::RefCell<Option<std::path::PathBuf>>);
        impl crate::exports::ExportDialogs for Save {
            fn save(&self, _: &str) -> Result<Option<std::path::PathBuf>, ErrorCode> {
                Ok(self.0.borrow_mut().take())
            }
            fn confirm(&self, _: &str, _: &str) -> Result<bool, ErrorCode> {
                Ok(true)
            }
        }
        let export = |state: &mut Configuration,
                      operation: &str,
                      payload: Value,
                      save: Option<&std::path::Path>| {
            let dialogs = Save(std::cell::RefCell::new(save.map(ToOwned::to_owned)));
            let request =
                crate::exports::ExportRequest::decode(operation, payload.as_object().unwrap())
                    .unwrap();
            let bytes = state.export(request, "export", &dialogs).unwrap();
            serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone()
        };
        let about = export(
            &mut state,
            "report_about",
            json!({"schemaVersion":1,"run":run}),
            None,
        );
        let prepare = |state: &mut Configuration, path: &std::path::Path| {
            export(
                state,
                "export_prepare",
                json!({"schemaVersion":1,"report_ref":about["report_ref"],"format":"jsonl"}),
                Some(path),
            )
        };
        let rejected =
            json!({"schemaVersion":1,"state":"rejected","reason":"destination_not_allowed"});
        let key = crate::history::preflight::fixture::KEY;
        // Prepared first, then the destination is loaded as key: execute fails.
        let late = files.key_file_named("late", "hmac.jsonl", key);
        let ready = prepare(&mut state, &late);
        assert_eq!(ready["state"], "ready", "{ready}");
        assert_eq!(load(&mut state, &late)["rejection"], Value::Null);
        let reference = json!({"schemaVersion":1,"export_ref":ready["export_ref"]});
        assert_eq!(
            export(&mut state, "export_execute", reference.clone(), None)["state"],
            "writing"
        );
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let receipt = loop {
            let receipt = export(&mut state, "export_state", reference.clone(), None);
            if receipt["state"] != "writing" {
                break receipt;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        };
        assert_eq!(receipt["state"], "failed", "{receipt}");
        assert_eq!(receipt["published_roles"], json!([]));
        // A key that is the summary sidecar of the chosen report.
        let side = files.key_file_named("side", "r.jsonl.summary.json", key);
        assert_eq!(load(&mut state, &side)["rejection"], Value::Null);
        let report = side.with_file_name("r.jsonl");
        assert_eq!(prepare(&mut state, &report), rejected);
        assert!(!report.exists());
        // The earlier key, no longer loaded, is still refused at prepare.
        assert_eq!(prepare(&mut state, &late), rejected);
        for secret in [&late, &side] {
            assert_eq!(fs::read(secret).unwrap(), key);
        }

        // R4-01: while an export worker may still write, no key is chosen,
        // so its destination can never become a key it then replaces. The
        // block ends with the export, whether it completes or is cancelled.
        let running = files.key_file_named("running", "hmac.jsonl", key);
        let choose_key = |state: &mut Configuration, path: &std::path::Path| {
            let picks = Picks {
                key: Some(path.to_owned()),
                archive: None,
            };
            state.history_preflight(
                P::ChooseKey {
                    key_id: KEY_ID.into(),
                },
                "t",
                &picks,
            )
        };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let finish = |state: &mut Configuration, reference: &Value| loop {
            let receipt = export(state, "export_state", reference.clone(), None);
            if receipt["state"] != "writing" {
                break receipt;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        };
        // Cancelled first, so the file is still the 32 key bytes; then a
        // completed export, which replaces a file that never became a key.
        for cancel in [true, false] {
            let ready = prepare(&mut state, &running);
            assert_eq!(ready["state"], "ready", "{ready}");
            let (release, hold) = std::sync::mpsc::channel();
            state.jobs.exports_mut().hold = Some(hold);
            let reference = json!({"schemaVersion":1,"export_ref":ready["export_ref"]});
            let started = export(&mut state, "export_execute", reference.clone(), None);
            assert_eq!(started["state"], "writing");
            assert_eq!(choose_key(&mut state, &running), Err(ErrorCode::Busy));
            if cancel {
                let asked = export(&mut state, "export_cancel", reference.clone(), None);
                assert_eq!(asked["disposition"], "requested");
                // Cancel requested, worker still alive: still busy.
                assert_eq!(choose_key(&mut state, &running), Err(ErrorCode::Busy));
            }
            release.send(()).unwrap();
            let receipt = finish(&mut state, &reference);
            let expected = if cancel { "cancelled" } else { "succeeded" };
            assert_eq!(receipt["state"], expected, "{receipt}");
            if cancel {
                assert_eq!(fs::read(&running).unwrap(), key);
            }
        }
        // No permanent block: once the export is over a key is chosen again.
        let after = files.key_file("after", key);
        let loaded = choose_key(&mut state, &after).unwrap();
        let loaded = serde_json::from_slice::<Value>(&loaded).unwrap()["payload"].clone();
        assert_eq!(loaded["rejection"], Value::Null, "{loaded}");
    }

    #[test]
    fn typed_parameter_domains_reuse_core_validation_and_keep_large_integers_exact() {
        let mut raw = full_schema::raw();
        raw["parameters"] = json!([{"id":"unit","type":"string","allowed_values":["A","B"]},
            {"id":"large","type":"integer","min":-2,"max":99999999999999999999_u128}]);
        raw["traces"][0]["joins"][0]["namespace_parameters"] = json!(["unit"]);
        let (directory, mut state) = fixture_model(1, raw);
        let (plan_ref, trace_ref) = local_plan(&mut state);
        let path = directory.path().join("synthetic.txt");
        fs::write(&path, b"01AAXX\n").unwrap();
        let result: Value = serde_json::from_slice(
            &state
                .dispatch(
                    ConfigurationRequest::ChooseInput {
                        plan_ref,
                        trace_ref,
                    },
                    "test_1",
                    &|| Ok(Some(path.clone())),
                )
                .unwrap(),
        )
        .unwrap();
        let old_ref = result["payload"]["plan_ref"].as_str().unwrap().to_owned();
        let configuration = state.selected.as_ref().unwrap().reference.clone();
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::SetParameter {
                    plan_ref: old_ref.clone(),
                    parameter_ref: format!("{configuration}_parameter_0"),
                    value: JoinParameterValue::Text("unknown".into())
                },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::InvalidState)
        );
        let result = call(
            &mut state,
            ConfigurationRequest::SetParameter {
                plan_ref: old_ref.clone(),
                parameter_ref: format!("{configuration}_parameter_0"),
                value: JoinParameterValue::Text("A".into()),
            },
        );
        let reference = result["payload"]["plan_ref"].as_str().unwrap().to_owned();
        assert_ne!(reference, old_ref);
        let value: IntegerLiteral = "18446744073709551615".parse().unwrap();
        let result = call(
            &mut state,
            ConfigurationRequest::SetParameter {
                plan_ref: reference,
                parameter_ref: format!("{configuration}_parameter_1"),
                value: JoinParameterValue::Integer(value.clone()),
            },
        );
        let reference = result["payload"]["plan_ref"].as_str().unwrap().to_owned();
        call(
            &mut state,
            ConfigurationRequest::Prepare {
                plan_ref: reference.clone(),
            },
        );
        assert_eq!(
            state
                .plan
                .as_ref()
                .unwrap()
                .prepared
                .as_ref()
                .unwrap()
                .parameters["large"],
            JoinParameterValue::Integer(value)
        );
        fs::remove_file(path).unwrap();
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::Prepare {
                    plan_ref: reference
                },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::TechnicalFailure)
        );
        assert!(state.plan.as_ref().unwrap().prepared.is_none());
        let draft = call(
            &mut state,
            ConfigurationRequest::CreatePlan {
                configuration_ref: configuration.clone(),
                mode: ValidationMode::Full,
                trace_ref: None,
            },
        );
        let mut plan_ref = draft["payload"]["plan_ref"].as_str().unwrap().to_owned();
        let mut paths = Vec::new();
        for index in 0..2 {
            let path = directory
                .path()
                .join(format!("missing-parameter-{index}.txt"));
            fs::write(&path, b"01AAXX\n").unwrap();
            let response: Value = serde_json::from_slice(
                &state
                    .dispatch(
                        ConfigurationRequest::ChooseInput {
                            plan_ref,
                            trace_ref: format!("{configuration}_trace_{index}"),
                        },
                        "test_1",
                        &|| Ok(Some(path.clone())),
                    )
                    .unwrap(),
            )
            .unwrap();
            plan_ref = response["payload"]["plan_ref"].as_str().unwrap().to_owned();
            paths.push(path);
        }
        for path in paths {
            fs::remove_file(path).unwrap();
        }
        // Missing Full namespace wins over nonexistent files: no file probe ran first.
        assert_eq!(
            state.dispatch(
                ConfigurationRequest::Prepare { plan_ref },
                "test_1",
                &no_picker
            ),
            Err(ErrorCode::InvalidState)
        );
    }

    /// D09 through the configuration adapter: the per-user budget file is
    /// read at each start; invalid blocks, configured runs the Rust gate on
    /// the external bundle (filesystem reference source).
    #[test]
    fn budget_file_is_read_at_each_start_and_invalid_never_skips_the_gate() {
        use crate::{budget::FILE_NAME, jobs::JobRequest};
        let (directory, state) = fixture(1);
        let config = tempfile::tempdir().unwrap();
        let mut state = state.with_budget_directory(Some(config.path().to_owned()));
        let job = |state: &mut Configuration, request| -> Result<Value, ErrorCode> {
            state
                .job(request, "job")
                .map(|bytes| serde_json::from_slice::<Value>(&bytes).unwrap()["payload"].clone())
        };
        assert_eq!(
            job(&mut state, JobRequest::BudgetState).unwrap()["state"],
            "unconfigured"
        );
        let (plan, trace) = local_plan(&mut state);
        let input = directory.path().join("SYNTHETIC.txt");
        fs::write(&input, b"001A  \n").unwrap();
        let bytes = state
            .dispatch(
                ConfigurationRequest::ChooseInput {
                    plan_ref: plan,
                    trace_ref: trace,
                },
                "choose",
                &|| Ok(Some(input.clone())),
            )
            .unwrap();
        let plan = serde_json::from_slice::<Value>(&bytes).unwrap()["payload"]["plan_ref"]
            .as_str()
            .unwrap()
            .to_owned();
        call(
            &mut state,
            ConfigurationRequest::Prepare {
                plan_ref: plan.clone(),
            },
        );
        let start = |state: &mut Configuration| {
            state.job(
                JobRequest::Start {
                    plan: plan.clone(),
                    mode: ValidationMode::LocalOnly,
                },
                "start",
            )
        };
        // Invalid file: explicit state, the start is refused and no run exists.
        fs::write(config.path().join(FILE_NAME), b"{").unwrap();
        assert_eq!(
            job(&mut state, JobRequest::BudgetState).unwrap()["state"],
            "invalid"
        );
        assert_eq!(start(&mut state), Err(ErrorCode::InvalidState));
        assert_eq!(
            job(&mut state, JobRequest::State { run: None }).unwrap()["state"],
            "idle"
        );
        // A valid file edited afterwards applies to this start without restart.
        fs::write(
            config.path().join(FILE_NAME),
            br#"{"version":1,"measurement_source":"misura","input_bytes":1,"reference_bytes":5}"#,
        )
        .unwrap();
        assert_eq!(
            job(&mut state, JobRequest::BudgetState).unwrap(),
            json!({"schemaVersion":1,"state":"configured","input_bytes":"1","reference_bytes":"5"})
        );
        let run = crate::jobs::RunRef::decode(
            &serde_json::from_slice::<Value>(&start(&mut state).unwrap()).unwrap()["payload"],
        )
        .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let warned = loop {
            let gate = job(&mut state, JobRequest::Budget { run: run.clone() }).unwrap();
            if gate["state"] == "confirmation_required" {
                break gate;
            }
            assert!(std::time::Instant::now() < deadline, "{gate}");
            std::thread::yield_now();
        };
        assert_eq!(warned["audit"]["input_bytes"], "7");
        assert_eq!(warned["audit"]["reference_budget"], "5");
        assert_eq!(warned["audit"]["reference_budget_exceeded"], false);
        let handle = warned["confirmation_ref"].as_str().unwrap().to_owned();
        job(
            &mut state,
            JobRequest::Decide {
                run: run.clone(),
                handle,
                proceed: true,
            },
        )
        .unwrap();
        loop {
            let snapshot = job(&mut state, JobRequest::State { run: None }).unwrap();
            if snapshot["state"] == "terminal" {
                assert_eq!(snapshot["outcome"]["status"], "completed_valid");
                break;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert_eq!(
            job(&mut state, JobRequest::Budget { run }).unwrap()["state"],
            "proceeded"
        );
    }

    #[test]
    fn worker_accepts_only_prepared_local_plan_and_keeps_capture_when_form_changes() {
        use crate::jobs::JobRequest;
        let (directory, mut state) = fixture(2);
        let (plan, trace) = local_plan(&mut state);
        assert_eq!(
            state.job(
                JobRequest::Start {
                    plan: plan.clone(),
                    mode: ValidationMode::LocalOnly
                },
                "start"
            ),
            Err(ErrorCode::StaleContext)
        );
        let input = directory.path().join("SYNTHETIC.txt");
        fs::write(&input, b"001A  \n").unwrap();
        let bytes = state
            .dispatch(
                ConfigurationRequest::ChooseInput {
                    plan_ref: plan,
                    trace_ref: trace,
                },
                "choose",
                &|| Ok(Some(input.clone())),
            )
            .unwrap();
        let response: Value = serde_json::from_slice(&bytes).unwrap();
        let plan = response["payload"]["plan_ref"].as_str().unwrap().to_owned();
        call(
            &mut state,
            ConfigurationRequest::Prepare {
                plan_ref: plan.clone(),
            },
        );
        assert_eq!(
            state.job(
                JobRequest::Start {
                    plan: plan.clone(),
                    mode: ValidationMode::Full
                },
                "start"
            ),
            Err(ErrorCode::InvalidState)
        );
        state
            .job(
                JobRequest::Start {
                    plan: plan.clone(),
                    mode: ValidationMode::LocalOnly,
                },
                "start",
            )
            .unwrap();
        let next = state.synthetic_ref(1);
        call(
            &mut state,
            ConfigurationRequest::Select { schema_ref: next },
        );
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            let bytes = state.job(JobRequest::State { run: None }, "state").unwrap();
            let response: Value = serde_json::from_slice(&bytes).unwrap();
            if response["payload"]["state"] == "terminal" {
                assert_eq!(response["payload"]["plan_ref"], plan);
                assert_eq!(response["payload"]["outcome"]["status"], "completed_valid");
                break;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
    }
}

pub(crate) struct SelectedConfiguration {
    pub reference: String,
    /// The source the schema was read from: its reference data and audit go
    /// with every plan of this selection, whatever a later refresh finds.
    pub source: Arc<CatalogSource>,
    pub raw: RawFlowSchema,
    pub schema: Arc<CompiledFlowSchema>,
    pub schema_hash: Sha256Digest,
}

#[derive(Clone)]
struct ConfirmedInput {
    path: PathBuf,
    preview: InputPreview,
}

#[derive(Clone)]
struct DraftPlan {
    reference: String,
    configuration_ref: String,
    mode: ValidationMode,
    trace: Option<usize>,
    inputs: Vec<Option<ConfirmedInput>>,
    parameters: BTreeMap<String, JoinParameterValue>,
    prepared: Option<Arc<PreparedIntent>>,
}

/// Owned, immutable execution input. No record validation or output allocation here.
pub(crate) struct PreparedIntent {
    pub request: ValidationRequest,
    /// Plan trace handles (`configuration_page` `trace_ref`), one per trace of
    /// `request.scope` in the same order. The progress sample names the
    /// running trace with them, so the renderer resolves it through the
    /// descriptors it already holds instead of decoding an index (T-MIG-P5-10).
    pub trace_refs: Vec<String>,
    pub parameters: BTreeMap<String, JoinParameterValue>,
    pub raw: Arc<RawFlowSchema>,
    pub audit: BundleAudit,
    /// Source of `raw`: the run reads its reference data from it.
    pub source: Arc<CatalogSource>,
}

impl DraftPlan {
    fn assigned(&self) -> usize {
        self.inputs
            .iter()
            .filter(|input| {
                input
                    .as_ref()
                    .is_some_and(|i| !i.path.as_os_str().is_empty())
            })
            .count()
    }
    fn mode_name(&self) -> &'static str {
        match self.mode {
            ValidationMode::LocalOnly => "local_only",
            ValidationMode::Full => "full",
        }
    }
    fn dto(&self) -> Value {
        json!({"schemaVersion":1,"plan_ref":self.reference,"configuration_ref":self.configuration_ref,
            "mode":self.mode_name(),"assigned_input_count":self.assigned().to_string()})
    }
}

pub(crate) struct Configuration {
    // Shared with a run's soft-budget preflight (D09), which counts the
    // references of this very bundle on the worker thread.
    bundle: Arc<AnalysisBundle>,
    // Bumped by every successful refresh; part of every `schema_ref`, so a
    // reference from an older listing is stale, never another entry.
    catalog_generation: u64,
    // Identity of the listing when it was acquired (`listing_identity`).
    listing: Vec<ListingEntry>,
    // Rescans asked for so far, and the one whose listing is in use.
    scans: u64,
    published_scan: u64,
    // Rebuilds the catalog on refresh (D-11); `None` keeps the one given.
    loader: Option<Loader>,
    pub(crate) import: structural::Import,
    // Per-user application configuration directory (Tauri), where the
    // operator may place `resource-budget.json`; `None` means no budget.
    budget_directory: Option<PathBuf>,
    instance: String,
    generation: u64,
    selected: Option<SelectedConfiguration>,
    plan_number: u64,
    plan: Option<DraftPlan>,
    jobs: crate::jobs::Jobs,
    // Historical CAD candidate of this instance (U-CAD-02), shared with the
    // run worker that publishes it (U-CAD-05).
    history: Arc<std::sync::Mutex<crate::history::Candidates>>,
    // Key and archive checked for the historical CAD run (U-CAD-03).
    history_preflight: crate::history::preflight::Preflight,
    // Inputs and current historical run (U-CAD-05).
    history_inputs: crate::history::run::Inputs,
    history_run: Option<crate::history::run::Current>,
    // Read-only consultation of the committed history (U-CAD-07).
    history_reads: crate::history::read::Reads,
}

impl Configuration {
    pub(crate) fn cancel_on_close(&self) {
        self.jobs.cancel_on_close();
        self.history_reads.cancel_on_close();
    }

    pub(crate) fn job(
        &mut self,
        request: crate::jobs::JobRequest,
        request_id: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        // The historical run sees its job's terminal before any request can
        // acknowledge or replace that job (`Jobs::terminal`).
        if let Some(current) = &mut self.history_run {
            current.observe(&mut self.jobs);
        }
        match request {
            crate::jobs::JobRequest::Start { plan, mode } => {
                let intent = self
                    .plan
                    .as_ref()
                    .filter(|p| p.reference == plan)
                    .and_then(|p| p.prepared.clone())
                    .ok_or(ErrorCode::StaleContext)?;
                // P4-11: LocalOnly and Full both run the captured request
                // unchanged on the same worker. The requested mode must equal
                // the prepared one: a Full plan never downgrades to LocalOnly
                // (and vice versa), because scope, required inputs and the
                // Flow preflight were fixed by `plan_prepare` in Rust.
                if intent.request.mode != mode {
                    return Err(ErrorCode::InvalidState);
                }
                // M-FLUSSI-02: Full of a historical profile runs only on the
                // historical engine (`analysis_history_start`), never on the
                // ordinary one, which would read no history.
                if mode == ValidationMode::Full
                    && crate::history::run::traces(
                        (*intent.raw).clone(),
                        &intent.request.schema_key,
                    )?
                    .is_some()
                {
                    return Err(ErrorCode::InvalidState);
                }
                // U-CAD-03: an input may have become an alias of the key
                // after it was chosen; checked again right before the run.
                if crate::jobs::scope_paths(&intent.request.scope)
                    .iter()
                    .any(|path| self.history_preflight.is_key(path))
                {
                    return Err(ErrorCode::InvalidState);
                }
                let preflight = self.budget_preflight(false, &intent.source)?;
                self.jobs.start_budgeted(
                    &self.instance,
                    request_id,
                    plan,
                    intent.clone(),
                    intent.source.references(),
                    preflight,
                )
            }
            crate::jobs::JobRequest::BudgetState => ipc::response(
                request_id,
                crate::budget::BudgetConfig::load(self.budget_directory.as_deref()).dto(),
            ),
            request => self.jobs.dispatch(request, request_id),
        }
    }

    /// Query/page commands over the last published report; see `results.rs`.
    pub(crate) fn results(
        &mut self,
        request: crate::results::ResultsRequest,
        request_id: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.jobs.results(request, request_id)
    }
    /// Report provenance and native export; see `exports.rs`. Files loaded
    /// as persistence key are protected destinations too (R3-01).
    pub(crate) fn export(
        &mut self,
        request: crate::exports::ExportRequest,
        request_id: &str,
        dialogs: &dyn crate::exports::ExportDialogs,
    ) -> Result<Vec<u8>, ErrorCode> {
        let secrets = self.history_preflight.secrets();
        self.jobs.export(request, dialogs, request_id, secrets)
    }
    /// Historical CAD candidate state, abandon and approval; see
    /// `history.rs` and `history/approval.rs`. An approval runs its native
    /// dialogs here, on the GUI thread, with no lock held, then offers the
    /// plan to the worker and sends the decision.
    pub(crate) fn history(
        &mut self,
        request: crate::history::HistoryRequest,
        request_id: &str,
        dialogs: &dyn crate::exports::ExportDialogs,
    ) -> Result<Vec<u8>, ErrorCode> {
        use crate::history::{HistoryRequest, approval};
        let HistoryRequest::Approve {
            candidate,
            confirmation,
            format,
        } = &request
        else {
            return self
                .history
                .lock()
                .map_err(|_| ErrorCode::TechnicalFailure)?
                .dispatch(request, request_id);
        };
        let review = self
            .history
            .lock()
            .map_err(|_| ErrorCode::TechnicalFailure)?
            .awaiting(candidate, confirmation)?;
        let current = self.history_run.as_ref().ok_or(ErrorCode::InvalidState)?;
        let pending = current.pending()?;
        let (revision, base) = review.revisions();
        // Key files and attested documents: never a destination (R1-01).
        let protected: Vec<_> = (self.history_preflight.secrets().iter())
            .chain(self.history_preflight.evidence())
            .cloned()
            .collect();
        let prepared = approval::prepare(
            dialogs,
            &pending,
            &revision,
            base.as_deref(),
            *format,
            &protected,
        )?;
        let answer = |disposition: &str, slot: Value| {
            ipc::response(
                request_id,
                json!({"schemaVersion":1,"disposition":disposition,"candidate":slot}),
            )
        };
        let plan = match prepared {
            approval::Prepared::NotRequested(reason) => {
                let slot = self
                    .history
                    .lock()
                    .map_err(|_| ErrorCode::TechnicalFailure)?
                    .snapshot();
                return answer(reason, slot);
            }
            approval::Prepared::Ready(plan) => plan,
        };
        current.offer(Some(*plan))?;
        let mut slot = self
            .history
            .lock()
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        // The candidate may have changed during the dialogs (cancel, close):
        // the dispatch checks it again and the plan is withdrawn on refusal.
        if let Err(code) = slot.dispatch(request, request_id) {
            drop(slot);
            current.offer(None)?;
            return Err(code);
        }
        answer("requested", slot.snapshot())
    }
    /// Archive, key and namespace preflight; see `history/preflight.rs`. A
    /// namespace request names a catalog schema, acquired once here.
    pub(crate) fn history_preflight(
        &mut self,
        request: crate::history::preflight::PreflightRequest,
        request_id: &str,
        pickers: &dyn crate::history::preflight::Pickers,
    ) -> Result<Vec<u8>, ErrorCode> {
        let schema = match request.schema_ref() {
            None => None,
            Some(schema_ref) => {
                let (key, raw, _) = self.catalog_raw(schema_ref)?;
                Some((key, raw))
            }
        };
        // An export worker took its protected files at `export_execute`: a key
        // loaded while it writes could be its destination (Codex R4-01). The
        // gate is held through the dialog, so no export starts meanwhile.
        if matches!(
            request,
            crate::history::preflight::PreflightRequest::ChooseKey { .. }
        ) && self.jobs.export_writing()
        {
            return Err(ErrorCode::Busy);
        }
        // The historical run borrows the archive its key verified (U-CAD-05).
        self.publish_history_run()?;
        if matches!(
            request,
            crate::history::preflight::PreflightRequest::ChooseKey { .. }
                | crate::history::preflight::PreflightRequest::ChooseArchive
                | crate::history::preflight::PreflightRequest::CreateArchive { .. }
                | crate::history::preflight::PreflightRequest::BackupArchive { .. }
                | crate::history::preflight::PreflightRequest::RestoreArchive
                | crate::history::preflight::PreflightRequest::Flow { .. }
        ) && self.history_run.as_ref().is_some_and(|r| r.active())
        {
            return Err(ErrorCode::Busy);
        }
        // Every file this instance may already have read as data.
        let mut inputs = self.jobs.input_paths();
        if let Some(plan) = &self.plan {
            inputs.extend(plan.inputs.iter().flatten().map(|i| i.path.clone()));
        }
        inputs.extend(self.history_inputs.paths().cloned());
        let before = self.history_preflight.current_archive().map(str::to_owned);
        let answer = self
            .history_preflight
            .dispatch(request, request_id, pickers, schema, &inputs);
        // A diff belongs to the archive its key verified (U-CAD-07).
        if self.history_preflight.current_archive() != before.as_deref() {
            self.history_reads.reset();
        }
        answer
    }

    /// Read-only consultation of the committed history; see
    /// `history/read.rs`. A request that reads a line is bound here by the
    /// core, on the archive verified now.
    pub(crate) fn history_read(
        &mut self,
        request: crate::history::read::ReadRequest,
        request_id: &str,
        dialogs: &dyn crate::history::read::ReadDialogs,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.publish_history_run()?;
        let line = match (request.schema_ref(), request.line()) {
            (Some(schema_ref), Some((archive_ref, values))) => {
                let (key, raw, _) = self.catalog_raw(schema_ref)?;
                Some(
                    self.history_preflight
                        .line(archive_ref, &key, raw, values)?,
                )
            }
            _ => None,
        };
        // Every file this instance may have read, every key file, every
        // attested document: never an export destination. Files already
        // read keep the identity captured then (R1-01), so a rename cannot
        // free them; files only chosen so far are captured now.
        let mut chosen: Vec<_> = self.history_inputs.paths().cloned().collect();
        if let Some(plan) = &self.plan {
            chosen.extend(plan.inputs.iter().flatten().map(|i| i.path.clone()));
        }
        let protected: Vec<_> = self
            .jobs
            .read_inputs()
            .into_iter()
            .chain(
                chosen
                    .iter()
                    .map(|path| lintra::ProtectedInput::capture(path)),
            )
            .chain(self.history_preflight.secrets().iter().cloned())
            .chain(self.history_preflight.evidence().iter().cloned())
            .collect();
        let current = self.history_preflight.current_archive();
        self.history_reads
            .dispatch(request, request_id, line, current, dialogs, &protected)
    }
    /// Origins, omissions and consent of the next historical run
    /// (U-CAD-04); see `history/origins.rs`.
    pub(crate) fn history_origins(
        &mut self,
        request: crate::history::origins::OriginsRequest,
        request_id: &str,
        dialogs: &dyn crate::history::origins::EvidenceDialogs,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.publish_history_run()?;
        self.history_preflight
            .origins(request, request_id, dialogs, std::time::SystemTime::now())
    }

    /// Moves what the last historical run left open (missing origins, absent
    /// traces) into the origins of the verified archive, once.
    fn publish_history_run(&mut self) -> Result<(), ErrorCode> {
        if let Some(current) = &mut self.history_run {
            current.observe(&mut self.jobs);
            let live = self.history_preflight.is_current(current.archive_ref());
            current.publish(self.history_preflight.origins_slot(), live)?;
        }
        Ok(())
    }

    /// Inputs, start and state of the historical run; see `history/run.rs`.
    /// Inputs come from the native picker; a file loaded as key is refused
    /// before any read, as in `choose_input`.
    pub(crate) fn history_run(
        &mut self,
        request: crate::history::run::RunRequest,
        request_id: &str,
        choose: &dyn Fn() -> Result<Option<PathBuf>, ErrorCode>,
    ) -> Result<Vec<u8>, ErrorCode> {
        use crate::history::run::{self as run, RunRequest};
        self.publish_history_run()?;
        let schema = match request.schema_ref() {
            None => None,
            Some(schema_ref) => Some(self.catalog_raw(schema_ref)?),
        };
        let payload = match request {
            RunRequest::AnalysisStart { plan_ref } => {
                return self.start_analysis_history(request_id, plan_ref);
            }
            RunRequest::State => match &self.history_run {
                // Every field of `RunState::dto`, null (contract HISTORY.md).
                None => json!({"schemaVersion":1,"run":null,"archive_ref":null,"phase":null,
                    "rejection":null,"outcome":null,"decision":null,"approval":null,"terminal":null}),
                Some(current) => current.dto()?,
            },
            RunRequest::Traces { schema_ref } => {
                let (key, raw, _) = schema.ok_or(ErrorCode::StaleContext)?;
                let traces = run::traces(raw, &key)?;
                self.history_inputs.dto(&schema_ref, traces)
            }
            RunRequest::ChooseInput {
                schema_ref,
                trace_id,
            } => {
                let (key, raw, _) = schema.ok_or(ErrorCode::StaleContext)?;
                let traces = run::traces(raw, &key)?.ok_or(ErrorCode::InvalidState)?;
                if !traces.iter().any(|t| t.0 == trace_id) {
                    return Err(ErrorCode::StaleContext);
                }
                let Some(path) = choose()? else {
                    return ipc::response(
                        request_id,
                        json!({"schemaVersion":1,"schema_ref":schema_ref,"trace_id":trace_id,
                            "disposition":"cancelled","input":null}),
                    );
                };
                // U-CAD-03: the loaded persistence key is never read as data.
                if self.history_preflight.is_key(&path) {
                    return Err(ErrorCode::InvalidState);
                }
                let preview =
                    InputPreview::inspect(&path).map_err(|_| ErrorCode::TechnicalFailure)?;
                let dto = preview_dto(&preview);
                self.history_inputs
                    .of(&schema_ref)
                    .insert(trace_id.clone(), (path, preview));
                json!({"schemaVersion":1,"schema_ref":schema_ref,"trace_id":trace_id,
                    "disposition":"selected","input":dto})
            }
            RunRequest::Start {
                schema_ref,
                archive_ref,
                submission_id,
                values,
                policy,
            } => {
                let (key, raw, source) = schema.ok_or(ErrorCode::StaleContext)?;
                let traces = run::traces(raw.clone(), &key)?.ok_or(ErrorCode::InvalidState)?;
                let chosen = self.history_inputs.of(&schema_ref).clone();
                let (mut inputs, mut trace_refs, mut absent) = (Vec::new(), Vec::new(), Vec::new());
                for (index, id) in traces.iter().enumerate() {
                    match chosen.get(&id.0) {
                        Some((path, _)) => {
                            inputs.push(TraceValidationInput {
                                trace_id: id.clone(),
                                source: InputSource::Path(path.clone()),
                            });
                            trace_refs.push(format!("{schema_ref}_trace_{index}"));
                        }
                        None => absent.push(id.clone()),
                    }
                }
                return self.start_history_run(
                    request_id,
                    schema_ref,
                    key,
                    (raw, source),
                    (archive_ref, submission_id, values),
                    policy,
                    (inputs, trace_refs, absent),
                    None,
                );
            }
        };
        ipc::response(request_id, payload)
    }

    /// M-FLUSSI-02 (author, 16 December 2026): Full of a historical profile
    /// (CAD, SIOC) from Analisi, one workflow with every check of the shared
    /// engine. The flow's archive is resolved as Storico resolves it (D-09);
    /// every trace of the profile has its file (R1.6, already required by
    /// the plan's preparation); namespace and period are the plan's
    /// parameters; the submission ID is generated; the reference-data policy
    /// is Analisi's own. The run commits by itself only when the core offers
    /// a preview (`history/run.rs`, `commit_automatically`); any other outcome
    /// leaves the archive as it was. Answers as `history_run_start`.
    fn start_analysis_history(
        &mut self,
        request_id: &str,
        plan_ref: String,
    ) -> Result<Vec<u8>, ErrorCode> {
        let rejected = |reason: &str| {
            ipc::response(
                request_id,
                json!({"schemaVersion":2,"run":null,"rejection":reason}),
            )
        };
        let intent = self
            .plan
            .as_ref()
            .filter(|p| p.reference == plan_ref)
            .and_then(|p| p.prepared.clone())
            .ok_or(ErrorCode::StaleContext)?;
        let ValidationScope::Flow(flow) = &intent.request.scope else {
            return Err(ErrorCode::InvalidState);
        };
        let key = intent.request.schema_key.clone();
        let raw = (*intent.raw).clone();
        let traces = crate::history::run::traces(raw.clone(), &key)?;
        let Some(traces) = traces else {
            return rejected("not_historical");
        };
        if traces.len() != flow.traces.len() {
            return rejected("traces_required");
        }
        if self.history_run.as_ref().is_some_and(|r| r.active()) {
            return Err(ErrorCode::Busy);
        }
        self.publish_history_run()?;
        if let Err(reason) = self.history_preflight.resolve_active(&key) {
            return rejected(reason);
        }
        let archive_ref = self
            .history_preflight
            .current_archive()
            .ok_or(ErrorCode::InvalidState)?
            .to_owned();
        let Some(storico) = self
            .history_preflight
            .storico()
            .map(|s| s.join("approvazioni"))
        else {
            return rejected("account_unavailable");
        };
        if std::fs::create_dir_all(&storico).is_err() {
            return rejected("destination_not_allowed");
        }
        let submission_id = crate::history::preflight::analysis_submission(
            &key.flow_id.0,
            std::time::SystemTime::now(),
        )?;
        let mut secrets = self.history_preflight.secrets().to_vec();
        secrets.extend(self.history_preflight.evidence().iter().cloned());
        let automatic = crate::history::run::Automatic {
            folder: storico.join(&submission_id),
            secrets,
        };
        let inputs = (flow.traces.clone(), intent.trace_refs.clone(), Vec::new());
        self.start_history_run(
            request_id,
            plan_ref,
            key,
            (raw, intent.source.clone()),
            (archive_ref, submission_id, intent.parameters.clone()),
            DatasetPreparationPolicy::ContinueWithAvailableEvidence,
            inputs,
            Some(automatic),
        )
    }

    /// D09: the budget is read at each start, ordinary or historical. An
    /// invalid file blocks the start (never skipped); none means no soft check.
    fn budget_preflight(
        &self,
        historical: bool,
        source: &Arc<CatalogSource>,
    ) -> Result<Option<crate::jobs::Preflight>, ErrorCode> {
        Ok(
            match crate::budget::BudgetConfig::load(self.budget_directory.as_deref()) {
                crate::budget::BudgetConfig::Invalid => return Err(ErrorCode::InvalidState),
                crate::budget::BudgetConfig::Unconfigured => None,
                crate::budget::BudgetConfig::Configured(budget) => Some(crate::jobs::Preflight {
                    budget,
                    source: source.clone(),
                    historical,
                }),
            },
        )
    }

    /// Binds the run with the core preflight, then starts the worker on the
    /// single validation slot, for Storico (the operator approves) and for a
    /// Full run of Analisi (`automatic`, M-FLUSSI-02). A CAD snapshot run asks PROCEED first when
    /// traces are absent (U-CAD-04); a SIOC cross-run run requires every
    /// trace of its profile and has no consent or origin (U-NORM-04,
    /// DEC-SIOC-SCOPE-01): an absent trace is `traces_required`.
    #[allow(clippy::too_many_arguments)]
    fn start_history_run(
        &mut self,
        request_id: &str,
        schema_ref: String,
        key: SchemaKey,
        (raw, source): (RawFlowSchema, Arc<CatalogSource>),
        (archive_ref, submission_id, values): (
            String,
            String,
            BTreeMap<String, JoinParameterValue>,
        ),
        policy: DatasetPreparationPolicy,
        (inputs, trace_refs, mut absent): (Vec<TraceValidationInput>, Vec<String>, Vec<TraceId>),
        automatic: Option<crate::history::run::Automatic>,
    ) -> Result<Vec<u8>, ErrorCode> {
        use crate::history::run;
        if self.history_run.as_ref().is_some_and(|r| r.active()) {
            return Err(ErrorCode::Busy);
        }
        let rejected = |reason: &str| {
            ipc::response(
                request_id,
                json!({"schemaVersion":2,"run":null,"rejection":reason}),
            )
        };
        if inputs.is_empty() {
            return Err(ErrorCode::InvalidState);
        }
        // U-CAD-03: checked again right before the run, as `job` does.
        for path in inputs.iter().map(|input| {
            let InputSource::Path(path) = &input.source;
            path
        }) {
            if self.history_preflight.is_key(path) {
                return Err(ErrorCode::InvalidState);
            }
            InputPreview::inspect(path).map_err(|_| ErrorCode::TechnicalFailure)?;
        }
        if let Err(reason) = self.history_preflight.recovered(&key) {
            return rejected(reason);
        }
        let bound = match self.history_preflight.bind(
            &archive_ref,
            &key,
            raw.clone(),
            &values,
            &submission_id,
        )? {
            Ok(bound) => bound,
            Err(reason) => return rejected(reason),
        };
        let scope = run::scope(&key, &bound.parameters);
        absent.sort_by(|a, b| a.0.cmp(&b.0));
        // The core refuses a cross-run flow with a trace missing
        // (`MissingRequiredTrace`), by month or by quarter; say so before
        // reading any input.
        if bound.kind == crate::history::preflight::Kind::CrossRun && !absent.is_empty() {
            return rejected("traces_required");
        }
        let (period, attestations, consent) = match bound.period {
            crate::history::preflight::Period::Quarter { year, quarter } => {
                let period = (year, quarter);
                let origins = self.history_preflight.origins_slot();
                let attestations = origins.attestations(&archive_ref, &scope);
                let consent = origins.consent(&archive_ref, &scope);
                // The core refuses absent traces without the exact consent;
                // publish them first so the operator can give it (U-CAD-04),
                // and run nothing.
                if !absent.is_empty() && consent.as_ref().is_none_or(|c| c.traces() != absent) {
                    origins.publish(&archive_ref, &scope, period, Vec::new(), absent)?;
                    return rejected("consent_required");
                }
                // The consent covers exactly the absent traces; with none
                // absent the core would refuse any consent (`invalid_binding`),
                // so a PROCEED left by an earlier run of this scope does not
                // travel with a complete one.
                (
                    Some(period),
                    attestations,
                    consent.filter(|_| !absent.is_empty()),
                )
            }
            crate::history::preflight::Period::Month { .. } => (None, Vec::new(), None),
        };
        let intent = Arc::new(PreparedIntent {
            request: ValidationRequest {
                schema_key: key,
                scope: ValidationScope::Flow(FlowValidationInput { traces: inputs }),
                mode: ValidationMode::Full,
                options: ValidationOptions {
                    record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                    newline_policy: NewlinePolicy::AutoLfOrCrlf,
                    max_errors: None,
                },
            },
            trace_refs,
            parameters: values,
            raw: Arc::new(raw),
            audit: source.audit().clone(),
            source: source.clone(),
        });
        let launch = run::Launch {
            kind: bound.kind,
            intent: intent.clone(),
            repository: bound.repository,
            references: source.references(),
            policy,
            parameters: bound.parameters,
            submission_id,
            origins: attestations,
            consent,
            instance: self.instance.clone(),
            candidates: self.history.clone(),
            archive: bound.archive,
            automatic,
        };
        let preflight = self.budget_preflight(true, &source)?;
        let (work, current) = launch.work(&archive_ref, scope, period, absent);
        let mut started = None;
        let bytes = self.jobs.spawn(
            &self.instance,
            request_id,
            schema_ref,
            intent,
            preflight,
            work,
            |run| {
                started = Some(run.clone());
                ipc::response(
                    request_id,
                    json!({"schemaVersion":2,"run":run.dto(),"rejection":null}),
                )
            },
        )?;
        self.history_run = Some(current(started.ok_or(ErrorCode::TechnicalFailure)?));
        Ok(bytes)
    }
    /// Selected diagnostic and captured domains; see `results/detail.rs`.
    pub(crate) fn detail(
        &mut self,
        request: crate::results::DetailRequest,
        request_id: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.jobs.detail(request, request_id)
    }

    /// Directory of the soft-budget configuration (set from the Tauri path
    /// resolver in production, from a temporary directory in tests).
    pub(crate) fn with_budget_directory(mut self, directory: Option<PathBuf>) -> Self {
        self.budget_directory = directory;
        self
    }
    /// Per-account data root (U-OPS-03): spools of runs and diffs go to its
    /// `spool`, new archives to its `archives`, backups to its `backups`
    /// (U-OPS-06). `None` (root not provisioned)
    /// leaves them unset, and no run, diff or archive creation starts.
    pub(crate) fn with_account(mut self, account: Option<&crate::account::AccountData>) -> Self {
        if let Some(account) = account {
            self.jobs.set_spool_root(account.spool().to_owned());
            self.history_reads.spool_root = Some(account.spool().to_owned());
            self.history_preflight
                .set_archives(account.archives().to_owned());
            self.history_preflight
                .set_backups(account.backups().to_owned());
            self.history_preflight
                .set_storico(account.storico().to_owned());
        }
        self
    }
    /// Run whose report Rust holds as last published (tests only).
    #[cfg(test)]
    pub(crate) fn published_run(&mut self) -> Option<crate::jobs::RunRef> {
        self.jobs.published().map(|(run, _)| run)
    }
    /// Run spools under `root` instead of the system temporary directory
    /// (tests only, T-MIG-P7-05).
    #[cfg(test)]
    pub(crate) fn with_spool_root(mut self, root: PathBuf) -> Self {
        self.jobs.set_spool_root(root);
        self
    }

    /// The validation slot (tests only), to observe its worker.
    #[cfg(test)]
    pub(crate) fn jobs_mut(&mut self) -> &mut crate::jobs::Jobs {
        &mut self.jobs
    }

    /// Production catalog: DET A.1 levels 1–3 when one selects a bundle,
    /// otherwise the account's default pair (S-01), merged with the embedded
    /// snapshots (D-12). The same loader serves every refresh (D-11).
    pub(crate) fn resolve(
        account: Option<&crate::account::AccountData>,
    ) -> Result<Self, ErrorCode> {
        let fallback = account.map(|a| {
            let (schemas, references) = a.bundle();
            (schemas.to_owned(), references.to_owned())
        });
        let roots: structural::Roots = Arc::new(move || {
            let executable = std::env::current_exe()?;
            let selection = lintra::resolve_bundle_source(
                &BundleDirectories::default(),
                &SystemBundleEnvironment,
                &executable,
            )?;
            let external = selection
                .external_roots()
                .or(fallback.as_ref().map(|(s, r)| (s.as_path(), r.as_path())));
            Ok(external.map(|(s, r)| (s.to_owned(), r.to_owned())))
        });
        let source = roots.clone();
        let loader: Loader = Arc::new(move || {
            let pair = source()?;
            AnalysisBundle::merge(pair.as_ref().map(|(s, r)| (s.as_path(), r.as_path())), None)
        });
        let bundle = loader().map_err(|_| ErrorCode::TechnicalFailure)?;
        let mut configuration = Self::new(bundle)?;
        configuration.loader = Some(loader);
        configuration.import.roots = Some(roots);
        Ok(configuration)
    }

    /// Catalog rebuilt by `catalog_refresh` (tests only).
    #[cfg(test)]
    pub(crate) fn with_loader(mut self, loader: Loader) -> Self {
        self.loader = Some(loader);
        self
    }

    pub(crate) fn new(bundle: AnalysisBundle) -> Result<Self, ErrorCode> {
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| ErrorCode::TechnicalFailure)?;
        let instance = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok(Self {
            listing: listing_identity(&bundle),
            bundle: Arc::new(bundle),
            catalog_generation: 0,
            scans: 0,
            published_scan: 0,
            loader: None,
            import: Default::default(),
            budget_directory: None,
            instance,
            generation: 0,
            selected: None,
            plan_number: 0,
            plan: None,
            jobs: crate::jobs::Jobs::default(),
            history: Default::default(),
            history_preflight: Default::default(),
            history_inputs: Default::default(),
            history_run: None,
            history_reads: Default::default(),
        })
    }

    fn provenance(audit: &BundleAudit) -> Value {
        json!({"schemaVersion":1,"bundle_source":audit.source(),
            "bundle_version":audit.bundle_version(),"bundle_manifest_status":audit.manifest_status()})
    }

    fn schema_ref(&self, index: usize) -> String {
        format!(
            "{}_schema_{}_{index}",
            self.instance, self.catalog_generation
        )
    }

    /// `schema_ref` of the `n`-th SYNTHETIC entry, whatever precedes it in
    /// the merged catalog (tests only).
    #[cfg(test)]
    pub(crate) fn synthetic_ref(&self, n: usize) -> String {
        let index = (0..self.bundle.entries().len())
            .filter(|i| self.bundle.entries()[*i].key.flow_id.0 == "SYNTHETIC")
            .nth(n)
            .expect("synthetic entry");
        self.schema_ref(index)
    }

    fn catalog_ref(&self) -> String {
        format!("{}_catalog_{}", self.instance, self.catalog_generation)
    }

    fn page_end(offset: usize, count: usize) -> Result<usize, ErrorCode> {
        if offset > count {
            return Err(ErrorCode::InvalidMessage);
        }
        Ok(offset.saturating_add(PAGE_SIZE).min(count))
    }

    /// One page of the merged catalog (D-12, D-13): flows, then versions
    /// newest first; each row names its own source and whether it is the
    /// version proposed by default. `catalog_ref` changes with every refresh.
    fn catalog_page(&self, offset: usize) -> Result<Value, ErrorCode> {
        let entries = self.bundle.entries();
        let end = Self::page_end(offset, entries.len())?;
        let rows = (offset..end)
            .map(|index| {
                let entry = &entries[index];
                let source = self
                    .bundle
                    .source_at(index)
                    .ok_or(ErrorCode::TechnicalFailure)?;
                let default = self
                    .bundle
                    .default_version(&entry.key.flow_id.0)
                    .is_some_and(|v| v == entry.key.version.0);
                Ok(
                    json!({"schemaVersion":1,"schema_ref":self.schema_ref(index),
                "flow_id":entry.key.flow_id.0,"schema_version":entry.key.version.0,
                "trace_count":entry.traces.len().to_string(),"default":default,
                "provenance":Self::provenance(source.audit())}),
                )
            })
            .collect::<Result<Vec<_>, ErrorCode>>()?;
        Ok(
            json!({"schemaVersion":1,"offset":offset.to_string(),"entries":rows,
            "next_offset":(end<entries.len()).then(||end.to_string()),"catalog_ref":self.catalog_ref()}),
        )
    }

    /// Prepare a rescan of the schema sources (D-11): on entering Analisi, on
    /// «Aggiorna elenco», after an import.
    pub(crate) fn scan(&mut self, request_id: &str) -> Scan {
        self.scans += 1;
        Scan {
            request_id: request_id.to_owned(),
            number: self.scans,
            loader: self.loader.clone(),
        }
    }

    /// Put a scanned catalog in use; nothing is read from disk here. All or
    /// nothing: a source that failed leaves the previous catalog in place and
    /// the error is returned. A run in progress keeps the source its intent
    /// holds. The selection survives only if its key is still served by the
    /// same source with the same schema hash; otherwise it and its plan are
    /// dropped, so nothing points at a schema the catalog no longer offers.
    pub(crate) fn publish_scan(&mut self, scanned: Scanned) -> Result<Vec<u8>, ErrorCode> {
        let request_id = scanned.request_id;
        let Some(found) = scanned.found? else {
            return ipc::response(&request_id, self.refresh_dto(true));
        };
        // A scan overtaken by a later one never brings its listing back.
        if scanned.number < self.published_scan {
            return ipc::response(&request_id, self.refresh_dto(true));
        }
        let (bundle, identity) = *found;
        // The same entries in the same order, each from the same source with
        // the same schema as when the current listing was acquired: its
        // references stay valid, so a selection sent while Analisi rescans
        // (D-11) is never stale. Compared with the identity taken at
        // acquisition, never with the files read again now (Codex R1-03).
        // The new bundle is still taken, with its current reference data.
        let generation = if identity == self.listing {
            self.catalog_generation
        } else {
            self.catalog_generation
                .checked_add(1)
                .ok_or(ErrorCode::TechnicalFailure)?
        };
        let kept = self.selected.as_ref().is_some_and(|selected| {
            let key = SchemaKey {
                flow_id: FlowId(selected.raw.flow_id.clone()),
                version: SchemaVersion(selected.raw.schema_version.clone()),
            };
            let audit = selected.source.audit();
            let source = (
                audit.source().to_owned(),
                audit.bundle_version().map(str::to_owned),
            );
            identity.contains(&(key, Some(source), Some(selected.schema_hash.clone())))
        });
        if !kept {
            self.selected = None;
            self.plan = None;
        }
        self.bundle = Arc::new(bundle);
        self.listing = identity;
        self.catalog_generation = generation;
        self.published_scan = scanned.number;
        ipc::response(&request_id, self.refresh_dto(kept))
    }

    fn refresh_dto(&self, kept: bool) -> Value {
        json!({"schemaVersion":1,"catalog_ref":self.catalog_ref(),
            "selection_kept":kept && self.selected.is_some()})
    }

    /// One raw acquisition of the catalog entry `schema_ref` names, with the
    /// source it comes from.
    fn catalog_raw(
        &self,
        schema_ref: &str,
    ) -> Result<(SchemaKey, RawFlowSchema, Arc<CatalogSource>), ErrorCode> {
        let index = (0..self.bundle.entries().len())
            .find(|index| self.schema_ref(*index) == schema_ref)
            .ok_or(ErrorCode::StaleContext)?;
        let key = self.bundle.entries()[index].key.clone();
        let source = self
            .bundle
            .source_at(index)
            .ok_or(ErrorCode::TechnicalFailure)?
            .clone();
        let raw = source
            .repository()
            .load_raw(&key)
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        Ok((key, raw, source))
    }

    fn prepare_selection(&self, schema_ref: &str) -> Result<SelectedConfiguration, ErrorCode> {
        let (key, raw, source) = self.catalog_raw(schema_ref)?;
        let generation = self
            .generation
            .checked_add(1)
            .ok_or(ErrorCode::TechnicalFailure)?;
        // One acquired raw snapshot drives compilation, metadata, hash and later plans.
        let mut repository = InMemorySchemaRepository::new();
        repository
            .insert(raw.clone())
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        let registry = SchemaRegistry::new(
            Arc::new(repository),
            SchemaCompiler,
            RawResolvedEncoding::Utf8,
        );
        // A historical profile (CAD, SIOC) compiles through its historical
        // producer path, the one its LocalOnly and historical runs use (D-07).
        let resolved = registry
            .resolve_local_only(&key)
            .map_err(|_| ErrorCode::TechnicalFailure)?;
        Ok(SelectedConfiguration {
            reference: format!("{}_config_{generation}", self.instance),
            source,
            raw,
            schema: resolved.schema().clone(),
            schema_hash: resolved.schema_hash().clone(),
        })
    }

    fn selection_dto(&self, selected: &SelectedConfiguration) -> Value {
        let mut dto = json!({"schemaVersion":1,"configuration_ref":selected.reference,
            "flow_id":selected.raw.flow_id,"schema_version":selected.raw.schema_version,
            "schema_hash":selected.schema_hash.to_string(),"encoding":"utf8",
            "trace_count":selected.schema.traces().len().to_string(),
            "parameter_count":selected.schema.parameters().len().to_string(),"provenance":Self::provenance(selected.source.audit())});
        // Read a capability declaration, never infer it from a flow name.
        if selected.raw.source.contains_key("structural_xlsx") {
            dto["structural_only"] = json!(true);
        }
        dto
    }

    fn descriptors(&self, configuration_ref: &str, offset: usize) -> Result<Value, ErrorCode> {
        let selected = self
            .selected
            .as_ref()
            .filter(|s| s.reference == configuration_ref)
            .ok_or(ErrorCode::StaleContext)?;
        let traces = selected.schema.traces();
        let parameters = selected.schema.parameters();
        let count = traces
            .len()
            .checked_add(parameters.len())
            .ok_or(ErrorCode::TechnicalFailure)?;
        let end = Self::page_end(offset, count)?;
        let rows: Vec<_> = (offset..end).map(|index| {
            if let Some(trace) = traces.get(index) {
                json!({"schemaVersion":1,"kind":"trace","trace_ref":format!("{}_trace_{index}",selected.reference),"trace_id":trace.id().0})
            } else {
                let position = index - traces.len();
                let (id, kind) = match &parameters[position] {
                    ParameterDefinition::String { id, .. } => (id, "text"),
                    ParameterDefinition::Integer { id, .. } => (id, "integer"),
                };
                json!({"schemaVersion":1,"kind":"parameter","parameter_ref":format!("{}_parameter_{position}",selected.reference),"parameter_id":id,"value_kind":kind})
            }
        }).collect();
        Ok(
            json!({"schemaVersion":1,"configuration_ref":configuration_ref,"offset":offset.to_string(),
            "descriptors":rows,"next_offset":(end<count).then(||end.to_string())}),
        )
    }

    fn trace_index(selected: &SelectedConfiguration, trace_ref: &str) -> Result<usize, ErrorCode> {
        selected
            .schema
            .traces()
            .iter()
            .enumerate()
            .find_map(|(index, _)| {
                (format!("{}_trace_{index}", selected.reference) == trace_ref).then_some(index)
            })
            .ok_or(ErrorCode::StaleContext)
    }

    fn create_plan(
        &mut self,
        configuration_ref: &str,
        mode: ValidationMode,
        trace_ref: Option<&str>,
        request_id: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        let selected = self
            .selected
            .as_ref()
            .filter(|s| s.reference == configuration_ref)
            .ok_or(ErrorCode::StaleContext)?;
        let trace = match (mode, trace_ref) {
            (ValidationMode::LocalOnly, Some(trace)) => Some(Self::trace_index(selected, trace)?),
            (ValidationMode::Full, None) => None,
            _ => return Err(ErrorCode::InvalidMessage),
        };
        let number = self
            .plan_number
            .checked_add(1)
            .ok_or(ErrorCode::TechnicalFailure)?;
        let plan = DraftPlan {
            reference: format!("{}_plan_{number}", self.instance),
            configuration_ref: configuration_ref.to_owned(),
            mode,
            trace,
            inputs: vec![None; selected.schema.traces().len()],
            parameters: BTreeMap::new(),
            prepared: None,
        };
        let bytes = ipc::response(request_id, plan.dto())?;
        self.plan_number = number;
        self.plan = Some(plan);
        Ok(bytes)
    }

    fn choose_input(
        &mut self,
        plan_ref: &str,
        trace_ref: &str,
        request_id: &str,
        choose: &dyn Fn() -> Result<Option<PathBuf>, ErrorCode>,
    ) -> Result<Vec<u8>, ErrorCode> {
        let selected = self.selected.as_ref().ok_or(ErrorCode::StaleContext)?;
        let plan = self
            .plan
            .as_ref()
            .filter(|p| p.reference == plan_ref && p.configuration_ref == selected.reference)
            .ok_or(ErrorCode::StaleContext)?;
        let index = Self::trace_index(selected, trace_ref)?;
        if plan.mode == ValidationMode::LocalOnly && plan.trace != Some(index) {
            return Err(ErrorCode::InvalidState);
        }
        let number = self
            .plan_number
            .checked_add(1)
            .ok_or(ErrorCode::TechnicalFailure)?;
        let Some(path) = choose()? else {
            return ipc::response(
                request_id,
                json!({"schemaVersion":1,"plan_ref":plan_ref,"trace_ref":trace_ref,
                "disposition":"cancelled","assigned_input_count":plan.assigned().to_string(),"preview":null}),
            );
        };
        // U-CAD-03: the loaded persistence key is never read as data.
        if self.history_preflight.is_key(&path) {
            return Err(ErrorCode::InvalidState);
        }
        let preview = InputPreview::inspect(&path).map_err(|_| ErrorCode::TechnicalFailure)?;
        let mut next = plan.clone();
        next.reference = format!("{}_plan_{number}", self.instance);
        next.inputs[index] = Some(ConfirmedInput { path, preview });
        next.prepared = None;
        let preview = &next.inputs[index]
            .as_ref()
            .expect("confirmed input assigned")
            .preview;
        let dto = json!({"schemaVersion":1,"plan_ref":next.reference,"trace_ref":trace_ref,"disposition":"selected",
            "assigned_input_count":next.assigned().to_string(),"preview":preview_dto(preview)});
        let bytes = ipc::response(request_id, dto)?;
        self.plan_number = number;
        self.plan = Some(next);
        Ok(bytes)
    }

    fn set_parameter(
        &mut self,
        plan_ref: &str,
        parameter_ref: &str,
        value: JoinParameterValue,
        request_id: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        let selected = self.selected.as_ref().ok_or(ErrorCode::StaleContext)?;
        let plan = self
            .plan
            .as_ref()
            .filter(|p| p.reference == plan_ref && p.configuration_ref == selected.reference)
            .ok_or(ErrorCode::StaleContext)?;
        let definition = selected
            .schema
            .parameters()
            .iter()
            .enumerate()
            .find_map(|(index, definition)| {
                (format!("{}_parameter_{index}", selected.reference) == parameter_ref)
                    .then_some(definition)
            })
            .ok_or(ErrorCode::StaleContext)?;
        let id = match (definition, &value) {
            (ParameterDefinition::String { id, .. }, JoinParameterValue::Text(_))
            | (ParameterDefinition::Integer { id, .. }, JoinParameterValue::Integer(_)) => {
                id.to_string()
            }
            _ => return Err(ErrorCode::InvalidMessage),
        };
        // Validate this partial binding with the core, without requiring a Full horizon yet.
        VerifiedRunContext::new(
            &selected.schema,
            BTreeMap::from([(id.clone(), value.clone())]),
            ValidationMode::LocalOnly,
        )
        .map_err(|_| ErrorCode::InvalidState)?;
        let number = self
            .plan_number
            .checked_add(1)
            .ok_or(ErrorCode::TechnicalFailure)?;
        let mut next = plan.clone();
        next.reference = format!("{}_plan_{number}", self.instance);
        next.parameters.insert(id, value);
        next.prepared = None;
        let bytes = ipc::response(request_id, next.dto())?;
        self.plan_number = number;
        self.plan = Some(next);
        Ok(bytes)
    }

    fn capture(
        &self,
        plan: &DraftPlan,
        selected: &SelectedConfiguration,
    ) -> Result<PreparedIntent, ErrorCode> {
        let traces = selected.schema.traces();
        let input = |index: usize| -> Result<TraceValidationInput, ErrorCode> {
            let chosen = plan
                .inputs
                .get(index)
                .and_then(Option::as_ref)
                .ok_or(ErrorCode::InvalidState)?;
            Ok(TraceValidationInput {
                trace_id: traces[index].id().clone(),
                source: InputSource::Path(chosen.path.clone()),
            })
        };
        let handle = |index: usize| format!("{}_trace_{index}", selected.reference);
        let mut trace_refs = Vec::new();
        let scope = match plan.mode {
            ValidationMode::LocalOnly => {
                let index = plan.trace.ok_or(ErrorCode::InvalidState)?;
                trace_refs.push(handle(index));
                ValidationScope::Trace(input(index)?)
            }
            ValidationMode::Full => {
                let inputs = plan
                    .inputs
                    .iter()
                    .enumerate()
                    .filter(|(_, source)| source.is_some())
                    .map(|(index, _)| {
                        trace_refs.push(handle(index));
                        input(index)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                if inputs.is_empty() {
                    return Err(ErrorCode::InvalidState);
                }
                ValidationScope::Flow(FlowValidationInput { traces: inputs })
            }
        };
        let request = ValidationRequest {
            schema_key: selected.schema.key().clone(),
            scope,
            mode: plan.mode,
            options: ValidationOptions {
                record_length_policy: RecordLengthPolicy::StrictSkipRecord,
                newline_policy: NewlinePolicy::AutoLfOrCrlf,
                max_errors: None,
            },
        };
        VerifiedRunContext::new(&selected.schema, plan.parameters.clone(), plan.mode)
            .map_err(|_| ErrorCode::InvalidState)?;
        match &request.scope {
            ValidationScope::Trace(_) => {
                preflight(&request, &selected.schema).map_err(|_| ErrorCode::InvalidState)?;
            }
            ValidationScope::Flow(flow) => {
                let inputs = flow
                    .traces
                    .iter()
                    .map(|input| {
                        let InputSource::Path(path) = &input.source;
                        FlowTraceInput {
                            trace_id: &input.trace_id,
                            path,
                        }
                    })
                    .collect::<Vec<_>>();
                preflight_flow_inputs(&selected.schema, &inputs, &plan.parameters)
                    .map_err(|_| ErrorCode::InvalidState)?;
            }
        }
        // Static schema/parameter/scope checks above precede all repeated file probes.
        for input in plan.inputs.iter().flatten() {
            InputPreview::inspect(&input.path).map_err(|_| ErrorCode::TechnicalFailure)?;
        }
        if schema_fingerprint(&selected.raw).map_err(|_| ErrorCode::TechnicalFailure)?
            != selected.schema_hash
        {
            return Err(ErrorCode::TechnicalFailure);
        }
        Ok(PreparedIntent {
            request,
            trace_refs,
            parameters: plan.parameters.clone(),
            raw: Arc::new(selected.raw.clone()),
            audit: selected.source.audit().clone(),
            source: selected.source.clone(),
        })
    }

    fn prepare(&mut self, plan_ref: &str, request_id: &str) -> Result<Vec<u8>, ErrorCode> {
        let selected = self.selected.as_ref().ok_or(ErrorCode::StaleContext)?;
        let plan = self
            .plan
            .as_ref()
            .filter(|p| p.reference == plan_ref && p.configuration_ref == selected.reference)
            .ok_or(ErrorCode::StaleContext)?;
        let prepared = match self.capture(plan, selected) {
            Ok(prepared) => Arc::new(prepared),
            Err(code) => {
                self.plan.as_mut().expect("current plan checked").prepared = None;
                return Err(code);
            }
        };
        let input_count = match &prepared.request.scope {
            ValidationScope::Trace(_) => 1,
            ValidationScope::Flow(flow) => flow.traces.len(),
        };
        let bytes = ipc::response(
            request_id,
            json!({"schemaVersion":1,"plan_ref":plan_ref,"mode":plan.mode_name(),"ready":true,
            "schema_hash":schema_fingerprint(&prepared.raw).map_err(|_|ErrorCode::TechnicalFailure)?.to_string(),
            "input_count":input_count.to_string(),"parameter_count":prepared.parameters.len().to_string(),
            "provenance":{"schemaVersion":1,"bundle_source":prepared.audit.source(),"bundle_version":prepared.audit.bundle_version(),"bundle_manifest_status":prepared.audit.manifest_status()}}),
        )?;
        self.plan.as_mut().expect("current plan checked").prepared = Some(prepared);
        Ok(bytes)
    }

    pub(crate) fn dispatch(
        &mut self,
        request: ConfigurationRequest,
        request_id: &str,
        choose: &dyn Fn() -> Result<Option<PathBuf>, ErrorCode>,
    ) -> Result<Vec<u8>, ErrorCode> {
        match request {
            ConfigurationRequest::SetParameter {
                plan_ref,
                parameter_ref,
                value,
            } => self.set_parameter(&plan_ref, &parameter_ref, value, request_id),
            ConfigurationRequest::Prepare { plan_ref } => self.prepare(&plan_ref, request_id),
            ConfigurationRequest::CreatePlan {
                configuration_ref,
                mode,
                trace_ref,
            } => self.create_plan(&configuration_ref, mode, trace_ref.as_deref(), request_id),
            ConfigurationRequest::ChooseInput {
                plan_ref,
                trace_ref,
            } => self.choose_input(&plan_ref, &trace_ref, request_id, choose),
            ConfigurationRequest::Catalog { offset } => {
                ipc::response(request_id, self.catalog_page(offset)?)
            }
            ConfigurationRequest::Refresh => {
                // The window's command scans aside (`AppState::begin`).
                let scanned = self.scan(request_id).run();
                self.publish_scan(scanned)
            }
            ConfigurationRequest::Descriptors {
                configuration_ref,
                offset,
            } => ipc::response(request_id, self.descriptors(&configuration_ref, offset)?),
            ConfigurationRequest::Select { schema_ref } => {
                let selected = self.prepare_selection(&schema_ref)?;
                let bytes = ipc::response(request_id, self.selection_dto(&selected))?;
                // Oversize/serialization failure leaves the previous selection and IDs intact.
                self.generation += 1;
                self.selected = Some(selected);
                self.plan = None;
                Ok(bytes)
            }
        }
    }
}
