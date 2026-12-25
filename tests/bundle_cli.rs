//! Real CLI composition with isolated native paths and explicitly synthetic data.
use lintra::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn install(root: &Path) {
    fs::create_dir_all(root.join("schemas/SYNTHETIC/v1")).unwrap();
    fs::create_dir_all(root.join("reference-data")).unwrap();
    fs::write(
        root.join("schemas/SYNTHETIC/v1/flow.json"),
        include_bytes!("../bundles/synthetic/schemas/SYNTHETIC/v1/flow.json"),
    )
    .unwrap();
    fs::write(
        root.join("reference-data/example-codes.json"),
        include_bytes!("../bundles/synthetic/reference-data/example-codes.json"),
    )
    .unwrap();
}
fn manifest(root: &Path) {
    fs::write(
        root.join("MANIFEST.json"),
        include_bytes!("../bundles/synthetic/MANIFEST.json"),
    )
    .unwrap();
}
fn command(root: &Path, external: bool) -> Command {
    fs::write(root.join("input.txt"), b"XXXA  \n").unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_lintra"));
    c.current_dir(root)
        .env_remove("LINTRA_SCHEMA_DIR")
        .env_remove("LINTRA_REFERENCE_DATA_DIR")
        .args([
            "validate",
            "--flow",
            "SYNTHETIC",
            "--schema-version",
            "v1",
            "--trace",
            "T1",
            "--encoding",
            "utf8",
        ])
        .arg("--input")
        .arg(root.join("input.txt"))
        .arg("--errors")
        .arg(root.join("errors.jsonl"))
        .arg("--summary")
        .arg(root.join("summary.json"));
    if external {
        c.arg("--schema-dir")
            .arg(root.join("schemas"))
            .arg("--reference-data-dir")
            .arg(root.join("reference-data"));
    }
    c
}
fn assert_code(output: Output, code: i32) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
fn summary(root: &Path) -> Value {
    serde_json::from_slice(&fs::read(root.join("summary.json")).unwrap()).unwrap()
}
#[test]
fn legacy_external_audit_explicitly_lacks_version_and_does_not_discover_cwd_manifest() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    assert_code(command(r, true).output().unwrap(), 2);
    let audit = summary(r);
    assert_eq!(audit["bundle_source"], "external");
    assert!(audit.get("bundle_version").unwrap().is_null());
    assert_eq!(audit["bundle_manifest_status"], "absent");
    fs::rename(r.join("schemas"), r.join("other-schemas")).unwrap();
    manifest(r);
    // Rename the pair: cwd manifest must not be discovered for nonstandard names.
    let mut c = command(r, false);
    c.arg("--schema-dir")
        .arg(r.join("other-schemas"))
        .arg("--reference-data-dir")
        .arg(r.join("reference-data"));
    assert_code(c.output().unwrap(), 2);
    assert_eq!(summary(r)["bundle_manifest_status"], "absent");
}
#[test]
fn implicit_manifest_and_explicit_manifest_with_separate_parents_work() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    manifest(r);
    assert_code(command(r, true).output().unwrap(), 2);
    assert_eq!(summary(r)["bundle_version"], "synthetic-embedded-v1");
    assert_eq!(summary(r)["bundle_manifest_status"], "present");
    fs::create_dir(r.join("separate")).unwrap();
    fs::rename(r.join("reference-data"), r.join("separate/reference-data")).unwrap();
    let mut c = command(r, false);
    c.arg("--schema-dir")
        .arg(r.join("schemas"))
        .arg("--reference-data-dir")
        .arg(r.join("separate/reference-data"))
        .arg("--bundle-manifest")
        .arg(r.join("MANIFEST.json"));
    assert_code(c.output().unwrap(), 2);
    assert_eq!(summary(r)["bundle_manifest_status"], "present");
}
#[test]
fn invalid_explicit_or_present_manifest_and_schema_hash_fail_preserving_reports() {
    for mode in 0..6 {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        install(r);
        manifest(r);
        fs::write(r.join("summary.json"), b"old summary").unwrap();
        fs::write(r.join("errors.jsonl"), b"old errors").unwrap();
        let mut c = command(r, true);
        match mode {
            0 => {
                c.arg("--bundle-manifest").arg(r.join("absent.json"));
            }
            1 => fs::write(r.join("MANIFEST.json"), b"{").unwrap(),
            2 => fs::write(
                r.join("MANIFEST.json"),
                br#"{"bundle_version":"a","bundle_version":"b"}"#,
            )
            .unwrap(),
            3 => {
                let mut m: Value =
                    serde_json::from_slice(include_bytes!("../bundles/synthetic/MANIFEST.json"))
                        .unwrap();
                m["files"]["schemas/../escape"] = "0".repeat(64).into();
                fs::write(r.join("MANIFEST.json"), serde_json::to_vec(&m).unwrap()).unwrap();
            }
            4 => {
                let path = r.join("schemas/SYNTHETIC/v1/flow.json");
                let mut bytes = fs::read(&path).unwrap();
                bytes.push(b' ');
                fs::write(path, bytes).unwrap();
            }
            5 => {
                fs::remove_file(r.join("MANIFEST.json")).unwrap();
                fs::create_dir(r.join("MANIFEST.json")).unwrap();
            }
            _ => unreachable!(),
        }
        assert_code(c.output().unwrap(), 1);
        assert_eq!(fs::read(r.join("summary.json")).unwrap(), b"old summary");
        assert_eq!(fs::read(r.join("errors.jsonl")).unwrap(), b"old errors");
        assert!(!r.join("summary.json.part").exists());
        assert!(!r.join("errors.jsonl.part").exists());
    }
}
/// D-12 (M-FLUSSI-02): the external bundle answers only the flows and
/// versions it holds. A key it lacks is answered by the embedded snapshot that
/// has it, and the summary says so; with no such snapshot it is an error.
#[test]
fn external_missing_selected_schema_is_answered_only_by_a_snapshot_holding_it() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    fs::remove_file(r.join("schemas/SYNTHETIC/v1/flow.json")).unwrap();
    let output = command(r, true).output().unwrap();
    if cfg!(feature = "synthetic-bundle") {
        assert_code(output, 2);
        assert_eq!(summary(r)["bundle_source"], "embedded");
    } else {
        assert_code(output, 1);
        assert!(!r.join("summary.json").exists());
    }
}
#[test]
fn explicit_manifest_is_protected_against_output_collision() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    manifest(r);
    // Move the manifest onto the ordinary output name, outside either data root.
    fs::rename(r.join("MANIFEST.json"), r.join("summary.json")).unwrap();
    let before = fs::read(r.join("summary.json")).unwrap();
    assert_code(
        command(r, true)
            .arg("--bundle-manifest")
            .arg(r.join("summary.json"))
            .output()
            .unwrap(),
        1,
    );
    assert_eq!(fs::read(r.join("summary.json")).unwrap(), before);
}
#[cfg(feature = "synthetic-bundle")]
#[test]
fn real_embedded_cli_matches_external_errors_and_schema_hash() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    manifest(r);
    assert_code(command(r, true).output().unwrap(), 2);
    let external = summary(r);
    let errors = fs::read(r.join("errors.jsonl")).unwrap();
    assert_code(command(r, false).output().unwrap(), 2);
    let embedded = summary(r);
    assert_eq!(embedded["schema_hash"], external["schema_hash"]);
    assert_eq!(fs::read(r.join("errors.jsonl")).unwrap(), errors);
    assert_eq!(embedded["bundle_source"], "embedded");
    assert_eq!(external["bundle_source"], "external");
    assert_eq!(embedded["bundle_version"], external["bundle_version"]);
    assert_eq!(embedded["bundle_manifest_status"], "present");
}
#[cfg(feature = "embedded-bundle")]
#[test]
fn explicit_manifest_without_external_roots_is_not_ignored() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    manifest(r);
    assert_code(
        command(r, false)
            .arg("--bundle-manifest")
            .arg(r.join("MANIFEST.json"))
            .output()
            .unwrap(),
        1,
    );
}
#[cfg(unix)]
#[test]
fn manifest_symlink_and_schema_escape_are_rejected() {
    use std::os::unix::fs::symlink;
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    manifest(r);
    fs::rename(r.join("MANIFEST.json"), r.join("original.json")).unwrap();
    symlink(r.join("original.json"), r.join("MANIFEST.json")).unwrap();
    assert_code(command(r, true).output().unwrap(), 1);
    fs::remove_file(r.join("MANIFEST.json")).unwrap();
    manifest(r);
    fs::rename(
        r.join("schemas/SYNTHETIC/v1/flow.json"),
        r.join("escaped.json"),
    )
    .unwrap();
    symlink(
        r.join("escaped.json"),
        r.join("schemas/SYNTHETIC/v1/flow.json"),
    )
    .unwrap();
    assert_code(command(r, true).output().unwrap(), 1);
}

#[test]
fn manifest_reference_guard_keeps_actual_byte_anomalies_in_provider_policy() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    manifest(r);
    let manifest = BundleManifest::parse(&fs::read(r.join("MANIFEST.json")).unwrap()).unwrap();
    let bytes = fs::read(r.join("reference-data/example-codes.json")).unwrap();
    let mut dep = ReferenceDependency {
        key: DatasetKey {
            id: DatasetId("SYNTHETIC_CODES".into()),
            version: DatasetVersion("v1".into()),
        },
        sha256: Sha256::digest(&bytes).into(),
        bundle_path: "example-codes.json".into(),
        metadata_attributes: vec![],
    };
    let preparer = ManifestReferenceDataPreparer::new(r.join("reference-data"), manifest).unwrap();
    for (actual, availability) in [
        (Some(bytes.clone()), DatasetAvailability::Verified),
        (
            Some([bytes.clone(), b" ".to_vec()].concat()),
            DatasetAvailability::Degraded,
        ),
        (Some(b"{".to_vec()), DatasetAvailability::Unavailable),
        (None, DatasetAvailability::Unavailable),
    ] {
        let path = r.join("reference-data/example-codes.json");
        if let Some(bytes) = actual {
            fs::write(&path, bytes).unwrap();
        } else {
            fs::remove_file(&path).unwrap();
        }
        let result = preparer
            .prepare(
                &[dep.clone()],
                DatasetPreparationPolicy::ContinueWithAvailableEvidence,
            )
            .unwrap();
        assert_eq!(result.datasets()[0].availability(), availability);
        assert_eq!(
            preparer
                .prepare(&[dep.clone()], DatasetPreparationPolicy::Strict)
                .is_ok(),
            availability == DatasetAvailability::Verified
        );
    }
    dep.sha256[0] ^= 1;
    assert!(
        preparer
            .prepare(
                &[dep],
                DatasetPreparationPolicy::ContinueWithAvailableEvidence
            )
            .is_err()
    );
    // Manifest presence does not imply successful byte acquisition or membership.
    assert_eq!(serde_json::to_value(BundleAudit::external(Some(&BundleManifest::parse(&serde_json::to_vec(&json!({"bundle_version":"x","schema_format_version":1,"files":{"reference-data/absent.json":"0".repeat(64)}})).unwrap()).unwrap()))).unwrap()["bundle_manifest_status"],"present");
}

#[test]
fn real_cli_manifest_preserves_partial_reference_evidence_and_strict() {
    for mode in 0..5 {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        install(r);
        let dataset = fs::read(r.join("reference-data/example-codes.json")).unwrap();
        let other=br#"{"dataset_format_version":1,"dataset_id":"OTHER","version":"v1","keys_hex":["303031"]}"#;
        fs::write(r.join("reference-data/other.json"), other).unwrap();
        let hex = |bytes: &[u8]| {
            Sha256::digest(bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        };
        let mut raw: Value = serde_json::from_slice(include_bytes!(
            "../bundles/synthetic/schemas/SYNTHETIC/v1/flow.json"
        ))
        .unwrap();
        raw["reference_data"] = json!([
            {"id":"A","dataset_id":"SYNTHETIC_CODES","version":"v1","path":"example-codes.json","sha256":hex(&dataset),"metadata_attributes":[]},
            {"id":"B","dataset_id":"OTHER","version":"v1","path":"other.json","sha256":hex(other),"metadata_attributes":[]}
        ]);
        let bytes = serde_json::to_vec(&raw).unwrap();
        fs::write(r.join("schemas/SYNTHETIC/v1/flow.json"), &bytes).unwrap();
        let mut m = json!({"bundle_version":"synthetic-reference-v1","schema_format_version":1,"files":{
            "schemas/SYNTHETIC/v1/flow.json":hex(&bytes),"reference-data/example-codes.json":hex(&dataset),"reference-data/other.json":hex(other)}});
        match mode {
            1 => fs::write(
                r.join("reference-data/example-codes.json"),
                [dataset.clone(), b" ".to_vec()].concat(),
            )
            .unwrap(),
            2 => fs::remove_file(r.join("reference-data/example-codes.json")).unwrap(),
            3 => fs::write(r.join("reference-data/example-codes.json"), b"{").unwrap(),
            4 => m["files"]["reference-data/example-codes.json"] = "0".repeat(64).into(),
            _ => {}
        }
        fs::write(r.join("MANIFEST.json"), serde_json::to_vec(&m).unwrap()).unwrap();
        let out = command(r, true).output().unwrap();
        if mode == 4 {
            assert_code(out, 1);
            assert!(!r.join("summary.json").exists());
            continue;
        }
        assert_code(out, 2); // Deliberately invalid numeric input, independent of reference trust.
        let s = summary(r);
        assert_eq!(s["bundle_manifest_status"], "present");
        let datasets = s["reference_validation"]["datasets"].as_array().unwrap();
        assert_eq!(
            datasets[0]["availability"],
            match mode {
                0 => "verified",
                1 => "degraded",
                _ => "unavailable",
            }
        );
        assert_eq!(datasets[1]["availability"], "verified");
        assert_code(
            command(r, true)
                .args(["--reference-policy", "strict"])
                .output()
                .unwrap(),
            if mode == 0 { 2 } else { 1 },
        );
    }
}

#[cfg(feature = "embedded-bundle")]
#[test]
fn embedded_missing_version_is_an_error_without_any_guessed_latest() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    let mut c = Command::new(env!("CARGO_BIN_EXE_lintra"));
    fs::write(r.join("input"), b"001A  \n").unwrap();
    c.env_remove("LINTRA_SCHEMA_DIR")
        .env_remove("LINTRA_REFERENCE_DATA_DIR")
        .args([
            "validate",
            "--flow",
            "SYNTHETIC",
            "--schema-version",
            "absent",
            "--trace",
            "T1",
            "--encoding",
            "utf8",
        ])
        .arg("--input")
        .arg(r.join("input"))
        .arg("--errors")
        .arg(r.join("errors.jsonl"))
        .arg("--summary")
        .arg(r.join("summary.json"));
    assert_code(c.output().unwrap(), 1);
    assert!(!r.join("summary.json").exists());
}

/// T-UR-030: the same folder spelled relative on one side and absolute on the
/// other is one bundle. Its manifest is found, checked and never overwritten.
#[test]
fn mixed_root_spellings_find_verify_and_protect_the_sibling_manifest() {
    let spelled = |r: &Path, schemas: &str, references: &str| {
        let mut c = command(r, false);
        let root = |spelling: &str, name: &str| match spelling {
            "absolute" => r.join(name),
            "dotted" => Path::new("schemas/..").join(name),
            _ => Path::new(name).to_owned(),
        };
        c.arg("--schema-dir")
            .arg(root(schemas, "schemas"))
            .arg("--reference-data-dir")
            .arg(root(references, "reference-data"));
        c
    };
    for (schemas, references) in [
        ("absolute", "relative"),
        ("relative", "absolute"),
        ("relative", "relative"),
        ("absolute", "absolute"),
        ("dotted", "absolute"),
    ] {
        let case = format!("{schemas}/{references}");
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        install(r);
        manifest(r);
        assert_code(spelled(r, schemas, references).output().unwrap(), 2);
        assert_eq!(summary(r)["bundle_manifest_status"], "present", "{case}");
        assert_eq!(
            summary(r)["bundle_version"],
            "synthetic-embedded-v1",
            "{case}"
        );
        // The manifest is not an output, however it is spelled.
        let before = fs::read(r.join("MANIFEST.json")).unwrap();
        for output in ["--summary", "--errors"] {
            for target in [r.join("MANIFEST.json"), "schemas/../MANIFEST.json".into()] {
                let mut c = Command::new(env!("CARGO_BIN_EXE_lintra"));
                let base = spelled(r, schemas, references);
                let mut args: Vec<_> = base.get_args().map(ToOwned::to_owned).collect();
                let at = args.iter().position(|a| a == output).unwrap();
                args[at + 1] = target.into();
                c.current_dir(r)
                    .env_remove("LINTRA_SCHEMA_DIR")
                    .env_remove("LINTRA_REFERENCE_DATA_DIR")
                    .args(args);
                assert_code(c.output().unwrap(), 1);
                assert_eq!(fs::read(r.join("MANIFEST.json")).unwrap(), before, "{case}");
                assert!(!r.join("MANIFEST.json.part").exists(), "{case}");
            }
        }
        // A schema the manifest does not describe is an integrity error.
        let path = r.join("schemas/SYNTHETIC/v1/flow.json");
        let mut bytes = fs::read(&path).unwrap();
        bytes.push(b' ');
        fs::write(path, bytes).unwrap();
        assert_code(spelled(r, schemas, references).output().unwrap(), 1);
    }
    // Roots that are not siblings are still no manifest-bound bundle.
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    manifest(r);
    fs::create_dir(r.join("elsewhere")).unwrap();
    fs::rename(r.join("reference-data"), r.join("elsewhere/reference-data")).unwrap();
    assert!(
        external_bundle_manifest_path(
            None,
            &r.join("schemas"),
            &r.join("elsewhere/reference-data")
        )
        .unwrap()
        .is_none()
    );
}
/// T-UR-023: a valid manifest that does not offer the key leaves it to the
/// embedded snapshot. A declared file that is not there, an undeclared one and
/// a link to nothing are errors of the external bundle.
#[cfg(feature = "embedded-bundle")]
#[test]
fn a_key_outside_a_valid_manifest_is_answered_by_the_embedded_snapshot() {
    const VERSION: &str = "2024-06.runtime-candidate.1";
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    manifest(r);
    fs::write(r.join("input.txt"), b"XXXA  \n").unwrap();
    let cad = |version: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_lintra"));
        c.current_dir(r)
            .args(["validate", "--flow", "CAD", "--schema-version", version])
            .args(["--trace", "A", "--encoding", "utf8", "--input", "input.txt"])
            .args(["--errors", "errors.jsonl", "--summary", "summary.json"])
            .args(["--schema-dir", "schemas"])
            .args(["--reference-data-dir", "reference-data"]);
        c.output().unwrap()
    };
    assert_code(cad(VERSION), 2);
    let audit = summary(r);
    assert_eq!(audit["bundle_source"], "embedded");
    assert_eq!(audit["schema_version"], VERSION);
    // The key the external bundle does offer keeps the external source.
    assert_code(command(r, true).output().unwrap(), 2);
    assert_eq!(summary(r)["bundle_source"], "external");
    fs::remove_file(r.join("summary.json")).unwrap();
    assert_code(cad("2024-06.absent.1"), 1);
    // Present but not declared.
    let undeclared = r.join("schemas/CAD").join(VERSION);
    fs::create_dir_all(&undeclared).unwrap();
    let embedded =
        include_bytes!("../bundles/embedded/schemas/CAD/2024-06.runtime-candidate.1/flow.json");
    fs::write(undeclared.join("flow.json"), embedded).unwrap();
    assert_code(cad(VERSION), 1);
    fs::remove_file(undeclared.join("flow.json")).unwrap();
    assert_code(cad(VERSION), 2);
    // Declared and lost.
    let mut declared: Value =
        serde_json::from_slice(&fs::read(r.join("MANIFEST.json")).unwrap()).unwrap();
    declared["files"][format!("schemas/CAD/{VERSION}/flow.json")] = json!(
        Sha256::digest(embedded)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    fs::write(r.join("MANIFEST.json"), declared.to_string()).unwrap();
    fs::remove_file(r.join("summary.json")).unwrap();
    assert_code(cad(VERSION), 1);
    assert!(!r.join("summary.json").exists());
}
/// T-UR-031: a pipe in place of the schema is refused instead of waiting for
/// its writer, by `validate` with and without a manifest and by `schema lint`.
#[cfg(unix)]
#[test]
fn a_pipe_in_place_of_the_schema_is_refused_without_waiting() {
    use std::os::unix::ffi::OsStrExt;
    for declared in [true, false] {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        install(r);
        if declared {
            manifest(r);
        }
        let path = r.join("schemas/SYNTHETIC/v1/flow.json");
        fs::remove_file(&path).unwrap();
        let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
        // SAFETY: a valid NUL-terminated path inside this test's own directory.
        assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
        let mut lint = Command::new(env!("CARGO_BIN_EXE_lintra"));
        lint.args([
            "schema",
            "lint",
            "--flow",
            "SYNTHETIC",
            "--schema-version",
            "v1",
        ])
        .args(["--encoding", "utf8", "--schema-dir"])
        .arg(r.join("schemas"));
        for mut c in [command(r, true), lint] {
            let errors = fs::File::create(r.join("stderr.txt")).unwrap();
            let mut child = c
                .stdout(std::process::Stdio::null())
                .stderr(errors)
                .spawn()
                .unwrap();
            let started = std::time::Instant::now();
            let status = loop {
                if let Some(status) = child.try_wait().unwrap() {
                    break status;
                }
                if started.elapsed() > std::time::Duration::from_secs(20) {
                    child.kill().unwrap();
                    child.wait().unwrap();
                    panic!("the command waited for a pipe writer");
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            };
            let errors = fs::read_to_string(r.join("stderr.txt")).unwrap();
            assert_eq!(status.code(), Some(1), "{errors}");
            assert!(!errors.contains("Usage"), "{errors}");
        }
    }
}
/// T-UR-025: the three values by position are not a manifest.
#[test]
fn a_manifest_written_as_an_array_is_refused() {
    let t = tempfile::tempdir().unwrap();
    let r = t.path();
    install(r);
    manifest(r);
    let object: Value =
        serde_json::from_slice(&fs::read(r.join("MANIFEST.json")).unwrap()).unwrap();
    let array = json!([
        object["bundle_version"],
        object["schema_format_version"],
        object["files"]
    ]);
    fs::write(r.join("MANIFEST.json"), array.to_string()).unwrap();
    assert_code(command(r, true).output().unwrap(), 1);
    assert!(!r.join("summary.json").exists());
    assert!(BundleManifest::parse(array.to_string().as_bytes()).is_err());
    BundleManifest::parse(object.to_string().as_bytes()).unwrap();
}
/// T-UR-029: a schema that is a link to nothing is a broken schema. Only an
/// entry that does not exist lets the embedded bundle answer.
#[cfg(unix)]
#[test]
fn a_dangling_schema_link_never_falls_back() {
    use std::os::unix::fs::symlink;
    for (entry, with_manifest) in [
        ("schemas/SYNTHETIC/v1/flow.json", false),
        ("schemas/SYNTHETIC/v1", false),
        ("schemas/SYNTHETIC", false),
        ("schemas/SYNTHETIC/v1/flow.json", true),
    ] {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        install(r);
        if with_manifest {
            manifest(r);
        }
        fs::rename(r.join(entry), r.join("moved")).unwrap();
        symlink(r.join("gone"), r.join(entry)).unwrap();
        assert_code(command(r, true).output().unwrap(), 1);
        assert!(!r.join("summary.json").exists());
        let repository = FileSystemSchemaRepository::new(r.join("schemas")).unwrap();
        let load = || {
            repository.load_raw(&SchemaKey {
                flow_id: FlowId("SYNTHETIC".into()),
                version: SchemaVersion("v1".into()),
            })
        };
        assert!(matches!(load(), Err(SchemaLoadError::Io { .. })), "{entry}");
        fs::remove_file(r.join(entry)).unwrap();
        assert!(
            matches!(load(), Err(SchemaLoadError::NotFound { .. })),
            "{entry}"
        );
    }
}
