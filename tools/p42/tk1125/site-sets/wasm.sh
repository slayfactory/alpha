#!/bin/bash
# Glue: TK-1125 (В-393), the page's counter: `looks/sitecount` built to wasm (on Sofia, В-374; `rustup target add
# wasm32-unknown-unknown` once). usage (the source tree as cwd): tools/p42/tk1125/site-sets/wasm.sh <out.wasm> [target dir]
set -euo pipefail
T=${2:-target}
cargo rustc -p sitecount --lib --release --target wasm32-unknown-unknown --crate-type cdylib --target-dir "$T"
cp "$T/wasm32-unknown-unknown/release/sitecount.wasm" "$1"
