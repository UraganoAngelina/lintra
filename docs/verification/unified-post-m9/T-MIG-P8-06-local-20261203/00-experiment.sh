#!/bin/bash
# T-MIG-P8-06 experiment: two clean Linux desktop builds, same flags, compared.
set -u
W=/home/alberto/Desktop/LINTRA/lintra-p8-06
T=$HOME/.cache/lintra-p8-06-tmp
cd $W/apps/lintra-desktop || exit 1
[ "$(git rev-parse HEAD)" = cc2d837c891d566a5c511a6990f11bb9b09ddb2d ] || { echo "$PWD is not at the expected revision" >&2; exit 1; }
for n in 1 2; do
  rm -rf dist; npm run build >/dev/null 2>&1; echo "dist$n exit=$?"
  (cd dist && find . -type f | sort | xargs sha256sum) > $T/dist$n.sha
  rm -rf $T/tgt$n; mkdir -p $T/tgt$n
  RUSTFLAGS="--remap-path-prefix=$W=/lintra --remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$HOME/.rustup=/rustup --remap-path-prefix=$T/tgt$n=/lintra-build" \
  CARGO_TARGET_DIR=$T/tgt$n cargo build --manifest-path src-tauri/Cargo.toml --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -j 4 > $T/build$n.log 2>&1
  echo "build$n exit=$?"
  sha256sum $T/tgt$n/x86_64-unknown-linux-gnu/release/lintra-desktop
done
cmp $T/dist1.sha $T/dist2.sha && echo DIST_IDENTICAL
cmp $T/tgt1/x86_64-unknown-linux-gnu/release/lintra-desktop $T/tgt2/x86_64-unknown-linux-gnu/release/lintra-desktop && echo EXE_IDENTICAL
echo REPRO_DONE
