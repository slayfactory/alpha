#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/stop-limit.md`, srv only, nothing rests on it: clippy, the xstop tests and the release binary
# of `alpha-looks` from /root/tk1129-stop/src.
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0 HOME=/root
export CARGO_TARGET_DIR=/dev/shm/tk1125-dec31/tgt
cd /root/tk1129-stop/src
cargo clippy -j 5 -p alpha-looks --all-targets -- -D warnings 2>&1 | grep -E "^(error|warning)|-->|Finished|^ +\||^[0-9]+ +\|" | head -60
cargo test -j 5 --release -p alpha-looks --bin xstop 2>&1 | grep -E "^error|-->|panicked|test result|FAIL|failed" | head -20
cargo build -j 5 --release -p alpha-looks --bin xstop 2>&1 | grep -E "^error|Finished" | head
cp "$CARGO_TARGET_DIR/release/xstop" /root/tk1129-stop/xjoin && echo DONE
