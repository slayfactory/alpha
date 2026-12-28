#!/bin/bash
# Glue: TK-1125, the site's two programs built on srv (never on the owner's PC): `alpha-look` and `sitecount-cli` from the source
# tree at <dir>/src into <dir>/bin. usage (srv): build.sh <dir> [jobs]
set -euo pipefail
W=$1
B=/opt/rbuild; export RUSTUP_HOME=$B/rustup CARGO_HOME=$B/cargo PATH=$B/cargo/bin:$PATH LC_ALL=C CARGO_INCREMENTAL=0
cd $W/src
cargo build --release --bin alpha-look --bin sitecount-cli --target-dir $W/tgt -j ${2:-6}
mkdir -p $W/bin
cp $W/tgt/release/alpha-look $W/tgt/release/sitecount-cli $W/bin/
