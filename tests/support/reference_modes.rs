// The modes docs/REFERENCE_TREE.md accepts, on every directory and file under
// `root`: a fixture must not depend on the umask of who runs it (T-UR-152).
// Links are left alone; a test that varies one component does it afterwards.
pub fn settle(root: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::{fs, os::unix::fs::PermissionsExt};
        let kind = fs::symlink_metadata(root).unwrap().file_type();
        if kind.is_symlink() {
            return;
        }
        let mode = if kind.is_dir() { 0o755 } else { 0o644 };
        fs::set_permissions(root, fs::Permissions::from_mode(mode)).unwrap();
        if kind.is_dir() {
            for entry in fs::read_dir(root).unwrap() {
                settle(&entry.unwrap().path());
            }
        }
    }
    #[cfg(not(unix))]
    let _ = root;
}
