set -euo pipefail
cd /home/alberto/Desktop/LINTRA/lintra-p7-04/apps/lintra-desktop
mkdir -p /home/alberto/.cache/lintra-p704-tmp
sha256sum src-tauri/target/x86_64-unknown-linux-gnu/release/deps/lintra_desktop-a9d5846a5fb4129f > /home/alberto/.cache/lintra-p704-out/r2/bridge-test-binary.sha256
rm -rf /home/alberto/.cache/lintra-p704-inputs
LINTRA_PERF_INPUTS_DIR=/home/alberto/.cache/lintra-p704-inputs src-tauri/target/x86_64-unknown-linux-gnu/release/deps/lintra_desktop-a9d5846a5fb4129f state::perf::perf_write_inputs_for_the_direct_call --ignored --exact > /home/alberto/.cache/lintra-p704-out/r2/write-inputs.log 2>&1
chmod -R a-w /home/alberto/.cache/lintra-p704-inputs
python3 tests/perf_manifest.py write /home/alberto/.cache/lintra-p704-inputs /home/alberto/.cache/lintra-p704-out/r2/manifest.json
for sc in cad-shape-0 cad-shape-1 cad-shape-100 stress-300k stress-1m; do
  echo "== bridge $sc $(grep MemAvailable /proc/meminfo)"
  LINTRA_PERF_SCENARIO=$sc LINTRA_PERF_INPUTS_DIR=/home/alberto/.cache/lintra-p704-inputs LINTRA_PERF_OUT=/home/alberto/.cache/lintra-p704-out/r2/perf-$sc.json TMPDIR=/home/alberto/.cache/lintra-p704-tmp src-tauri/target/x86_64-unknown-linux-gnu/release/deps/lintra_desktop-a9d5846a5fb4129f state::perf::perf_end_to_end_through_the_dispatcher --ignored --exact --nocapture --test-threads=1 > /home/alberto/.cache/lintra-p704-out/r2/perf-$sc.log 2>&1
done
python3 tests/perf_manifest.py check /home/alberto/.cache/lintra-p704-inputs /home/alberto/.cache/lintra-p704-out/r2/manifest.json
echo "== cli $(grep MemAvailable /proc/meminfo)"
TMPDIR=/home/alberto/.cache/lintra-p704-tmp python3 tests/perf_direct.py /home/alberto/Desktop/LINTRA/lintra/target/release/lintra /home/alberto/.cache/lintra-p704-inputs /home/alberto/.cache/lintra-p704-out/r2/manifest.json /home/alberto/.cache/lintra-p704-out/r2/perf-direct.json
python3 tests/perf_manifest.py check /home/alberto/.cache/lintra-p704-inputs /home/alberto/.cache/lintra-p704-out/r2/manifest.json
cargo build --manifest-path src-tauri/Cargo.toml --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -j 4 > /home/alberto/.cache/lintra-p704-out/r2/build-release.log 2>&1
echo "== native $(grep MemAvailable /proc/meminfo)"
TMPDIR=/home/alberto/.cache/lintra-p704-tmp python3 tests/perf_native.py src-tauri/target/x86_64-unknown-linux-gnu/release/lintra-desktop /home/alberto/.cache/lintra-p704-inputs /home/alberto/.cache/lintra-p704-out/r2/manifest.json /home/alberto/.cache/lintra-p704-out/r2/native
python3 tests/perf_manifest.py check /home/alberto/.cache/lintra-p704-inputs /home/alberto/.cache/lintra-p704-out/r2/manifest.json
echo CAMPAIGN_R2_DONE
