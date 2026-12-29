#!/bin/bash
# Glue: TK-1125 H-636, on srv only: the engine of the source tree (6 jobs) into <bin dir>; the stored binary has no
# `--crossed-first-pass`. Computes nothing.   usage: build-engine.sh <src> <bin dir>
set -euo pipefail
export LC_ALL=C RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4500 ] || { echo "STOP: /tmp is low"; exit 1; }
cd "$1"
cargo build --release --bin alpha-wickentry --target-dir /tmp/tk1125-os/tgt -j 6 > /tmp/tk1125-br/build-engine.log 2>&1 ||
  { grep -A8 -m3 "^error" /tmp/tk1125-br/build-engine.log; exit 1; }
mkdir -p "$2"
cp /tmp/tk1125-os/tgt/release/alpha-wickentry "$2"/
echo built
