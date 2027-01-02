#!/bin/bash
# Glue: TK-1129, srv: builds, tests and lints `xlive` from /root/tk1129-door/src.
set -euo pipefail
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0 HOME=/root
export CARGO_TARGET_DIR=/dev/shm/tk1125-dec31/tgt
cd /root/tk1129-door/src
nice -n 10 cargo build -j 4 --release -p alpha-looks --bin xlive 2>&1 | { grep -E '^(error|warning)|-->|Finished|^ +[0-9]+ \|' || true; } | head -40
nice -n 10 cargo test -j 4 --release -p alpha-looks --bin xlive 2>&1 | { grep -E '^(error|warning)|-->|test |test result|panicked|assert|left|right' || true; } | head -30
nice -n 10 cargo clippy -j 4 --release -p alpha-looks --bin xlive --all-targets -- -D warnings 2>&1 | { grep -E '^(error|warning)|-->|Finished' || true; } | head -30
cp "$CARGO_TARGET_DIR/release/xlive" /root/tk1129-door/xlive
