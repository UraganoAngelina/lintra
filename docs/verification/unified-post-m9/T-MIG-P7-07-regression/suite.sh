#!/usr/bin/env bash
# T-MIG-P7-07: the Linux steps of .github/workflows/ci.yml (job Verify),
# run on the candidate worktree. One log per step, exit codes in steps.txt.
# Windows-only steps and the cross-OS jobs cannot run here (NOT_RUN).
# Every step runs and is recorded; the script exits 1 if any failed (review R2).
set -u
FAILED=0
cd /home/alberto/Desktop/LINTRA/lintra-p7-07 || exit 1
[ "$(git rev-parse HEAD)" = c223a98a815c19549b794f465cbfd34dd467c372 ] || { echo "$PWD is not at the expected revision" >&2; exit 1; }
L=/home/alberto/.cache/lintra-p707/suite
mkdir -p "$L"
: > "$L/steps.txt"
T=x86_64-unknown-linux-gnu
step() {
  local name=$1; shift
  echo "== $name $(date +%T) $(grep MemAvailable /proc/meminfo)" >> "$L/steps.txt"
  "$@" > "$L/$name.log" 2>&1
  local code=$?
  echo "$name=$code" >> "$L/steps.txt"
  [ "$code" -eq 0 ] || FAILED=1
}
step python-tooling python3 -m unittest discover -s scripts/tests -v
step fmt cargo fmt --all -- --check
step clippy cargo clippy --workspace --all-targets --target $T --locked -j 4 -- -D warnings
step test cargo test --workspace --target $T --locked -j 4
step clippy-all-features cargo clippy --workspace --all-targets --all-features --target $T --locked -j 4 -- -D warnings
step test-all-features cargo test --workspace --all-features --target $T --locked -j 4
step linux-dir-sync cargo test -p lintra-ui --all-features --target $T --locked --test exports directory_sync_failure_after_rename_reports_the_published_file -- --exact --ignored
step core-no-default cargo test -p lintra --no-default-features --target $T --locked -j 4
step check-workspace python3 scripts/check_workspace.py
step missing-font env LINTRA_FONT_CHECK_TARGET=$T python3 ui/check_missing_font.py
step bench-validation cargo test --bench validation --target $T --locked -- --output target/benchmark-smoke.json --smoke
step bench-persistence cargo test --bench persistence --target $T --locked -- --output target/sqlite-smoke.json --smoke
step bench-persistence-profiles cargo test --bench persistence_profiles --target $T --locked -- --output target/persistence-profiles-smoke.json --smoke
rm -rf target/persistence-transfer
step sqlite-export env LINTRA_SQLITE_EXPORT_DIR=$PWD/target/persistence-transfer cargo test -p lintra --lib --target $T --locked persistence::sqlite::tests::qualification::export_native_snapshot_fixture -- --exact --ignored
step xtask-fmt cargo fmt --manifest-path xtask/Cargo.toml -- --check
step xtask-clippy cargo clippy --manifest-path xtask/Cargo.toml --all-targets --locked -- -D warnings
step xtask-test env LINTRA_TEST_BIN=$PWD/target/$T/debug/lintra cargo test --manifest-path xtask/Cargo.toml --locked -- --include-ignored
step build-release bash -o pipefail -c "cargo xtask build-release --target $T --verify-reproducible --verify-artifact | tee target/native-release.log"
step readme-smoke python3 scripts/readme_smoke.py --build-log target/native-release.log --output target/readme-smoke.json
rm -rf target/cross-os-bundle target/cross-os-jsonl
mkdir -p target/cross-os-bundle
step bundle-data cargo xtask bundle-data --input bundles/embedded --output-dir target/cross-os-bundle
step packaging-probe python3 tests/packaging_probe.py produce --build-log target/native-release.log --bundle target/cross-os-bundle/schemas-synthetic-embedded-v1.zip --output target/cross-os-jsonl
echo SUITE_DONE >> "$L/steps.txt"
exit "$FAILED"
