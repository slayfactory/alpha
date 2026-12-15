#!/bin/bash
# TK-1108 part E count (kb/task/TK-1108/window-repeats.md): build the instrumented and the plain binary of one tree, then run specs E and ER three times each, plain and instrumented, under the engine lock.
#   walk_repeats_run.sh <tree> <work dir>     <tree>: a copy of the repo with tools/p42/tk1108/walk_repeats.patch applied (git apply); never apply it on a branch that lands.
# Analysis: python3 -I tools/p42/tk1108/walk_repeats.py --dirs <work>/rec/spec_e_1 .. _3 --np-all 2 --blk 108 --axes s=8,t_low=4,t_high=3,a=3,rr=3,n_tp=2,rf=3 --plain-json <work>/plain_spec_e_*.json --wr-json <work>/wr_spec_e_*.json --out an_e.json
#   (ER: --blk 512 --axes xr=14,s=8,t_low=4,t_high=3,a=3,rr=3,n_tp=2,rf=3). Runs on srv; the engine lock is the one of tools (`engine-lock.sh`), speed priority.
set -u
T=$1; H=$2
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH
mkdir -p "$H/o" "$H/rec"
cd "$T"
nice -n 5 cargo build --release --locked -j 8 --features walkrep --bin alpha --target-dir "$H/tgt" > "$H/build-wr.log" 2>&1 && cp "$H/tgt/release/alpha" "$H/alpha-wr"
nice -n 5 cargo build --release --locked -j 8 --bin alpha --target-dir "$H/tgt" > "$H/build-plain.log" 2>&1 && cp "$H/tgt/release/alpha" "$H/alpha-plain"
. /data/tk1107c/code/tk1054/engine-lock.sh
LOCK_WAIT=3600 PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
export TABLES=/data/tk1108/run5/tables TOPK=20
cd "$H"
for sp in spec_e spec_er; do
  for i in 1 2 3; do
    echo "== $sp plain $i load $(cut -d' ' -f1-3 /proc/loadavg)"
    O=$H/o/plain_${sp}_$i; mkdir -p "$O"
    /data/tk1108/mkbench.sh "$H/alpha-plain" /data/tk1112c/$sp.txt "$O" 8 > "$H/plain_${sp}_$i.log" 2>&1
    cp "$O/run.json" "$H/plain_${sp}_$i.json"
    echo "== $sp wr $i load $(cut -d' ' -f1-3 /proc/loadavg)"
    D=$H/rec/${sp}_$i; mkdir -p "$D"; O=$H/o/wr_${sp}_$i; mkdir -p "$O"
    WREP_DIR=$D /data/tk1108/mkbench.sh "$H/alpha-wr" /data/tk1112c/$sp.txt "$O" 8 > "$H/wr_${sp}_$i.log" 2>&1
    cp "$O/run.json" "$H/wr_${sp}_$i.json"
  done
done
echo DONE
