#!/bin/bash
# TK-1051 proof: m02 window, cells-b1 (8 cells, 2 with rm=1), old vs new binary, with/without --sig-cache, cold/warm. One engine at a time (lock).
set -uo pipefail
. /data/tk957/code/windows.sh
R=/data/tk1051; OLD=$R/alpha-old; NEW=$R/alpha-new; CELLS=/data/tk1042/cells-b1.txt
W=/data/tk947/w/m02; REAL=/data/tk947/w/ticks; LOG=$R/proof.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
exec 9>>/data/p42-engine.lock; flock -w 7000 9 || { say "lock busy"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
run() { # name bin tsdir [sigc]
  local n=$1 b=$2 ts=$3 sc=${4:-}; idle; rm -rf $R/out/$n
  local s=$(date +%s.%N)
  P42_T0=${P42_WT0[m02]} P42_SIDES=short $b breakout tick --cache $W/cache --trades $W/aggtrades --variants $CELLS --out $R/out/$n --symbols "$(cat $W/symbols.txt)" \
    --threads 7 --cap-gb 8 --tick-store $ts --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot ${sc:+--sig-cache $sc} > $R/out/$n.log 2>&1
  local rc=$?; local e=$(date +%s.%N)
  say "$n rc=$rc wall=$(awk "BEGIN{print $e - $s}") s"
}
rm -rf $R/ts-A $R/ts-B $R/ts-C $R/sigc; mkdir -p $R/out
cp -al $REAL $R/ts-A; cp -al $REAL $R/ts-B; cp -al $REAL $R/ts-C
run A_old_cold   $OLD $R/ts-A
run B_new_cold   $NEW $R/ts-B
run C_newsc_cold $NEW $R/ts-C $R/sigc
run B_new_warm   $NEW $R/ts-B
run C_newsc_warm $NEW $R/ts-C $R/sigc
run A_old_warm   $OLD $R/ts-A
say "proof done"
