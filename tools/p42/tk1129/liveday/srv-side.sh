#!/bin/bash
# Glue (TK-1129), on srv: the tests, clippy and the release binaries of the two crates of the tree at <work>/head.
# usage: srv-side.sh <work>
set -u
export PATH=/root/.cargo/bin:$PATH CARGO_TARGET_DIR=$1/target-head
cd "$1/head" || exit 1
find . -name '*.rs' -exec touch {} +
PKG=(-p alpha-bot-replay -p alpha-botpage)
cargo test --release -j 4 "${PKG[@]}" 2>&1 | grep -E -A8 '^(error|warning)|test result|panicked|FAILED' | head -60
cargo clippy --release -j 4 "${PKG[@]}" --all-targets -- -D warnings 2>&1 | grep -E -A8 '^(error|warning)' | head -50
cargo build --release -j 4 "${PKG[@]}" 2>&1 | tail -1
