#!/bin/bash
# Linux core suite of ci.yml (verify job) on the final SHA; one line of exit codes per step.
cd /home/alberto/Desktop/LINTRA/lintra-p9-06 || exit 1
L=~/.cache/lintra-p9-06-tmp/logs; R=$L/core-exits.txt; : > $R
export CARGO_BUILD_JOBS=4
T=x86_64-unknown-linux-gnu
step(){ name=$1; shift; "$@" > $L/$name.log 2>&1; echo "$name $? $(git rev-parse --short HEAD)" >> $R; }
step scripts-unittest python3 -m unittest discover -s scripts/tests
step fmt cargo fmt --all -- --check
step clippy cargo clippy --workspace --all-targets --target $T --locked -- -D warnings
step test cargo test --workspace --target $T --locked
step clippy-all cargo clippy --workspace --all-targets --all-features --target $T --locked -- -D warnings
step test-all cargo test --workspace --all-features --target $T --locked
step test-nodefault cargo test -p lintra --no-default-features --target $T --locked
step check-workspace python3 scripts/check_workspace.py
step xtask-fmt cargo fmt --manifest-path xtask/Cargo.toml -- --check
step xtask-clippy cargo clippy --manifest-path xtask/Cargo.toml --all-targets --locked -- -D warnings
export LINTRA_TEST_BIN=$PWD/target/$T/debug/lintra  # as ci.yml
step xtask-test cargo test --manifest-path xtask/Cargo.toml --locked -- --include-ignored
echo DONE >> $R
