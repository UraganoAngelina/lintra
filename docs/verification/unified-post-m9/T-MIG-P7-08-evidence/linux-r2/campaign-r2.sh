#!/usr/bin/env bash
# T-MIG-P7-08 review round 1 (R1): Linux bridge with per-phase timings and
# native session with frame intervals (WAYLAND_DEBUG), on the rework SHA
# (product identical to 51d56d9). Inputs and spools on disk (~/.cache).
set -euo pipefail
WT=/home/alberto/Desktop/LINTRA/lintra-p7-08
O=/home/alberto/.cache/lintra-p708/linux-r2
T=x86_64-unknown-linux-gnu
IN=/home/alberto/.cache/lintra-p708-inputs
TMP=/home/alberto/.cache/lintra-p708-tmp
cd $WT/apps/lintra-desktop
echo "== head $(git rev-parse HEAD) dirty=$(git status --porcelain | wc -l)"
git status --porcelain
mkdir -p $TMP
cargo build --manifest-path src-tauri/Cargo.toml --locked --release --target $T --features tauri/custom-protocol -j 6 > $O/build-desktop.log 2>&1
rc=0; cargo test --manifest-path src-tauri/Cargo.toml --locked --release --target $T --features tauri/custom-protocol -j 6 > $O/desktop-test.log 2>&1 || rc=$?; echo "desktop_test=$rc $(grep 'test result' $O/desktop-test.log | tail -1)"
BIN=$PWD/src-tauri/target/$T/release/lintra-desktop
sha256sum $BIN > $O/binaries.sha256
TB=$(cargo test --manifest-path src-tauri/Cargo.toml --locked --release --target $T --features tauri/custom-protocol --no-run --message-format=json 2>/dev/null | python3 -c "import sys,json;print([j['executable'] for j in map(json.loads,sys.stdin) if j.get('reason')=='compiler-artifact' and j.get('executable') and j['target']['name']=='lintra-desktop' and j['profile']['test']][0])")
sha256sum $TB > $O/bridge-test-binary.sha256
if [ -d $IN ]; then chmod -R u+w $IN; rm -rf $IN; fi
LINTRA_PERF_INPUTS_DIR=$IN $TB state::perf::perf_write_inputs_for_the_direct_call --ignored --exact > $O/write-inputs.log 2>&1
chmod -R a-w $IN; python3 tests/perf_manifest.py write $IN $O/manifest.json
cmp <(python3 -c "import json;m=json.load(open('$O/manifest.json'))['files'];print(json.dumps(m,sort_keys=True))") <(python3 -c "import json;m=json.load(open('/home/alberto/.cache/lintra-p708/linux/manifest.json'))['files'];print(json.dumps(m,sort_keys=True))") && echo "inputs identical to the round 1 manifest"
for sc in cad-shape-0 cad-shape-1 cad-shape-100 stress-300k stress-1m; do
  echo "== bridge $sc $(grep MemAvailable /proc/meminfo)"
  LINTRA_PERF_SCENARIO=$sc LINTRA_PERF_INPUTS_DIR=$IN LINTRA_PERF_OUT=$O/perf-$sc.json TMPDIR=$TMP $TB state::perf::perf_end_to_end_through_the_dispatcher --ignored --exact --nocapture --test-threads=1 > $O/perf-$sc.log 2>&1
done
python3 tests/perf_manifest.py check $IN $O/manifest.json
echo "== native $(grep MemAvailable /proc/meminfo)"
TMPDIR=$TMP python3 tests/perf_native.py $BIN $IN $O/manifest.json $O/native
python3 tests/perf_manifest.py check $IN $O/manifest.json
chmod -R u+w $IN; rm -rf $IN $TMP
echo CAMPAIGN_P708_R2_DONE
