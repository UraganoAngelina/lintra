//! Per-account data root of the desktop app (U-OPS-03, D03, G-OPS1).
//!
//! The root is `Lintra` under the OS per-account local data directory:
//! `%LOCALAPPDATA%\Lintra` on Windows (ADR-MIG-002: never the Roaming
//! profile, which a domain may copy to a server), `$XDG_DATA_HOME/Lintra` or
//! `~/.local/share/Lintra` on Linux. Inside it:
//! - `spool`: run spools, historical audit spools and the XLSX temporaries
//!   that live in a report's spool, instead of the system temporary
//!   directory;
//! - `archives`: where the app creates new historical archives.
//!
//! Both are `PrivateDirectory`s of the core: created owner-only when absent,
//! verified and never repaired when present, held open for the life of the
//! process. When either cannot be provisioned the app reports why
//! (`app_info.account_data`) and starts no run, read or archive creation:
//! it never falls back to the shared system temporary directory.
//!
//! The root itself is not a private directory on Windows: `config` and
//! `webview` (T-MIG-P8-04) already live there with the ACL inherited from
//! `%LOCALAPPDATA%`, which other standard accounts cannot open. On Unix a
//! missing root is created 0700, and the core refuses an existing one that
//! other accounts can write to.
use lintra::{PersistenceError, PrivateDirectory};
use std::path::Path;

/// Provisioned directories, held for as long as the app runs.
pub(crate) struct AccountData {
    spool: PrivateDirectory,
    archives: PrivateDirectory,
}

impl AccountData {
    /// Provision `<local_data>/Lintra/{spool,archives}`; the error is the
    /// `app_info.account_data` value the renderer shows.
    pub(crate) fn provision(local_data: &Path) -> Result<Self, &'static str> {
        let root = local_data.join("Lintra");
        create_root(&root).map_err(|_| "unavailable")?;
        let private = |name: &str| PrivateDirectory::provision(&root.join(name)).map_err(reason);
        Ok(Self {
            spool: private("spool")?,
            archives: private("archives")?,
        })
    }
    pub(crate) fn spool(&self) -> &Path {
        self.spool.path()
    }
    pub(crate) fn archives(&self) -> &Path {
        self.archives.path()
    }
}

/// The reason the operator can act on; the path is never part of it.
fn reason(error: PersistenceError) -> &'static str {
    match error {
        PersistenceError::UnsafeStorageLocation => "unsafe",
        PersistenceError::UnsupportedStorageFilesystem => "filesystem",
        _ => "unavailable",
    }
}

#[cfg(unix)]
fn create_root(root: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    // Applies to the directories this call creates; existing ones are judged
    // by the core's ancestor check, not changed.
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(root)
}
#[cfg(not(unix))]
fn create_root(root: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A local data directory on the workspace filesystem (the core refuses
    /// tmpfs), private like an account profile.
    pub(crate) fn local_data() -> tempfile::TempDir {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/account-tests");
        std::fs::create_dir_all(&base).unwrap();
        tempfile::Builder::new().tempdir_in(base).unwrap()
    }

    #[test]
    fn the_account_root_is_provisioned_private_and_reopened_as_is() {
        let local = local_data();
        let account = AccountData::provision(local.path()).unwrap();
        let root = local.path().join("Lintra");
        assert_eq!(account.spool(), root.join("spool"));
        assert_eq!(account.archives(), root.join("archives"));
        std::fs::write(root.join("spool").join("leftover"), b"synthetic").unwrap();
        drop(account);
        // Continuity: a second start finds the same directories and contents.
        let again = AccountData::provision(local.path()).unwrap();
        assert!(again.spool().join("leftover").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o7777;
            assert_eq!(mode(&root), 0o700);
            assert_eq!(mode(again.spool()), 0o700);
            assert_eq!(mode(again.archives()), 0o700);
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_widened_directory_is_refused_and_left_as_found() {
        use std::os::unix::fs::PermissionsExt;
        let local = local_data();
        drop(AccountData::provision(local.path()).unwrap());
        let archives = local.path().join("Lintra/archives");
        std::fs::set_permissions(&archives, std::fs::Permissions::from_mode(0o750)).unwrap();
        assert_eq!(AccountData::provision(local.path()).err(), Some("unsafe"));
        assert_eq!(
            std::fs::metadata(&archives).unwrap().permissions().mode() & 0o7777,
            0o750
        );
        // A root other accounts may write to is refused as well.
        std::fs::set_permissions(&archives, std::fs::Permissions::from_mode(0o700)).unwrap();
        let root = local.path().join("Lintra");
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert_eq!(AccountData::provision(local.path()).err(), Some("unsafe"));
    }

    #[test]
    fn a_root_that_cannot_be_made_is_unavailable() {
        let local = local_data();
        std::fs::write(local.path().join("Lintra"), b"not a directory").unwrap();
        assert_eq!(
            AccountData::provision(local.path()).err(),
            Some("unavailable")
        );
    }
}
