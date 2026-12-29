# U-PERF-02 measurement campaign (Linux). Inputs written once, read-only,
# SHA-256 manifest checked after every path; one scenario per process.
# A failed check ends the campaign: it stands alone, since `set -e` ignores the
# left side of &&. perf_manifest.py prints the PERF_MANIFEST_OK marker itself.
set -euo pipefail
WT=/home/alberto/Desktop/LINTRA/lintra-u-perf-02
BIN=$WT/apps/lintra-desktop/src-tauri/target/x86_64-unknown-linux-gnu/release/deps/lintra_desktop-47477b1252e2ee41
IN=/home/alberto/.cache/lintra-u-perf-02-inputs
OUT=/home/alberto/.cache/lintra-u-perf-02/out
TMP=/home/alberto/.cache/lintra-u-perf-02/tmp
cd $WT/apps/lintra-desktop
mkdir -p $OUT $TMP
sha256sum $BIN ~/.cache/lintra-u-perf-02/lintra-cli-* > $OUT/binaries.sha256
chmod -R u+w $IN 2>/dev/null || true
rm -rf $IN
LINTRA_PERF_INPUTS_DIR=$IN $BIN state::perf::perf_write_inputs_for_the_direct_call --ignored --exact > $OUT/write-inputs.log 2>&1
LINTRA_PERF_INPUTS_DIR=$IN/cad83 $BIN state::cad_e2e::perf::perf_write_cad83_inputs --ignored --exact >> $OUT/write-inputs.log 2>&1
chmod -R a-w $IN
python3 tests/perf_manifest.py write $IN $OUT/manifest.json
for sc in cad83-t1-direct cad83-t1-bridge cad83-t2-direct cad83-t2-bridge; do  # n=3: a T2 repetition approves T1 first
  echo "== $sc $(grep MemAvailable /proc/meminfo)"
  LINTRA_PERF_REPEATS=3 LINTRA_PERF_SCENARIO=$sc LINTRA_PERF_INPUTS_DIR=$IN/cad83 LINTRA_PERF_OUT=$OUT/perf-$sc.json TMPDIR=$TMP $BIN state::cad_e2e::perf::perf_cad83 --ignored --exact --nocapture --test-threads=1 > $OUT/perf-$sc.log 2>&1
done
python3 tests/perf_manifest.py check $IN $OUT/manifest.json
for sc in cad-shape-0 cad-shape-1 cad-shape-100 stress-300k stress-1m; do
  echo "== bridge $sc $(grep MemAvailable /proc/meminfo)"
  LINTRA_PERF_SCENARIO=$sc LINTRA_PERF_INPUTS_DIR=$IN LINTRA_PERF_OUT=$OUT/perf-$sc.json TMPDIR=$TMP $BIN state::perf::perf_end_to_end_through_the_dispatcher --ignored --exact --nocapture --test-threads=1 > $OUT/perf-$sc.log 2>&1
done
python3 tests/perf_manifest.py check $IN $OUT/manifest.json
for cli in lintra-cli-base-02d393b lintra-cli-bufwriter; do
  echo "== cli $cli $(grep MemAvailable /proc/meminfo)"
  TMPDIR=$TMP python3 tests/perf_direct.py ~/.cache/lintra-u-perf-02/$cli $IN $OUT/manifest.json $OUT/perf-direct-$cli.json
  python3 tests/perf_manifest.py check $IN $OUT/manifest.json
done
echo CAMPAIGN_DONE
