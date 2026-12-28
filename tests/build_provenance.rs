//! The commit declared by a build belongs to the Lintra sources (T-UR-187).
#[allow(dead_code)]
#[path = "../build.rs"]
mod build;
#[path = "support/target_dir.rs"]
mod target_dir;

use std::fs;
use std::path::Path;
use std::process::Command;

fn git(directory: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(directory)
        .args(["-c", "user.name=test", "-c", "user.email=test@invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// A repository with one commit that tracks `file`.
fn repository(directory: &Path, file: &str) -> String {
    fs::create_dir_all(directory).unwrap();
    fs::write(directory.join(file), "tracked").unwrap();
    git(directory, &["init", "-q"]);
    git(directory, &["add", file]);
    git(directory, &["commit", "-q", "-m", "one"]);
    git(directory, &["rev-parse", "HEAD"])
}

#[test]
fn an_archive_inside_another_project_has_no_commit() {
    let root = target_dir::target_dir();
    let project = root.path().join("project");
    repository(&project, "README.md");

    // Unpacked in a folder of the project, or over its top level.
    let archive = project.join("vendor/lintra");
    fs::create_dir_all(&archive).unwrap();
    for directory in [&archive, &project] {
        fs::write(directory.join("build.rs"), "archive").unwrap();
        assert_eq!(build::commit(directory, None), "unavailable");
    }

    // Even committed by that project: its HEAD is still not a Lintra commit.
    git(&project, &["add", "vendor"]);
    git(&project, &["commit", "-q", "-m", "vendored"]);
    assert_eq!(build::commit(&archive, None), "unavailable");
}

#[test]
fn a_checkout_and_a_linked_worktree_declare_their_head() {
    let root = target_dir::target_dir();
    let checkout = root.path().join("checkout");
    let head = repository(&checkout, "build.rs");
    assert_eq!(build::commit(&checkout, None), head);

    let linked = root.path().join("linked");
    git(
        &checkout,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            linked.to_str().unwrap(),
        ],
    );
    git(&checkout, &["commit", "-q", "--allow-empty", "-m", "two"]);
    assert_eq!(build::commit(&linked, None), head);
    assert_ne!(build::commit(&checkout, None), head);
}

#[test]
fn a_supplied_commit_wins_and_an_invalid_one_is_not_replaced() {
    let root = target_dir::target_dir();
    repository(root.path(), "build.rs");
    let given = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(build::commit(root.path(), Some(given.into())), given);
    assert_eq!(
        build::commit(root.path(), Some("main".into())),
        "unavailable"
    );
}
