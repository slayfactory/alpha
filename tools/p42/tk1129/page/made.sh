#!/bin/bash
# Glue (TK-1129), on srv, in a build copy of the tree only: the made exchange's first day with its folders kept, for the page's
# click test (rows of a run with money). Edits the copy's test. usage: made.sh <tree>
set -uo pipefail
cd "$1/bot/live" || exit 1
export CARGO_TARGET_DIR="$1/target" TMPDIR="$1/made-tmp"
rm -rf "$TMPDIR"
mkdir -p "$TMPDIR"
sed -i 's/^    std::fs::remove_dir_all(&m.dir).unwrap();$//' tests/day.rs
/root/.cargo/bin/cargo build -q -j 2 -p alpha-bot-guard
timeout 300 /root/.cargo/bin/cargo test -j 2 -p alpha-bot-live --test day the_first_day 2>&1 | grep -v "^ *Compiling" | tail -40
find "$TMPDIR" -name 'rows-*.tsv' -o -name state.txt
