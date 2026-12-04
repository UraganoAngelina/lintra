#!/usr/bin/env bash
# U-CAD-01: build and run cad_scope_probe.rs as an example of the core crate at HEAD,
# with the desktop feature set, in a throwaway worktree. The repository is not modified.
# Usage (from the repository root): run_probe.sh <out.json> [cargo target dir]
set -euo pipefail
out=$(realpath -m "$1"); target=${2:-${CARGO_TARGET_DIR:-target}}; target=$(realpath -m "$target")
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/lintra-u-cad-01-probe.XXXXXX")
repo=$(pwd)
cleanup() { cd "$repo"; git worktree remove --force "$work/tree" >/dev/null 2>&1 || true; git worktree prune; rm -rf "$work"; }
trap cleanup EXIT
git worktree add -q --detach "$work/tree" HEAD
mkdir -p "$work/tree/examples" "$work/scratch"
cp "$here/cad_scope_probe.rs" "$work/tree/examples/cad_scope_probe.rs"
cd "$work/tree"
CARGO_TARGET_DIR="$target" cargo run -q --locked --example cad_scope_probe \
  --no-default-features --features embedded-bundle -- "$work/tree" "$work/scratch" > "$out"
echo "probe written to $out (HEAD $(git rev-parse --short HEAD))"
