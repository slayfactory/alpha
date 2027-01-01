#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/exchange-queue.md`, srv: builds the table tool `xq` from /root/tk1129-xq/src.
set -euo pipefail
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0 HOME=/root
export CARGO_TARGET_DIR=/dev/shm/tk1125-dec31/tgt
cd /root/tk1129-xq/src
cargo build -j 6 --release -p alpha-looks --bin xq 2>&1 | grep -E '^(error|warning)|-->|Finished' | head -20
cp "$CARGO_TARGET_DIR/release/xq" /root/tk1129-xq/xq
