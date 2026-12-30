//! Independent expectations from the regional worksheets, before import.
//! Neither workbook is published as a new profile.
#[path = "support/target_dir.rs"]
mod target_dir;
use lintra::{ImportError, StructuralWorkbook, structural_import_error};
use std::{collections::BTreeMap, path::Path};

#[test]
fn sioc_preserves_ids_and_requires_explicit_type_at_f124() {
    let book = StructuralWorkbook::read(Path::new(
        "schemas/xlsx/SIOC_tracciato_regionale_20260420-definitivo_v05.xlsx",
    ))
    .unwrap();
    let shape: Vec<_> = book
        .traces()
        .iter()
        .map(|t| (t.id.as_str(), t.fields.len()))
        .collect();
    assert_eq!(
        shape,
        [("1", 18), ("2", 50), ("3", 36), ("4.1", 20), ("4.2", 11)]
    );
    assert_eq!(book.traces()[0].fields[9].id, "1.10");
    assert!(matches!(
        book.compile("SIOC", "2026-04-20", &[], &BTreeMap::new()),
        Err(ImportError::Cell {
            row: 124,
            column: 6,
            ..
        })
    ));
    let raw = book
        .compile(
            "SIOC",
            "2026-04-20",
            &[
                "2026-04-20.struttura.1".into(),
                "2026-04-20.struttura.3".into(),
            ],
            &BTreeMap::from([(124, "N".into())]),
        )
        .unwrap();
    assert_eq!(raw.schema_version, "2026-04-20.struttura.2");
    assert_eq!(
        raw.traces
            .iter()
            .map(|t| t.record_length)
            .collect::<Vec<_>>(),
        [206, 271, 135, 394, 67]
    );
    assert_eq!(raw.traces[0].record_key.fields, ["1.1", "1.17", "1.18"]);
    assert!(raw.persistence_policy.is_none());
}

#[test]
fn repeated_shifted_headers_and_integer_ids() {
    let book = StructuralWorkbook::read(Path::new(
        "schemas/xlsx/SDO_tracciato_regionale_20260309.xlsx",
    ))
    .unwrap();
    assert_eq!(book.traces().len(), 2);
    assert_eq!(book.traces()[0].fields.len(), 22);
    assert_eq!(book.traces()[1].fields.len(), 21);
    assert_eq!(book.traces()[1].fields[0].id, "23");
    assert_eq!(book.traces()[0].fields[6].kind.as_deref(), Some("AN"));
    assert!(!book.traces()[0].fields[4].required);
    assert!(book.traces()[0].fields[0].required);
}

use rust_xlsxwriter::Workbook;
use std::fs;

// Layout and expected coordinates are hand-written. A three-byte key,
// two digits and an eight-byte date make a 13-byte record.
fn fixture(path: &Path, change: &str) {
    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    sheet.set_name("Tracciati").unwrap();
    sheet.write(0, 0, "1. TRACCIATO Primo").unwrap();
    let header = [
        "N",
        "Chiave",
        "Descrizione Campo",
        "LUNGH.",
        "POS. INIZ.",
        "TIPO",
        "OBB",
    ];
    for (i, h) in header.iter().enumerate() {
        if change != "sheet" && !(change == "header" && i == 4) {
            sheet.write(1, i as u16, *h).unwrap();
        }
    }
    for (r, id, key, name, len, pos, kind, obb) in [
        (2, "1", "X", "Codice", 3, 1, "AN", "OBB"),
        (3, "2", "", "Numero", 2, 4, "N", "FAC"),
        (4, "3", "", "Data", 8, 6, "D", "NBB"),
    ] {
        sheet.write(r, 0, id).unwrap();
        if !key.is_empty() && change != "key" {
            sheet.write(r, 1, key).unwrap();
        }
        sheet
            .write(
                r,
                2,
                if change == "duplicate" && r == 3 {
                    "Codice"
                } else {
                    name
                },
            )
            .unwrap();
        if change == "length" && r == 3 {
            sheet.write(r, 3, "due").unwrap();
        } else {
            sheet.write(r, 3, len).unwrap();
        }
        sheet
            .write(
                r,
                4,
                match (r, change) {
                    (3, "overlap") => 3,
                    (3, "gap") => 5,
                    _ => pos,
                },
            )
            .unwrap();
        if change != "blank" || r != 3 {
            sheet.write(r, 5, kind).unwrap();
        }
        sheet.write(r, 6, obb).unwrap();
    }
    book.save(path).unwrap();
}

/// A workbook of the old format, whole and readable: Excel 2 (BIFF2) records
/// BOF, LABEL "N" in A1, EOF. LibreOffice opens it (T-UR-157).
const OLD_XLS: &[u8] = b"\x09\0\x04\0\x02\0\x10\0\x04\0\x09\0\0\0\0\0\0\0\0\x01N\x0a\0\0\0";

/// Every message is written here in full: sheet, cell and cause (R4.6).
#[test]
fn rejects_bad_layout_at_the_source_cell() {
    let root = tempfile::tempdir().unwrap();
    for (change, sheet, y, x, reason) in [
        (
            "header",
            "Tracciati",
            2,
            5,
            "intestazione mancante o fuori posizione",
        ),
        (
            "sheet",
            "Tracciati",
            1,
            1,
            "foglio con intestazione dei tracciati assente",
        ),
        ("overlap", "Tracciati", 4, 5, "posizioni sovrapposte"),
        ("gap", "Tracciati", 4, 5, "buco tra posizioni"),
        (
            "duplicate",
            "Tracciati",
            4,
            3,
            "nome campo vuoto o duplicato",
        ),
        (
            "length",
            "Tracciati",
            4,
            4,
            "lunghezza non numerica o non intera",
        ),
        ("key", "Tracciati", 1, 2, "tracciato senza chiave X"),
        ("corrupt", "—", 1, 1, "file XLSX illeggibile o danneggiato"),
        ("xls", "—", 1, 1, "è richiesto un file .xlsx"),
    ] {
        let message = format!("Foglio «{sheet}», riga {y}, colonna {x}. {reason}.");
        let path = root.path().join(if change == "xls" {
            "input.xls"
        } else {
            "input.xlsx"
        });
        match change {
            "corrupt" => fs::write(&path, b"broken").unwrap(),
            "xls" => fs::write(&path, OLD_XLS).unwrap(),
            _ => fixture(&path, change),
        }
        let error = StructuralWorkbook::read(&path).unwrap_err();
        assert!(
            matches!(&error,ImportError::Cell{row,column,..} if (*row,*column)==(y,x)),
            "{change}: {error}"
        );
        assert_eq!(structural_import_error(&error), message, "{change}");
        // R4.6: the CLI reports the message the GUI shows and writes nothing.
        let schemas = root.path().join(format!("schemas-{change}"));
        let refs = root.path().join(format!("refs-{change}"));
        fs::create_dir(&schemas).unwrap();
        fs::create_dir(&refs).unwrap();
        let cli = std::process::Command::new(env!("CARGO_BIN_EXE_lintra"))
            .args(["schema", "import-structure", "--flow", "PROVA", "--date"])
            .args(["2026-03", "--field-type", "4=N", "--save", "--input"])
            .arg(&path)
            .arg("--schema-dir")
            .arg(&schemas)
            .arg("--reference-data-dir")
            .arg(&refs)
            .output()
            .unwrap();
        assert_eq!(cli.status.code(), Some(1), "{change}");
        let stderr = String::from_utf8_lossy(&cli.stderr);
        assert_eq!(
            stderr.trim_end(),
            format!("comando non riuscito: {message}"),
            "{change}"
        );
        assert!(!stderr.contains("panicked"), "{change}");
        assert_eq!(fs::read_dir(&schemas).unwrap().count(), 0, "{change}");
    }
}

#[test]
fn choices_do_not_override_known_types_and_are_bound_to_the_source_row() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("struttura è.xlsx");
    fixture(&path, "blank");
    let book = StructuralWorkbook::read(&path).unwrap();
    let compile = |choices| book.compile("PROVA", "2026-03", &[], &choices);
    assert!(compile(BTreeMap::from([(4, "D".into())])).is_err());
    assert!(compile(BTreeMap::from([(3, "AN".into()), (4, "N".into())])).is_err());
    let raw = compile(BTreeMap::from([(4, "N".into())])).unwrap();
    assert_eq!(raw.traces[0].record_length, 13);
    assert_eq!(
        raw.source["structural_xlsx"]["conditional_presence_unchecked"],
        serde_json::json!([5])
    );
    assert!(
        book.compile(
            "../unsafe",
            "2026-03",
            &[],
            &BTreeMap::from([(4, "N".into())])
        )
        .is_err()
    );
    assert!(
        book.compile(
            "PROVA",
            "2026-02-29",
            &[],
            &BTreeMap::from([(4, "N".into())])
        )
        .is_err()
    );
}

#[test]
fn cli_preview_and_confirmed_versions_match_the_library_and_leave_previous_bytes() {
    let root = tempfile::tempdir().unwrap();
    let schemas = root.path().join("schemas");
    let refs = root.path().join("reference-data");
    fs::create_dir(&schemas).unwrap();
    fs::create_dir(&refs).unwrap();
    let path = root.path().join("Esempio è.xlsx");
    fixture(&path, "blank");
    let run = |extra: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_lintra"))
            .args([
                "schema",
                "import-structure",
                "--flow",
                "ESEMPIO",
                "--date",
                "2026-03",
                "--input",
            ])
            .arg(&path)
            .arg("--schema-dir")
            .arg(&schemas)
            .arg("--reference-data-dir")
            .arg(&refs)
            .args(extra)
            .output()
            .unwrap()
    };
    let result = run(&["--save"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("--field-type"));
    let preview = run(&["--field-type", "4=N"]);
    assert!(preview.status.success(), "{preview:?}");
    let folder = schemas.join("ESEMPIO");
    assert!(!folder.exists());
    let book = StructuralWorkbook::read(&path).unwrap();
    let plan = book
        .prepare(
            &schemas,
            &refs,
            "ESEMPIO",
            "2026-03",
            &BTreeMap::from([(4, "N".into())]),
        )
        .unwrap();
    let expected = lintra::canonical_schema_bytes(plan.schema()).unwrap();
    let saved = run(&["--field-type", "4=N", "--save"]);
    assert!(saved.status.success(), "{saved:?}");
    let first = folder.join("2026-03.struttura.1/flow.json");
    let second = folder.join("2026-03.struttura.2/flow.json");
    assert_eq!(fs::read(&first).unwrap(), expected);
    assert!(plan.publish(true).is_err());
    assert_eq!(
        run(&["--field-type", "4=N", "--save"]).status.code(),
        Some(1)
    );
    assert!(!second.exists());
    assert!(
        run(&["--field-type", "4=N", "--save", "--confirm-existing"])
            .status
            .success()
    );
    assert!(second.exists());
    assert_eq!(fs::read(first).unwrap(), expected);
}

/// T-UR-183: the question about a missing type that cannot be written is a
/// technical exit, without a panic and with nothing published.
#[cfg(target_os = "linux")]
#[test]
fn an_unwritable_type_question_is_a_technical_exit() {
    let root = tempfile::tempdir().unwrap();
    let (schemas, refs) = (root.path().join("schemas"), root.path().join("references"));
    fs::create_dir(&schemas).unwrap();
    fs::create_dir(&refs).unwrap();
    let path = root.path().join("struttura.xlsx");
    fixture(&path, "blank");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_lintra"))
        .args(["schema", "import-structure", "--save"])
        .args(["--flow", "ESEMPIO", "--date", "2026-03", "--input"])
        .arg(&path)
        .arg("--schema-dir")
        .arg(&schemas)
        .arg("--reference-data-dir")
        .arg(&refs)
        .stderr(
            fs::OpenOptions::new()
                .write(true)
                .open("/dev/full")
                .unwrap(),
        )
        .output()
        .unwrap();
    // A panic would be 101.
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(fs::read_dir(&schemas).unwrap().count(), 0);
}

/// M-FLUSSI-07 (minor finding of M-FLUSSI-04): a flow of the built-in
/// catalog exists for the import in every build, also without
/// `embedded-bundle`: saving asks for --confirm-existing, as the GUI does.
#[test]
fn a_builtin_flow_exists_for_the_import_in_every_build() {
    let root = tempfile::tempdir().unwrap();
    let schemas = root.path().join("schemas");
    let refs = root.path().join("reference-data");
    fs::create_dir(&schemas).unwrap();
    fs::create_dir(&refs).unwrap();
    let run = |extra: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_lintra"))
            .args([
                "schema",
                "import-structure",
                "--flow",
                "CAD",
                "--date",
                "2026-03",
            ])
            .arg("--input")
            .arg("tests/fixtures/structural/regionale.xlsx")
            .arg("--schema-dir")
            .arg(&schemas)
            .arg("--reference-data-dir")
            .arg(&refs)
            .args(["--field-type", "4=N"])
            .args(extra)
            .output()
            .unwrap()
    };
    let preview = run(&[]);
    assert!(preview.status.success(), "{preview:?}");
    let summary: serde_json::Value = serde_json::from_slice(&preview.stdout).unwrap();
    assert!(
        summary["existing"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("2024-06.runtime-candidate.1")),
        "{summary}"
    );
    let refused = run(&["--save"]);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(!schemas.join("CAD").exists());
    let saved = run(&["--save", "--confirm-existing"]);
    assert!(saved.status.success(), "{saved:?}");
    assert!(schemas.join("CAD/2026-03.struttura.1/flow.json").is_file());
}

#[test]
fn an_unwritable_destination_leaves_the_catalog_intact() {
    let dir = tempfile::tempdir().unwrap();
    let schemas = dir.path().join("schemas");
    let references = dir.path().join("reference-data");
    fs::create_dir(&schemas).unwrap();
    fs::create_dir(&references).unwrap();
    let book =
        StructuralWorkbook::read(Path::new("tests/fixtures/structural/regionale.xlsx")).unwrap();
    let choices = BTreeMap::from([(4, "N".into())]);
    let prepare = || {
        book.prepare(&schemas, &references, "ESEMPIO", "2026-03", &choices)
            .unwrap()
    };
    prepare().publish(false).unwrap();
    let first = schemas.join("ESEMPIO/2026-03.struttura.1/flow.json");
    let bytes = fs::read(&first).unwrap();
    let plan = prepare();
    // Portable write failure even for administrators. An unrelated regular
    // file occupies the required directory. The catalog ignores that file.
    let occupied = schemas.join("ESEMPIO/2026-03.struttura.2");
    fs::write(&occupied, b"keep").unwrap();
    assert!(plan.publish(true).is_err());
    assert_eq!(fs::read(&occupied).unwrap(), b"keep");
    assert_eq!(fs::read(first).unwrap(), bytes);
    assert_eq!(prepare().existing(), ["2026-03.struttura.1"]);
}

#[test]
fn rejects_workbooks_over_64_mib_before_parsing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("large.xlsx");
    fs::File::create(&path)
        .unwrap()
        .set_len(64 * 1024 * 1024 + 1)
        .unwrap();
    assert!(
        StructuralWorkbook::read(&path)
            .unwrap_err()
            .to_string()
            .contains("64 MiB")
    );
}

#[test]
fn sioc_matches_every_reviewed_structural_coordinate_type_and_key() {
    // D-05 excludes persistence, cross-trace rules and curated semantics.
    let baseline: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../schemas/sioc/2026-04-20.structural-minimal.2/flow_schema.json"
    ))
    .unwrap();
    let book = StructuralWorkbook::read(Path::new(
        "schemas/xlsx/SIOC_tracciato_regionale_20260420-definitivo_v05.xlsx",
    ))
    .unwrap();
    let imported = book
        .compile(
            "SIOC",
            "2026-04-20",
            &[],
            &BTreeMap::from([(124, "N".into())]),
        )
        .unwrap();
    let actual = serde_json::to_value(imported).unwrap();
    let old = baseline["traces"].as_array().unwrap();
    let new = actual["traces"].as_array().unwrap();
    assert_eq!(old.len(), new.len());
    for (a, b) in old.iter().zip(new) {
        for k in ["id", "record_length", "record_key"] {
            assert_eq!(a[k], b[k])
        }
        let left = a["fields"].as_array().unwrap();
        let right = b["fields"].as_array().unwrap();
        assert_eq!(left.len(), right.len());
        for (x, y) in left.iter().zip(right) {
            assert_eq!(x["id"], y["id"]);
            for k in ["type", "length", "start"] {
                assert_eq!(x["physical"][k], y["physical"][k], "{} {k}", x["id"])
            }
        }
    }
}

/// T-UR-030: a manifest-bound catalog refuses the import however its two
/// roots are spelled, before anything is written.
#[test]
fn a_manifest_bound_catalog_refuses_the_import_with_mixed_root_spellings() {
    // This test is about a path relative to the working directory.
    fs::create_dir_all("target").unwrap();
    let dir = tempfile::tempdir_in("target").unwrap();
    let relative = Path::new("target").join(dir.path().file_name().unwrap());
    let absolute = fs::canonicalize(&relative).unwrap();
    for name in ["schemas", "reference-data"] {
        fs::create_dir(relative.join(name)).unwrap();
    }
    fs::write(
        relative.join("MANIFEST.json"),
        include_bytes!("../bundles/synthetic/MANIFEST.json"),
    )
    .unwrap();
    let source = relative.join("source.xlsx");
    fixture(&source, "");
    let book = StructuralWorkbook::read(&source).unwrap();
    for (schemas, references) in [(&absolute, &relative), (&relative, &absolute)] {
        let refused = book.prepare(
            &schemas.join("schemas"),
            &references.join("reference-data"),
            "NEW",
            "2026-01-01",
            &BTreeMap::new(),
        );
        assert!(
            refused.is_err_and(|e| e.to_string().contains("vincolato a un manifest")),
            "{schemas:?}"
        );
    }
    assert_eq!(fs::read_dir(relative.join("schemas")).unwrap().count(), 0);
}

/// T-UR-032: a second section beside the first is outside the regional layout.
/// It is refused where it starts, by the library and by the CLI, instead of
/// being dropped. Notes beside the grid stay allowed.
#[test]
fn a_section_beside_the_first_is_refused_at_its_own_cell() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("input.xlsx");
    let grid = |sheet: &mut rust_xlsxwriter::Worksheet, row: u32, column: u16, title: &str| {
        if !title.is_empty() {
            sheet.write(row, column, title).unwrap();
        }
        let header = [
            "N",
            "Chiave",
            "Descrizione Campo",
            "LUNGH.",
            "POS. INIZ.",
            "TIPO",
            "OBB",
        ];
        for (i, label) in header.iter().enumerate() {
            sheet.write(row + 1, column + i as u16, *label).unwrap();
        }
        for (i, value) in ["1", "X", "Codice"].iter().enumerate() {
            sheet.write(row + 2, column + i as u16, *value).unwrap();
        }
        sheet.write(row + 2, column + 3, 3).unwrap();
        sheet.write(row + 2, column + 4, 1).unwrap();
        sheet.write(row + 2, column + 5, "AN").unwrap();
        sheet.write(row + 2, column + 6, "OBB").unwrap();
    };
    // (first grid, second grid, its title, cell reported)
    for (first, second, title, cell) in [
        ((0, 0), Some((5, 8)), "2. TRACCIATO Secondo", Some((6, 9))),
        ((0, 0), Some((0, 8)), "2. TRACCIATO Secondo", Some((1, 9))),
        ((0, 0), Some((5, 8)), "", Some((7, 9))),
        ((5, 8), Some((0, 0)), "2. TRACCIATO Secondo", Some((6, 9))),
        ((0, 0), Some((4, 0)), "2. TRACCIATO Secondo", None),
        ((0, 0), None, "", None),
    ] {
        let mut book = Workbook::new();
        let sheet = book.add_worksheet();
        grid(sheet, first.0, first.1, "1. TRACCIATO Primo");
        if let Some((row, column)) = second {
            grid(sheet, row, column, title);
        }
        sheet
            .write(2, 20, "Nota: N e Chiave come da disciplinare")
            .unwrap();
        book.save(&path).unwrap();
        let schemas = root.path().join("schemas");
        let refs = root.path().join("reference-data");
        for dir in [&schemas, &refs] {
            let _ = fs::remove_dir_all(dir);
            fs::create_dir(dir).unwrap();
        }
        let cli = std::process::Command::new(env!("CARGO_BIN_EXE_lintra"))
            .args(["schema", "import-structure", "--flow", "PROVA", "--date"])
            .args(["2026-03", "--save", "--input"])
            .arg(&path)
            .arg("--schema-dir")
            .arg(&schemas)
            .arg("--reference-data-dir")
            .arg(&refs)
            .output()
            .unwrap();
        let read = StructuralWorkbook::read(&path);
        let Some(cell) = cell else {
            assert_eq!(
                read.unwrap().traces().len(),
                1 + usize::from(second.is_some())
            );
            assert!(cli.status.success(), "{cli:?}");
            continue;
        };
        let error = read.unwrap_err();
        assert!(
            matches!(&error, ImportError::Cell { row, column, .. } if (*row, *column) == cell),
            "{cell:?}: {error}"
        );
        assert_eq!(cli.status.code(), Some(1));
        assert!(
            String::from_utf8_lossy(&cli.stderr).contains(&structural_import_error(&error)),
            "{cli:?}"
        );
        assert_eq!(fs::read_dir(&schemas).unwrap().count(), 0);
    }
}

/// T-UR-034: what the catalog does not list still occupies its name. The
/// version proposed is the first whose path is free, also after a collision.
#[test]
fn the_proposed_version_avoids_names_the_catalog_does_not_list() {
    let dir = tempfile::tempdir().unwrap();
    let schemas = dir.path().join("schemas");
    let references = dir.path().join("reference-data");
    let flow = schemas.join("ESEMPIO");
    fs::create_dir_all(flow.join("2026-03.struttura.1")).unwrap();
    fs::write(flow.join("2026-03.struttura.1/appunti.txt"), b"keep").unwrap();
    fs::write(flow.join("2026-03.struttura.3"), b"file").unwrap();
    fs::create_dir(&references).unwrap();
    let book =
        StructuralWorkbook::read(Path::new("tests/fixtures/structural/regionale.xlsx")).unwrap();
    let choices = BTreeMap::from([(4, "N".into())]);
    let prepare = || {
        book.prepare(&schemas, &references, "ESEMPIO", "2026-03", &choices)
            .unwrap()
    };
    let plan = prepare();
    assert_eq!(plan.schema().schema_version, "2026-03.struttura.2");
    assert!(plan.existing().is_empty());
    plan.publish(false).unwrap();
    assert!(flow.join("2026-03.struttura.2/flow.json").is_file());
    // Occupied between the preview and the confirmation.
    let plan = prepare();
    assert_eq!(plan.schema().schema_version, "2026-03.struttura.4");
    fs::create_dir(flow.join("2026-03.struttura.4")).unwrap();
    let error = plan.publish(true).unwrap_err();
    assert!(structural_import_error(error.as_ref()).contains("Ripeti"));
    prepare().publish(true).unwrap();
    assert!(flow.join("2026-03.struttura.5/flow.json").is_file());
    assert_eq!(
        fs::read(flow.join("2026-03.struttura.1/appunti.txt")).unwrap(),
        b"keep"
    );
    assert_eq!(fs::read(flow.join("2026-03.struttura.3")).unwrap(), b"file");
    assert_eq!(
        fs::read_dir(flow.join("2026-03.struttura.4"))
            .unwrap()
            .count(),
        0
    );
}

/// T-UR-038: the pair beside a program kept in an ordinary folder accepts the
/// import; the one inside an installation does not.
#[test]
fn a_catalog_beside_the_program_accepts_imports_unless_it_is_installed() {
    let dir = target_dir::target_dir();
    let home = fs::canonicalize(dir.path()).unwrap();
    let program = home.join(format!("lintra{}", std::env::consts::EXE_SUFFIX));
    fs::hard_link(env!("CARGO_BIN_EXE_lintra"), &program).unwrap();
    for name in ["schemas", "reference-data"] {
        fs::create_dir(home.join(name)).unwrap();
    }
    let run = |folder: Option<&Path>, extra: &[&str]| {
        let mut command = std::process::Command::new(&program);
        for name in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
            command.env_remove(name);
        }
        if let Some(folder) = folder {
            command.env("ProgramFiles", folder);
        }
        command
            .args(["schema", "import-structure", "--flow", "ESEMPIO", "--date"])
            .args(["2026-03", "--field-type", "4=N", "--input"])
            .arg("tests/fixtures/structural/regionale.xlsx")
            .arg("--schema-dir")
            .arg(home.join("schemas"))
            .arg("--reference-data-dir")
            .arg(home.join("reference-data"))
            .args(extra)
            .output()
            .unwrap()
    };
    let refused = |output: std::process::Output| {
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert_eq!(fs::read_dir(home.join("schemas")).unwrap().count(), 0);
    };
    refused(run(home.parent(), &["--save"]));
    fs::write(home.join("uninstall.exe"), b"").unwrap();
    refused(run(None, &["--save"]));
    fs::remove_file(home.join("uninstall.exe")).unwrap();
    assert!(run(None, &[]).status.success());
    assert_eq!(fs::read_dir(home.join("schemas")).unwrap().count(), 0);
    let saved = run(None, &["--save"]);
    assert!(saved.status.success(), "{saved:?}");
    assert!(
        home.join("schemas/ESEMPIO/2026-03.struttura.1/flow.json")
            .is_file()
    );
}

/// T-UR-035: the last byte of a record may be u32::MAX, never beyond it.
#[test]
fn the_last_byte_of_a_trace_may_be_the_largest_coordinate() {
    const MAX: u32 = u32::MAX;
    let read = |rows: &[(u32, u32)]| {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("spec.xlsx");
        let mut book = Workbook::new();
        let sheet = book.add_worksheet();
        sheet.write(0, 0, "1. TRACCIATO Limite").unwrap();
        for (i, h) in [
            "N",
            "Chiave",
            "Descrizione Campo",
            "LUNGH.",
            "POS. INIZ.",
            "TIPO",
            "OBB",
        ]
        .iter()
        .enumerate()
        {
            sheet.write(1, i as u16, *h).unwrap();
        }
        for (i, (length, start)) in rows.iter().enumerate() {
            let r = i as u32 + 2;
            sheet.write(r, 0, (i + 1).to_string()).unwrap();
            if i == 0 {
                sheet.write(r, 1, "X").unwrap();
            }
            sheet.write(r, 2, format!("Campo {i}")).unwrap();
            sheet.write(r, 3, *length).unwrap();
            sheet.write(r, 4, *start).unwrap();
            sheet.write(r, 5, "AN").unwrap();
            sheet.write(r, 6, "OBB").unwrap();
        }
        book.save(&path).unwrap();
        StructuralWorkbook::read(&path)
    };
    for rows in [vec![(MAX, 1)], vec![(3, 1), (MAX - 3, 4)], vec![(5, 1)]] {
        let book = read(&rows).unwrap();
        let last = rows.iter().map(|(length, _)| length).sum::<u32>();
        assert_eq!(book.traces()[0].fields.last().unwrap().last_byte(), last);
        let mut raw = book
            .compile("LIMITE", "2026-03", &[], &BTreeMap::new())
            .unwrap();
        assert_eq!(raw.traces[0].record_length, last);
        raw.encoding.resolved = Some(lintra::RawResolvedEncoding::Utf8);
        lintra::SchemaCompiler.compile(raw).unwrap();
    }
    for (rows, at) in [
        (vec![(3, 1), (MAX - 2, 4)], (4, 4)),
        (vec![(MAX, 1), (1, MAX)], (4, 5)),
        (vec![(MAX, 1), (1, 1)], (4, 5)),
        (vec![(3, 0)], (3, 5)),
        (vec![(3, 1), (1, 5)], (4, 5)),
    ] {
        assert!(
            matches!(read(&rows), Err(ImportError::Cell { row, column, .. }) if (row, column) == at),
            "{rows:?}"
        );
    }
}

/// T-UR-037: a catalog whose reference folder is missing, or is a file, could
/// not be used afterwards, so nothing is proposed or saved in it.
#[test]
fn the_external_pair_is_checked_before_the_import() {
    for file in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let schemas = root.path().join("schemas");
        let refs = root.path().join("reference-data");
        fs::create_dir(&schemas).unwrap();
        if file {
            fs::write(&refs, b"").unwrap();
        }
        let path = root.path().join("spec.xlsx");
        fixture(&path, "");
        for save in [false, true] {
            let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_lintra"));
            command
                .args(["schema", "import-structure", "--flow", "ESEMPIO"])
                .args(["--date", "2026-03", "--input"])
                .arg(&path)
                .arg("--schema-dir")
                .arg(&schemas)
                .arg("--reference-data-dir")
                .arg(&refs);
            if save {
                command.arg("--save");
            }
            let out = command.output().unwrap();
            assert_eq!(out.status.code(), Some(1));
            assert!(out.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&out.stderr).contains("quella dei dati di riferimento")
            );
            assert_eq!(fs::read_dir(&schemas).unwrap().count(), 0);
        }
        // The folder can also go away between the proposal and the saving.
        let _ = fs::remove_file(&refs);
        fs::create_dir(&refs).unwrap();
        let plan = StructuralWorkbook::read(&path)
            .unwrap()
            .prepare(&schemas, &refs, "ESEMPIO", "2026-03", &BTreeMap::new())
            .unwrap();
        fs::remove_dir(&refs).unwrap();
        assert!(plan.publish(true).is_err());
        assert_eq!(fs::read_dir(&schemas).unwrap().count(), 0);
    }
}

/// T-UR-036: a pipe without a writer is refused instead of awaited. Only the
/// harness has a timeout.
#[cfg(target_os = "linux")]
#[test]
fn a_named_pipe_workbook_is_refused_without_waiting() {
    use std::os::unix::ffi::OsStrExt;
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("spec.xlsx");
    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: a valid NUL-terminated path inside this test's own directory.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    let (done, answer) = std::sync::mpsc::channel();
    std::thread::spawn(move || done.send(StructuralWorkbook::read(&path).is_err()));
    assert_eq!(
        answer.recv_timeout(std::time::Duration::from_secs(10)),
        Ok(true)
    );
}
