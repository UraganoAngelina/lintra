# U-PERF-02 round 3 campaign (Linux): the CAD83 scenarios again with the
# per-trace oracle (R3) and the canonical B2-absent case (R4), on the same
# read-only inputs of the round 1 campaign, manifest checked before and after:
# a failed check ends the campaign (perf_manifest.py prints PERF_MANIFEST_OK).
set -euo pipefail
WT=/home/alberto/Desktop/LINTRA/lintra-u-perf-02
BIN=$WT/apps/lintra-desktop/src-tauri/target/release/deps/lintra_desktop-17fbfcf3258fb4b7
IN=/home/alberto/.cache/lintra-u-perf-02-inputs
OUT=/home/alberto/.cache/lintra-u-perf-02/out-r3
TMP=/home/alberto/.cache/lintra-u-perf-02/tmp
cd $WT/apps/lintra-desktop
[ "$(df --output=avail -B1G $TMP | tail -1)" -ge 15 ] || { echo LOW_DISK; exit 1; }
mkdir -p $OUT $TMP
echo "head $(git -C $WT rev-parse HEAD)" > $OUT/binaries.sha256
sha256sum $BIN >> $OUT/binaries.sha256
python3 tests/perf_manifest.py check $IN $WT/docs/verification/unified-post-m9/U-PERF-02-perf/manifest.json
for sc in cad83-canonical-t1-direct cad83-canonical-t1-bridge cad83-t1-direct cad83-t1-bridge cad83-t2-direct cad83-t2-bridge; do
  echo "== $sc $(date +%T) $(grep MemAvailable /proc/meminfo) $(df --output=avail -h $TMP | tail -1)"
  LINTRA_PERF_REPEATS=3 LINTRA_PERF_SCENARIO=$sc LINTRA_PERF_INPUTS_DIR=$IN/cad83 LINTRA_PERF_OUT=$OUT/perf-$sc.json TMPDIR=$TMP python3 $WT/docs/verification/unified-post-m9/U-PERF-02-perf/r3/io_sample.py $OUT/io-$sc.json $BIN state::cad_e2e::perf::perf_cad83 --ignored --exact --nocapture --test-threads=1 > $OUT/perf-$sc.log 2>&1
done
python3 tests/perf_manifest.py check $IN $WT/docs/verification/unified-post-m9/U-PERF-02-perf/manifest.json
echo CAMPAIGN_DONE $(date +%T)
