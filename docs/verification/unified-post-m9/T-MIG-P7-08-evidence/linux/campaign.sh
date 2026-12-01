#!/usr/bin/env bash
# T-MIG-P7-08 (G-MIG-7): Linux half of the P7 checkpoint on the gate SHA, product
# identical to integration 51d56d9. Security audit, native injection scenarios,
# privacy sessions and the P7-04 benchmark (bridge through the dispatcher, CLI,
# native), as in their tasks. Spools and inputs on disk (~/.cache), not tmpfs.
set -euo pipefail
WT=/home/alberto/Desktop/LINTRA/lintra-p7-08
O=/home/alberto/.cache/lintra-p708/linux
T=x86_64-unknown-linux-gnu
IN=/home/alberto/.cache/lintra-p708-inputs
TMP=/home/alberto/.cache/lintra-p708-tmp
cd $WT/apps/lintra-desktop
echo "== head $(git rev-parse HEAD) dirty=$(git status --porcelain | wc -l)"
mkdir -p $O $TMP
cargo build --manifest-path src-tauri/Cargo.toml --locked --release --target $T --features tauri/custom-protocol -j 6 > $O/build-desktop.log 2>&1
(cd ../.. && cargo build --release --features embedded-bundle --locked --target $T -p lintra --bin lintra -j 6) > $O/build-cli.log 2>&1
BIN=$PWD/src-tauri/target/$T/release/lintra-desktop
CLI=$WT/target/$T/release/lintra
sha256sum $BIN $CLI > $O/binaries.sha256; $CLI --version >> $O/binaries.sha256
echo "== security audit"; rc=0; python3 tests/security_audit.py > $O/security-audit.log 2>&1 || rc=$?; echo "security_audit=$rc"
echo "== injection"; rc=0; LINTRA_CAPTURE_ONLY=injection- python3 tests/native_capture.py $BIN $O/injection > $O/injection.log 2>&1 || rc=$?; echo "injection=$rc"
echo "== privacy"; rc=0; TMPDIR=$TMP python3 tests/privacy_capture.py $BIN $O/privacy > $O/privacy.log 2>&1 || rc=$?; echo "privacy=$rc"
echo "== perf: test binary"
TB=$(cargo test --manifest-path src-tauri/Cargo.toml --locked --release --target $T --features tauri/custom-protocol --no-run --message-format=json 2>/dev/null | python3 -c "import sys,json;print([j['executable'] for j in map(json.loads,sys.stdin) if j.get('reason')=='compiler-artifact' and j.get('executable') and j['target']['name']=='lintra-desktop' and j['profile']['test']][0])")
sha256sum $TB > $O/bridge-test-binary.sha256
rm -rf $IN; LINTRA_PERF_INPUTS_DIR=$IN $TB state::perf::perf_write_inputs_for_the_direct_call --ignored --exact > $O/write-inputs.log 2>&1
chmod -R a-w $IN; python3 tests/perf_manifest.py write $IN $O/manifest.json
for sc in cad-shape-0 cad-shape-1 cad-shape-100 stress-300k stress-1m; do
  echo "== bridge $sc $(grep MemAvailable /proc/meminfo)"
  LINTRA_PERF_SCENARIO=$sc LINTRA_PERF_INPUTS_DIR=$IN LINTRA_PERF_OUT=$O/perf-$sc.json TMPDIR=$TMP $TB state::perf::perf_end_to_end_through_the_dispatcher --ignored --exact --nocapture --test-threads=1 > $O/perf-$sc.log 2>&1
done
python3 tests/perf_manifest.py check $IN $O/manifest.json
echo "== cli $(grep MemAvailable /proc/meminfo)"
TMPDIR=$TMP python3 tests/perf_direct.py $CLI $IN $O/manifest.json $O/perf-direct.json
python3 tests/perf_manifest.py check $IN $O/manifest.json
echo "== native $(grep MemAvailable /proc/meminfo)"
TMPDIR=$TMP python3 tests/perf_native.py $BIN $IN $O/manifest.json $O/native
python3 tests/perf_manifest.py check $IN $O/manifest.json
echo CAMPAIGN_P708_DONE
