//! Local filesystem boundaries shared by storage and explicit key loading.
//! Creation is explicit and private; opening never
//! repairs permissions or follows a path into a different archive silently.
use crate::PersistenceError;
use std::{
    fs::{self, File, OpenOptions},
    path::{Component, Path, PathBuf},
};

pub(super) mod key;

pub(super) struct RootGuard {
    pub path: PathBuf,
    _directory: File,
}
#[cfg(test)]
pub(super) type Check = Box<dyn FnOnce() -> Result<(), PersistenceError>>;
#[cfg(test)]
thread_local! {
    /// Runs once between the checks of a root and its creation, so tests can
    /// let a concurrent caller take the path at exactly that point.
    pub(super) static BEFORE_CREATE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        std::cell::RefCell::new(None);
    /// Runs once right after a root is created, before its checks; an error
    /// stands for a check that refuses the new folder.
    pub(super) static AFTER_CREATE: std::cell::RefCell<Option<Check>> =
        std::cell::RefCell::new(None);
}
fn bad() -> PersistenceError {
    PersistenceError::UnsafeStorageLocation
}
pub(super) fn root(path: &Path, create: bool) -> Result<RootGuard, PersistenceError> {
    checked_root(path, create, false)
}
/// U-OPS-06 R1-01: a root this call creates itself. The creation is the
/// atomic reservation: a path that exists, or that a concurrent caller
/// creates after any check, is `StorageAlreadyExists`, so whatever the
/// returned root holds belongs to the caller.
pub(super) fn new_root(path: &Path) -> Result<RootGuard, PersistenceError> {
    checked_root(path, true, true)
}
fn checked_root(path: &Path, create: bool, new: bool) -> Result<RootGuard, PersistenceError> {
    if !path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
        || path.file_name().is_none()
    {
        return Err(bad());
    }
    let mut prefix = PathBuf::new();
    for component in path.components() {
        prefix.push(component.as_os_str());
        if matches!(component, Component::Prefix(_) | Component::RootDir) {
            continue;
        }
        match fs::symlink_metadata(&prefix) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || reparse(&meta) {
                    return Err(bad());
                }
                check_ancestor(&meta)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && create && prefix == path => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(PersistenceError::StorageUninitialized);
            }
            Err(_) => return Err(PersistenceError::StorageUnavailable),
        }
    }
    if new || (create && !path.exists()) {
        #[cfg(test)]
        if let Some(hook) = BEFORE_CREATE.with(|h| h.borrow_mut().take()) {
            hook();
        }
        create_directory(path)?;
    }
    let checked = (|| {
        #[cfg(test)]
        if let Some(hook) = AFTER_CREATE.with(|h| h.borrow_mut().take()) {
            hook()?;
        }
        if !path.is_dir() {
            return Err(bad());
        }
        let directory = open_directory(path)?;
        check_private(path, &directory.metadata().map_err(|_| bad())?, true)?;
        check_filesystem(path)?;
        Ok(directory)
    })();
    let directory = match checked {
        Ok(directory) => directory,
        Err(error) => {
            // U-OPS-08 (R2-01 of U-OPS-06): a folder `new_root` reserved
            // but then refused is this call's own; remove it while still
            // empty, so the name is free again. `remove_dir` never removes a
            // folder something else has written into.
            if new {
                let _ = fs::remove_dir(path);
            }
            return Err(error);
        }
    };
    Ok(RootGuard {
        path: path.to_owned(),
        _directory: directory,
    })
}
/// U-OPS-03 R1-01: the existing directory that holds private directories.
/// Whoever may modify it could rename or replace a private child, whatever
/// the child's own permissions: its owner must be this user or the OS, and
/// no other account may modify it. Refused, never repaired.
pub(super) fn container(path: &Path) -> Result<(), PersistenceError> {
    let meta = fs::symlink_metadata(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => PersistenceError::StorageUninitialized,
        _ => PersistenceError::StorageUnavailable,
    })?;
    if meta.file_type().is_symlink() || reparse(&meta) || !meta.is_dir() {
        return Err(bad());
    }
    check_container(path, &meta)
}
pub(super) fn check_files(root: &Path, create: bool) -> Result<(), PersistenceError> {
    check_files_with_hook(root, create, |_, _| {})
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FileCheckStage {
    BeforeMetadata,
    BeforePrivacy,
}
/// The production callback is empty; tests can make the short-lived journal
/// disappear at the precise preflight boundary instead of relying on timing.
pub(super) fn check_files_with_hook(
    root: &Path,
    create: bool,
    mut hook: impl FnMut(&Path, FileCheckStage),
) -> Result<(), PersistenceError> {
    let entries = fs::read_dir(root).map_err(|_| PersistenceError::StorageUnavailable)?;
    for entry in entries {
        let entry = entry.map_err(|_| PersistenceError::StorageUnavailable)?;
        if create {
            return Err(PersistenceError::StorageAlreadyExists);
        }
        let name = entry.file_name();
        if name != "lintra.db" && name != "lintra.db-journal" {
            return Err(bad());
        }
        let journal = name == "lintra.db-journal";
        hook(&entry.path(), FileCheckStage::BeforeMetadata);
        let meta = fs::symlink_metadata(entry.path()).map_err(|error| {
            // SQLite legitimately deletes its optional rollback journal. The
            // inventory was invalidated: fail this open and require a fresh
            // complete preflight, rather than accepting an unchecked entry.
            if journal && error.kind() == std::io::ErrorKind::NotFound {
                PersistenceError::StorageBusy
            } else {
                bad()
            }
        })?;
        if !meta.is_file() || meta.file_type().is_symlink() || reparse(&meta) {
            return Err(bad());
        }
        hook(&entry.path(), FileCheckStage::BeforePrivacy);
        let privacy = check_private(&entry.path(), &meta, false);
        // Windows queries the named ACL after metadata. Preserve every ACL or
        // permission rejection while the object exists; only a confirmed
        // disappeared journal can make this failed check transient. Keys,
        // directory handles and mandatory database checks are unchanged.
        if privacy.is_err()
            && journal
            && matches!(fs::symlink_metadata(entry.path()), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
        {
            return Err(PersistenceError::StorageBusy);
        }
        privacy?;
    }
    Ok(())
}
/// The database this call creates, empty and private. Only success makes the
/// file the caller's: one that exists is `StorageAlreadyExists`, and one that
/// fails its own checks is removed here (T-UR-064).
///
/// Close the handle before SQLite takes any lock on the file: see `database`.
pub(super) fn new_database(root: &Path) -> Result<File, PersistenceError> {
    let path = root.join("lintra.db");
    let file = open_database(&path, true)?;
    if let Err(error) = check_database(&path, &file) {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(error);
    }
    Ok(file)
}
/// Checks the existing database and returns the handle to keep on it, if any.
///
/// Windows keeps one, which denies deleting or renaming the file. On Unix the
/// file is never opened here: closing any descriptor of it drops every fcntl
/// lock the process holds on it, SQLite's included, and lets another process
/// write during a commit (T-UR-065). SQLite itself opens it with NOFOLLOW.
pub(super) fn database(root: &Path) -> Result<Option<File>, PersistenceError> {
    let path = root.join("lintra.db");
    #[cfg(windows)]
    let (file, meta) = {
        let file = open_database(&path, false)?;
        check_database(&path, &file)?;
        let meta = file.metadata().map_err(|_| bad())?;
        (Some(file), meta)
    };
    #[cfg(unix)]
    let (file, meta) = {
        let meta = fs::symlink_metadata(&path).map_err(unopened)?;
        if !meta.is_file() {
            return Err(bad());
        }
        check_private(&path, &meta, false)?;
        if meta.permissions().readonly() {
            return Err(PersistenceError::StorageUnavailable);
        }
        (None, meta)
    };
    if meta.len() == 0 {
        return Err(PersistenceError::StorageUninitialized);
    }
    Ok(file)
}
fn unopened(error: std::io::Error) -> PersistenceError {
    match error.kind() {
        std::io::ErrorKind::NotFound => PersistenceError::StorageUninitialized,
        std::io::ErrorKind::AlreadyExists => PersistenceError::StorageAlreadyExists,
        _ => PersistenceError::StorageUnavailable,
    }
}
fn open_database(path: &Path, create: bool) -> Result<File, PersistenceError> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(create);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::*;
        options
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    options.open(path).map_err(unopened)
}
fn check_database(path: &Path, file: &File) -> Result<(), PersistenceError> {
    let meta = file.metadata().map_err(|_| bad())?;
    if !meta.is_file() || reparse(&meta) {
        return Err(bad());
    }
    check_private(path, &meta, false)
}
#[cfg(unix)]
fn reparse(_: &fs::Metadata) -> bool {
    false
}
#[cfg(windows)]
fn reparse(m: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    m.file_attributes() & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT != 0
}
#[cfg(unix)]
fn check_ancestor(m: &fs::Metadata) -> Result<(), PersistenceError> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    // SAFETY: geteuid has no arguments or pointer preconditions.
    if ancestor_is_safe(m.uid(), m.permissions().mode(), unsafe { libc::geteuid() }) {
        Ok(())
    } else {
        Err(bad())
    }
}
/// Whether no other ordinary account can rename an entry of the directory: its
/// owner always can, sticky bit or not (T-UR-084), and so can whoever writes
/// in a shared folder without it.
#[cfg(unix)]
fn ancestor_is_safe(owner: u32, mode: u32, user: u32) -> bool {
    (owner == user || owner == 0) && (mode & 0o022 == 0 || mode & 0o1000 != 0)
}
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    #[test]
    fn only_this_account_or_root_may_own_an_ancestor() {
        for (owner, mode, safe) in [
            (1000, 0o755, true),
            (0, 0o755, true),
            (0, 0o1777, true),
            (1000, 0o1777, true),
            (0, 0o777, false),
            (1000, 0o775, false),
            (1001, 0o1777, false),
            (1001, 0o755, false),
            (1001, 0o700, false),
        ] {
            assert_eq!(
                ancestor_is_safe(owner, mode, 1000),
                safe,
                "{owner} {mode:o}"
            );
        }
    }

    /// The real check on the real owner: what this account may not own is
    /// refused before anything is created.
    #[test]
    fn a_shared_parent_is_refused_before_the_root_exists() {
        fs::create_dir_all("target").unwrap();
        let parent = tempfile::tempdir_in("target").unwrap();
        let path = std::path::absolute(parent.path()).unwrap();
        for (mode, safe) in [(0o777, false), (0o1777, true)] {
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
            assert_eq!(
                check_ancestor(&fs::metadata(&path).unwrap()).is_ok(),
                safe,
                "{mode:o}"
            );
            assert_eq!(root(&path.join("archive"), true).is_ok(), safe, "{mode:o}");
            assert_eq!(path.join("archive").exists(), safe);
        }
        let owner = fs::metadata(&path).unwrap().uid();
        assert!(!ancestor_is_safe(owner, 0o1777, owner + 1));
    }
}
#[cfg(windows)]
fn check_ancestor(_: &fs::Metadata) -> Result<(), PersistenceError> {
    Ok(())
}
/// Owned by this user or root, and not writable by group or others (a
/// sticky bit is no excuse here: the container is not a shared directory).
#[cfg(unix)]
fn check_container(_: &Path, m: &fs::Metadata) -> Result<(), PersistenceError> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    // SAFETY: geteuid has no arguments or pointer preconditions.
    let uid = unsafe { libc::geteuid() };
    if (m.uid() != uid && m.uid() != 0) || m.permissions().mode() & 0o022 != 0 {
        return Err(bad());
    }
    Ok(())
}
#[cfg(unix)]
fn create_directory(p: &Path) -> Result<(), PersistenceError> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new()
        .mode(0o700)
        .create(p)
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => PersistenceError::StorageAlreadyExists,
            _ => bad(),
        })
}
#[cfg(unix)]
fn open_directory(p: &Path) -> Result<File, PersistenceError> {
    use std::os::unix::fs::OpenOptionsExt;
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(p)
        .map_err(|_| bad())
}
#[cfg(unix)]
fn check_private(_: &Path, m: &fs::Metadata, dir: bool) -> Result<(), PersistenceError> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    // SAFETY: geteuid has no arguments or pointer preconditions.
    let uid = unsafe { libc::geteuid() };
    if m.uid() != uid
        || m.permissions().mode() & 0o7777 != if dir { 0o700 } else { 0o600 }
        || (!dir && m.nlink() != 1)
    {
        return Err(bad());
    }
    Ok(())
}
#[cfg(target_os = "linux")]
fn check_filesystem(p: &Path) -> Result<(), PersistenceError> {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::CString::new(p.as_os_str().as_bytes()).map_err(|_| bad())?;
    let mut info = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: a NUL-terminated path and correctly sized writable statfs storage.
    if unsafe { libc::statfs(name.as_ptr(), info.as_mut_ptr()) } != 0 {
        return Err(bad());
    }
    // SAFETY: successful statfs initialized the complete structure.
    let kind = unsafe { info.assume_init() }.f_type as u64;
    // ext4 on the Linux native runner, Btrfs on the development fixture volume.
    // Other filesystems need their own qualification; never relax durability.
    if !matches!(kind, 0xef53 | 0x9123683e) {
        return Err(PersistenceError::UnsupportedStorageFilesystem);
    }
    Ok(())
}
#[cfg(all(unix, not(target_os = "linux")))]
fn check_filesystem(_: &Path) -> Result<(), PersistenceError> {
    Err(PersistenceError::UnsupportedStorageFilesystem)
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::{check_container, check_filesystem, check_private, create_directory, open_directory};
