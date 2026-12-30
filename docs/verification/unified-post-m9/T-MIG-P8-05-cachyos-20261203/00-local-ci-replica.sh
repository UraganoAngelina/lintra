#!/bin/bash
# T-MIG-P8-05 local replica of the Linux steps of desktop.yml on CachyOS.
set -u
cd /home/alberto/Desktop/LINTRA/lintra-p8-05/apps/lintra-desktop || exit 1
[ "$(git rev-parse HEAD)" = 9afbb6f6dc4433089b020e15f9a6ccb95a74ba29 ] || { echo "$PWD is not at the expected revision" >&2; exit 1; }
W=/home/alberto/Desktop/LINTRA/lintra-p8-05
step(){ echo "### $*"; "$@"; echo "### exit=$? :: $*"; }
step npm run lint
step npm test
step npm run build
export RUSTFLAGS="--remap-path-prefix=$W=/lintra --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=${RUSTUP_HOME:-$HOME/.rustup}=/rustup"
echo "RUSTFLAGS=$RUSTFLAGS"
F="--manifest-path src-tauri/Cargo.toml --locked --release --target x86_64-unknown-linux-gnu --features tauri/custom-protocol -j 4"
step cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
step cargo test $F
step cargo clippy $F --all-targets -- -D warnings
step cargo build $F
cd $W && step cargo xtask verify-artifact --product desktop --target x86_64-unknown-linux-gnu --artifact apps/lintra-desktop/src-tauri/target/x86_64-unknown-linux-gnu/release/lintra-desktop
cd $W/apps/lintra-desktop && step python3 ../../scripts/supply_chain.py check
echo BUILD_SCRIPT_DONE
