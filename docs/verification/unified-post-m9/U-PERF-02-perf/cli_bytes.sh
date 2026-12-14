# U-PERF-02: the buffered CLI writes the same JSONL bytes as the base CLI.
set -euo pipefail
IN=/home/alberto/.cache/lintra-u-perf-02-inputs
EMB=/home/alberto/Desktop/LINTRA/lintra-u-perf-02/bundles/embedded
T=/home/alberto/.cache/lintra-u-perf-02/bytes; rm -rf $T; mkdir -p $T
for cli in lintra-cli-base-02d393b lintra-cli-bufwriter; do
  B=/home/alberto/.cache/lintra-u-perf-02/$cli
  set +e
  $B validate --flow SYNTHETIC --schema-version v1 --trace T1 --input $IN/stress-300k.txt \
    --encoding utf8 --schema-dir $EMB/schemas --reference-data-dir $EMB/reference-data \
    --errors $T/$cli-300k.jsonl --summary $T/$cli-300k.summary.json > /dev/null; echo "$cli 300k exit $?"
  $B validate-flow --flow CADSHAPE --schema-version v1 --encoding utf8 --schema-dir $IN/schemas --reference-data-dir $IN/reference-data \
    --trace-input A=$IN/cad-100/A.txt --trace-input B1=$IN/cad-100/B1.txt --trace-input C=$IN/cad-100/C.txt --trace-input D=$IN/cad-100/D.txt \
    --errors $T/$cli-cad100.jsonl --summary $T/$cli-cad100.summary.json > /dev/null; echo "$cli cad-100 exit $?"
  set -e
done
cd $T && sha256sum *.jsonl && wc -l *.jsonl
cmp lintra-cli-base-02d393b-300k.jsonl lintra-cli-bufwriter-300k.jsonl
cmp lintra-cli-base-02d393b-cad100.jsonl lintra-cli-bufwriter-cad100.jsonl
echo CLI_JSONL_IDENTICAL
