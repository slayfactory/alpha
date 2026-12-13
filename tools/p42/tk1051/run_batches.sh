#!/bin/bash
# TK-1051: copy of tools/p42/tk1042/run_batches.sh calling the run.sh with the signal cache (RUNSH=/data/tk1051/code/run.sh; the cache is shared by the batches of one binary).
# TK-1042 (PS-1382): the four stage-2 batches in the critic's order (b1 A8m + A12, b2 D01 D03 A5 A6, b3 B1 B2 B6 + taker lines, b4 B3 B4 B5). Each batch = the 2 stored controls + the A8 L1 / L2 comparators + its cells over 16 windows.
# Gates: G-off inside tools/p42/tk1036/run.sh (controls byte-equal to /data/tk1024/run, 16 of 16); the A8 comparators are compared here with the TK-1036 stage-1 cells (byte-equal, 16 of 16) - the new binary changes nothing outside the new keys.
#   systemd-run --unit=tk1042-run --collect -p MemoryMax=40G -p CPUQuota=700% -p Nice=10 env THREADS=7 bash /data/tk1042/code/run_batches.sh <bin>        (srv; one engine at a time, lock /data/p42-engine.lock inside run.sh)
set -uo pipefail
BIN=$1; ROOT=${ROOT:-/data/tk1042}; S1=/data/tk1036/batch1/run
for b in b1 b2 b3 b4; do
  THREADS=${THREADS:-7} bash ${RUNSH:-/data/tk1051/code/run.sh} $BIN $ROOT/cells-$b.txt $ROOT/$b || { echo "FAIL batch $b (run.sh)"; exit 1; }
  for w in y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd; do
    for c in a8_l1 a8_l2; do
      cmp -s $ROOT/$b/run/$w/$c/short-trades.csv $S1/$w/$c/short-trades.csv || { echo "FAIL batch $b: $w $c not byte-equal to stage 1"; exit 1; }
    done
  done
  echo "$(date -u +%FT%TZ) batch $b: A8 comparators byte-equal to stage 1, 16 of 16 windows" | tee -a $ROOT/$b/run.log
done
echo "all batches done"
