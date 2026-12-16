//! Per-account data root of the desktop app (U-OPS-03, D03, G-OPS1).
//!
//! The root is `Lintra` under the OS per-account local data directory:
//! `%LOCALAPPDATA%\Lintra` on Windows (ADR-MIG-002: never the Roaming
//! profile, which a domain may copy to a server), `$XDG_DATA_HOME/Lintra` or
//! `~/.local/share/Lintra` on Linux. Inside it:
//! - `spool`: run spools, historical audit spools and the XLSX temporaries
//!   that live in a report's spool, instead of the system temporary
//!   directory;
//! - `archives`: where the app creates new historical archives;
//! - `backups`: where the app writes verified archive backups (U-OPS-06,
//!   BACKUP-B), one new folder each;
//! - `storico` (M-FLUSSI-02, D-09): the default historical archive of each
//!   flow (`storico-<flusso>`), the archives an import replaced, the
//!   approval files of the automatic commits (`approvazioni`) and the
//!   account's remembered Key ID, key file location and chosen archives
//!   (`impostazioni.json`, S-02): locations, never the key;
//! - `schemas` and `reference-data`: the default external schema bundle
//!   (M-FLUSSI-02, S-01), used when DET A.1 levels 1–3 select none. Plain
//!   folders the operator may fill: they hold schemas, never personal data.
//!
//! All are `PrivateDirectory`s of the core: created owner-only when absent,
//! verified and never repaired when present, kept for the life of the
//! process. When one cannot be provisioned the app reports why
//! (`app_info.account_data`) and starts no run, diff, archive creation or backup:
//! it never falls back to the shared system temporary directory.
//!
//! The root itself is not a private directory on Windows: `config` and
//! `webview` (T-MIG-P8-04) already live there with the ACL inherited from
//! `%LOCALAPPDATA%` (user, System, Administrators). It is checked instead as
//! the container of the two (`PrivateDirectory::verify_container`, R1-01):
//! whoever may modify it could rename or replace them, so a root owned by
//! someone else or modifiable by another account is refused as found. On
//! Unix a missing root is created 0700.
use lintra::{PersistenceError, PrivateDirectory};
use std::path::Path;

/// Provisioned directories, held for as long as the app runs.
pub(crate) struct AccountData {
    spool: PrivateDirectory,
    archives: PrivateDirectory,
    backups: PrivateDirectory,
    storico: PrivateDirectory,
    schemas: std::path::PathBuf,
    reference_data: std::path::PathBuf,
}

impl AccountData {
    /// Provision `<local_data>/Lintra/{spool,archives,backups}`; the error is the
    /// `app_info.account_data` value the renderer shows.
    pub(crate) fn provision(local_data: &Path) -> Result<Self, &'static str> {
        let root = local_data.join("Lintra");
        create_root(&root).map_err(|_| "unavailable")?;
        // Before anything is created inside it.
        PrivateDirectory::verify_container(&root).map_err(reason)?;
        let private = |name: &str| PrivateDirectory::provision(&root.join(name)).map_err(reason);
        let plain = |name: &str| {
            let path = root.join(name);
            std::fs::create_dir_all(&path)
                .map(|()| path)
                .map_err(|_| "unavailable")
        };
        Ok(Self {
            spool: private("spool")?,
            archives: private("archives")?,
            backups: private("backups")?,
            storico: private("storico")?,
            schemas: plain("schemas")?,
            reference_data: plain("reference-data")?,
        })
    }
    pub(crate) fn spool(&self) -> &Path {
        self.spool.path()
    }
    pub(crate) fn archives(&self) -> &Path {
        self.archives.path()
    }
    pub(crate) fn backups(&self) -> &Path {
        self.backups.path()
    }
    /// Per-flow historical archives and their settings (D-09, S-02).
    pub(crate) fn storico(&self) -> &Path {
        self.storico.path()
    }
    /// Default external bundle pair (S-01).
    pub(crate) fn bundle(&self) -> (&Path, &Path) {
        (&self.schemas, &self.reference_data)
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
    /// tmpfs), private like an account profile: made by the core, so the
    /// `Lintra` created inside inherits an ACL of this user and System only
    /// on Windows, whatever the workspace grants.
    struct Local {
        _dir: tempfile::TempDir,
        path: std::path::PathBuf,
    }
    impl Local {
        fn path(&self) -> &Path {
            &self.path
        }
    }
    fn local_data() -> Local {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/account-tests");
        std::fs::create_dir_all(&base).unwrap();
        let dir = tempfile::Builder::new().tempdir_in(base).unwrap();
        let path = dir.path().join("local");
        drop(PrivateDirectory::provision(&path).unwrap());
        Local { _dir: dir, path }
    }

    #[test]
    fn the_account_root_is_provisioned_private_and_reopened_as_is() {
        let local = local_data();
        let account = AccountData::provision(local.path()).unwrap();
        let root = local.path().join("Lintra");
        assert_eq!(account.spool(), root.join("spool"));
        assert_eq!(account.archives(), root.join("archives"));
        assert_eq!(account.backups(), root.join("backups"));
        assert_eq!(account.storico(), root.join("storico"));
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
            assert_eq!(mode(again.backups()), 0o700);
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
        for mode in [0o777, 0o770, 0o1777] {
            std::fs::set_permissions(&root, std::fs::Permissions::from_mode(mode)).unwrap();
            assert_eq!(AccountData::provision(local.path()).err(), Some("unsafe"));
            assert_eq!(
                std::fs::metadata(&root).unwrap().permissions().mode() & 0o7777,
                mode
            );
        }
    }

    /// R1-01: private `spool` and `archives` in a root another account may
    /// modify (here the local Users group): refused before anything is
    /// created, and the root's DACL is left as found.
    #[cfg(windows)]
    #[test]
    fn a_root_other_accounts_may_modify_is_refused_and_left_as_found() {
        let local = local_data();
        drop(AccountData::provision(local.path()).unwrap());
        let root = local.path().join("Lintra");
        let acl = || {
            let out = std::process::Command::new("icacls")
                .arg(&root)
                .output()
                .unwrap();
            assert!(out.status.success());
            out.stdout
        };
        let grant = std::process::Command::new("icacls")
            .arg(&root)
            .arg("/grant")
            .arg("*S-1-5-32-545:(M)")
            .status()
            .unwrap();
        assert!(grant.success());
        let widened = acl();
        std::fs::remove_dir(root.join("archives")).unwrap();
        assert_eq!(AccountData::provision(local.path()).err(), Some("unsafe"));
        assert_eq!(acl(), widened);
        assert!(!root.join("archives").exists());
        // Reading and listing for others is no reason to refuse.
        let reset = std::process::Command::new("icacls")
            .arg(&root)
            .arg("/remove:g")
            .arg("*S-1-5-32-545")
            .status()
            .unwrap();
        assert!(reset.success());
        let read = std::process::Command::new("icacls")
            .arg(&root)
            .arg("/grant")
            .arg("*S-1-5-32-545:(RX)")
            .status()
            .unwrap();
        assert!(read.success());
        AccountData::provision(local.path()).unwrap();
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
