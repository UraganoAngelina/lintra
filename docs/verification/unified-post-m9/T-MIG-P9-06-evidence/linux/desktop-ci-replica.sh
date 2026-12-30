#!/bin/bash
# T-MIG-P9-06 local replica (final SHA) of the Linux steps of desktop.yml on CachyOS.
set -u
cd /home/alberto/Desktop/LINTRA/lintra-p9-06/apps/lintra-desktop || exit 1
[ "$(git rev-parse HEAD)" = 39c1ffa049e413dccdc2e1aac257fd0d0a34a09c ] || { echo "$PWD is not at the expected revision" >&2; exit 1; }
W=/home/alberto/Desktop/LINTRA/lintra-p9-06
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
cd $W && step cargo build --release --locked --bin lintra -j 4
echo BUILD_SCRIPT_DONE
