// Scratch directory of one test, in the folder Cargo itself creates for the
// integration tests: a clean checkout with an external target has no `target`
// (T-UR-151). tempfile follows the umask, and the archives refuse an ancestor
// other accounts may write, so on Unix the mode is explicit (T-UR-152).
pub fn target_dir() -> tempfile::TempDir {
    let mut builder = tempfile::Builder::new();
    builder.prefix("lintra-test-");
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
    builder.tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap()
}
