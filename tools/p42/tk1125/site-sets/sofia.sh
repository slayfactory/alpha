#!/bin/bash
# Glue: TK-1125, the page's counter built on Sofia (srv has no wasm target): `looks/sitecount` alone (it has no dependency) as the
# wasm the page loads and as the native `sitecount-cli` the click check compares it with. usage (Sofia):
# sofia.sh <dir holding looks/sitecount> <target dir>
set -euo pipefail
export PATH=$PATH:$HOME/.cargo/bin
cd $1/looks/sitecount
grep -q '^\[workspace\]' Cargo.toml || printf '\n[workspace]\n' >> Cargo.toml
nice -n 10 cargo rustc --lib --release --offline --target wasm32-unknown-unknown --crate-type cdylib --target-dir $2
nice -n 10 cargo build --release --offline --bin sitecount-cli --target-dir $2
cp $2/wasm32-unknown-unknown/release/sitecount.wasm $1/sitecount.wasm
md5sum $1/sitecount.wasm
