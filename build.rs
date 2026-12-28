//! Build provenance only: no build-host path is used by the executable.
use std::path::Path;
use std::process::Command;

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// Whether Git at `root` describes these sources. An archive unpacked inside
/// another project finds that project's repository: there `root` is either below
/// the top level or not tracked (T-UR-187). Linked worktrees pass.
fn owns_sources(root: &Path) -> bool {
    git(root, &["rev-parse", "--show-prefix"]).is_some_and(|prefix| prefix.is_empty())
        && git(root, &["ls-files", "--error-unmatch", "build.rs"]).is_some()
}

/// The commit to declare for the sources in `root`: `given` when supplied,
/// otherwise their own Git HEAD. Anything but a full hash is `unavailable`.
pub fn commit(root: &Path, given: Option<String>) -> String {
    given
        .or_else(|| {
            owns_sources(root)
                .then(|| git(root, &["rev-parse", "HEAD"]))
                .flatten()
        })
        .filter(|value| value.len() == 40 && value.bytes().all(|b| b.is_ascii_hexdigit()))
        .unwrap_or_else(|| "unavailable".into())
}

/// Git-free source archives explicitly report unavailable provenance. Release
/// builders may supply a full hexadecimal commit without requiring Git at runtime.
pub fn main() {
    println!("cargo:rerun-if-env-changed=LINTRA_BUILD_COMMIT");
    // Cargo runs build scripts in the directory of the package.
    let root = Path::new(".");
    if owns_sources(root) {
        // Follow Git's own paths so linked worktrees and packed refs also rebuild.
        for name in ["HEAD", "index", "packed-refs"] {
            if let Some(path) = git(root, &["rev-parse", "--git-path", name]) {
                println!("cargo:rerun-if-changed={path}");
            }
        }
        if let Some(reference) = git(root, &["symbolic-ref", "-q", "HEAD"])
            && let Some(path) = git(root, &["rev-parse", "--git-path", &reference])
        {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    let commit = commit(root, std::env::var("LINTRA_BUILD_COMMIT").ok());
    println!("cargo:rustc-env=LINTRA_BUILD_COMMIT={commit}");
    // The optimization Cargo really applies, for the reports of the benchmarks:
    // debug assertions say nothing about it (T-UR-144).
    let opt_level = std::env::var("OPT_LEVEL").unwrap_or_else(|_| "unavailable".into());
    println!("cargo:rustc-env=LINTRA_OPT_LEVEL={opt_level}");
}
