#!/bin/bash
# Glue: TK-1125 fast rows, srv: clippy (CI's two readings) and the tests of `alpha-rows` alone, from the sources in $W/v2 —
# minutes before CI says the same.
set -euo pipefail
. /dev/shm/tk1125-rows/env.sh
cd $W/v2
C=(nice -n 5 cargo clippy -p alpha-rows --target-dir $W/v2tgt -j 4)
"${C[@]}" --all-targets -- -D warnings
touch looks/lots/src/lib.rs
"${C[@]}" --lib --bins -- -D clippy::float_cmp -D clippy::panic -W clippy::unwrap_used -W clippy::expect_used \
  -W clippy::indexing_slicing -W clippy::cast_possible_truncation -W clippy::cast_precision_loss
nice -n 5 cargo test -p alpha-rows --release --target-dir $W/v2tgt -j 4
echo CHECK-OK
