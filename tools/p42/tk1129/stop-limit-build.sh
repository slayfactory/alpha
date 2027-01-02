#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/stop-limit.md`, srv only: builds `xstop` from /root/tk1129-stop/src.
set -euo pipefail
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0 HOME=/root
export CARGO_TARGET_DIR=/dev/shm/tk1125-dec31/tgt
cd /root/tk1129-stop/src
cargo build -j 5 --release -p alpha-looks --bin xstop 2>&1 | grep -E '^(error|warning)|-->|Finished|^ +\||^[0-9]+ \|' | head -40
cp "$CARGO_TARGET_DIR/release/xstop" /root/tk1129-stop/xstop
