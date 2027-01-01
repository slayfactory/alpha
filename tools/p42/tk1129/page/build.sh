#!/bin/bash
# Glue (TK-1129): the page's reader, tested and built on srv from a copy of the tree, on three cores at nice 10 (runs live there).
# usage (srv): build.sh <tree>     -> <tree>/target/release/alpha-botpage, log on stdout
set -euo pipefail
cd "$1"
export CARGO_TARGET_DIR="$1/target"
C=/root/.cargo/bin/cargo
$C fmt -p alpha-botpage --check
$C clippy -j 2 -p alpha-botpage --all-targets -- -D warnings
$C test -j 2 -p alpha-botpage
$C build -j 2 -p alpha-botpage --release
