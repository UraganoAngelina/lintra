#!/bin/bash
# T-MIG-P8-06 local replica of the Linux job of desktop.yml (with the reproducibility gate).
set -u
W=/home/alberto/Desktop/LINTRA/lintra-p8-06
T=$HOME/.cache/lintra-p8-06-tmp
cd $W/apps/lintra-desktop || exit 1
[ "$(git rev-parse HEAD)" = cc2d837c891d566a5c511a6990f11bb9b09ddb2d ] || { echo "$PWD is not at the expected revision" >&2; exit 1; }
step(){ echo "### $*"; "$@"; echo "### exit=$? :: $*"; }
step npm run lint
step npm test
step npm run build
export RUSTFLAGS="--remap-path-prefix=$W=/lintra --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=${RUSTUP_HOME:-$HOME/.rustup}=/rustup --remap-path-prefix=$W/apps/lintra-desktop/src-tauri/target=/lintra-build"
echo "RUSTFLAGS=$RUSTFLAGS"
F="--manifest-path src-tauri/Cargo.toml --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -j 4"
step cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
step cargo test $F
step cargo clippy $F --all-targets -- -D warnings
step cargo build $F
cd $W && step cargo xtask verify-artifact --product desktop --target x86_64-unknown-linux-gnu --artifact apps/lintra-desktop/src-tauri/target/x86_64-unknown-linux-gnu/release/lintra-desktop
cd $W/apps/lintra-desktop && step python3 tests/native_smoke.py src-tauri/target/x86_64-unknown-linux-gnu/release/lintra-desktop
rm -rf $T/ci-clean $T/ci-out
cd $W && step python3 scripts/desktop_reproducible.py --target x86_64-unknown-linux-gnu --artifact apps/lintra-desktop/src-tauri/target/x86_64-unknown-linux-gnu/release/lintra-desktop --clean-dir "$T/ci-clean" --output "$T/ci-out"
cd $W/apps/lintra-desktop && step python3 ../../scripts/supply_chain.py check
cd $W && step python3 -B -m unittest discover -s scripts/tests
echo CI_LINUX_DONE
