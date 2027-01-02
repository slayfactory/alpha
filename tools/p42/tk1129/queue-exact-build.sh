#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md`, srv: builds this branch's engine (key `xf`) from /root/tk1129-xq2/src.
set -euo pipefail
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0 HOME=/root
export CARGO_TARGET_DIR=/dev/shm/tk1125-dec31/tgt
cd /root/tk1129-xq2/src
cargo build -j 6 --release --bin alpha-wickentry 2>&1 | grep -E '^(error|warning)|-->|Finished' | head -30
cp "$CARGO_TARGET_DIR/release/alpha-wickentry" /root/tk1129-xq2/alpha-wickentry.xf
echo BUILD-DONE
