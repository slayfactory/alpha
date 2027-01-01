#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md` round 2, srv: builds the reader that names the sends without a picture
# (`missing.tsv`, `looks/src/bgrid/quote.rs`); the judge's verdicts stay the stored reader's (`queue-exact.sh`).
set -euo pipefail
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0 HOME=/root
export CARGO_TARGET_DIR=/dev/shm/tk1125-dec31/tgt
cd /root/tk1129-xq2/src
cargo build -j 5 --release -p alpha-looks --bin alpha-look 2>&1 | grep -E '^(error|warning)|-->|Finished' | head -20
cp "$CARGO_TARGET_DIR/release/alpha-look" /root/tk1129-xq2/alpha-look.tmp
mv /root/tk1129-xq2/alpha-look.tmp /root/tk1129-xq2/alpha-look.missing
