//! Destinations and audit spool of an approval (U-CAD-06). The end-to-end
//! approval through `Configuration` is in `history/run/tests.rs`.
use super::*;

#[test]
fn audit_files_sit_beside_the_named_report() {
    let [diffs, summary] = audit_paths(Path::new("/x/r.jsonl"));
    assert_eq!(diffs, Path::new("/x/r.jsonl.audit.jsonl"));
    assert_eq!(summary, Path::new("/x/r.jsonl.audit-summary.json"));
}

/// Archive and spools are refused as folders, inputs and keys as files,
/// whatever the spelling; links, folders and relative paths fail closed.
#[test]
fn a_destination_is_never_protected_data() {
    let dir = tempfile::tempdir().unwrap();
    let base = fs::canonicalize(dir.path()).unwrap();
    let archive = base.join("archive");
    fs::create_dir(&archive).unwrap();
    let input = base.join("input.jsonl");
    fs::write(&input, b"x").unwrap();
    let protected = [ProtectedInput::capture(&input)];
    let roots = [archive.clone()];
    assert!(allowed(&base.join("free.jsonl"), &roots, &protected));
    assert!(!allowed(&archive.join("r.jsonl"), &roots, &protected));
    assert!(!allowed(&input, &roots, &protected));
    assert!(!allowed(
        &base.join("archive/../input.jsonl"),
        &roots,
        &protected
    ));
    assert!(!allowed(Path::new("relative.jsonl"), &roots, &protected));
    assert!(!allowed(&base.join("missing/r.jsonl"), &roots, &protected));
    fs::create_dir(base.join("folder.jsonl")).unwrap();
    assert!(!allowed(&base.join("folder.jsonl"), &roots, &protected));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&input, base.join("link.jsonl")).unwrap();
        assert!(!allowed(&base.join("link.jsonl"), &roots, &protected));
    }
}

/// Diffs stream to an owner-only spool; no summary means no audit.
#[test]
fn the_audit_spool_is_sealed_only_with_its_summary() {
    let root = tempfile::tempdir().unwrap();
    let spool = AuditSpool::create(Some(root.path()), "historical_preview").unwrap();
    assert!(!spool.completed());
    assert!(spool.seal().unwrap().is_none());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let spool = AuditSpool::create(Some(root.path()), "historical_preview").unwrap();
        let mode = fs::metadata(spool.directory.path())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}
