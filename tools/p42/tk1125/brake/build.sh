#!/bin/bash
# Glue: TK-1125 H-635, on srv only: builds alpha-look and sizeplan of the source tree <src> (6 jobs) into <bin dir>. Computes
# nothing.   usage: build.sh <src> <bin dir>
set -euo pipefail
export LC_ALL=C RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4500 ] || { echo "STOP: /tmp is low"; exit 1; }
cd $1
cargo build --release -p alpha-looks -p sitecount --bin alpha-look --bin sizeplan --target-dir /tmp/tk1125-os/tgt -j 6 \
  > /tmp/tk1125-br/build.log 2>&1 || { grep -A8 -m3 "^error" /tmp/tk1125-br/build.log; exit 1; }
mkdir -p $2
cp /tmp/tk1125-os/tgt/release/alpha-look /tmp/tk1125-os/tgt/release/sizeplan $2/
echo built
