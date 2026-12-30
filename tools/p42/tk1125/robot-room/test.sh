#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/robot-room.md`, srv: the tests of this branch's sources in $W/src, then the long-wave test on
# the old line (`wait` = the order's stay), which it must fail. Computes nothing. Run on srv only, after build.sh.
set -uo pipefail
W=/tmp/tk1125-room
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH
export CARGO_INCREMENTAL=0 HOME=/root CARGO_TARGET_DIR=$W/tgt CARGO_PROFILE_RELEASE_LTO=false
cd $W/src
run() { nice -n 15 cargo test --release -j 2 "$@" 2>&1 | grep -E '^(error|warning: unused)|test result|panicked|FAILED|^test .*(long_wave|left_out|sent_orders|unfilled)' ; }
run -p alpha-rows -p alpha-looks
f=looks/src/assembly/rows/sticks/double/sends.rs
cp $f $W/sends.rs.kept
sed -i 's/^        wait: 0,$/        wait: o.gone - o.arrive,/' $f
grep -c 'wait: o.gone - o.arrive' $f
echo "== on the old line"
run -p alpha-looks an_unfilled_list_order_with_a_long_wave
cp $W/sends.rs.kept $f
