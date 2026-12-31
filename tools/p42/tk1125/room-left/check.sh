#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/room-left.md`, srv: clippy and the tests of this branch's rows program in $W/src, and its
# release build. Computes nothing. Run on srv only.
set -euo pipefail
W=/tmp/tk1125-rl
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH
export CARGO_INCREMENTAL=0 HOME=/root CARGO_TARGET_DIR=$W/tgt
cd $W/src
nice -n 10 cargo clippy -p alpha-rows --all-targets -j 4 -- -D warnings 2>&1 | grep -v '^ *Compiling\|^ *Checking' | tail -40
nice -n 10 cargo test --release -p alpha-rows -j 4 2>&1 | grep -v '^ *Compiling' | tail -25
nice -n 10 cargo build --release -p alpha-rows -j 4 2>&1 | tail -2
du -sh $W
echo CHECK-OK
