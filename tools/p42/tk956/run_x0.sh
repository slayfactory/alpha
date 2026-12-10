#!/bin/bash
# TK-956 amendment 09.12 (critic C5, owner «снять рычаги»): ONE engine batch on K0z (c0z of TK-957, levers removed) with the step-3
# model skips (xk611 / 612 / 621 / 622 from outcome.py xk0.csv via `build_x.py k0`); short side, as K5N. Windows from 28.06.2025 (В-266):
# 2026 m01…n1 (m01–m06 = the TK-947 rebuilt trees, as TK-957) + 2025 y08–y12. Binary = the step-2/3 batch binary (TK-954, md5 8a9ce172).
# Gate: c0z short-trades byte-equal to /data/tk957/run/<w>/c0z (TK-957, binary tk903); else FAIL (batch void).
#   systemd-run --unit=tk956-x0 --collect -p MemoryMax=24G -p CPUQuota=250% -p Nice=15 bash /data/tk956/code/tk956/run_x0.sh [root]
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=/data/tk954/bin/alpha
ROOT=${1:-/data/tk956/x0}  # amendment 4 (PS-1272): /data/tk956/x0all = every K0z candidate scored
CELLS=$ROOT/cells.txt
LOG=$ROOT/run.log
export P42_XE=$ROOT/xe.csv
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ "$(md5sum < $BIN | cut -c1-8)" = 8a9ce172 ] || fail "binary md5"
[ -s "$P42_XE" ] && [ -s "$CELLS" ] || fail "no cells / xe"
exec 9>>/data/p42-engine.lock
flock -w 36000 9 || fail "lock busy"
LAST=$(tail -1 $CELLS | cut -d" " -f1)
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1 y08 y09 y10 y11 y12; do
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=/data/tk947/w/$w/symbols.txt; TS=/data/tk947/w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25 ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS ;;
  esac
  case $w in y*) O=$ROOT/y25/$w ;; *) O=$ROOT/y26/$w ;; esac  # the analyze_x.py layout
  if [ ! -s "$O/$LAST/short-trades.csv" ]; then
    idle; rm -rf $O; mkdir -p $(dirname $O); s=$(date +%s)
    P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR --variants $CELLS --out $O --symbols "$(cat $SY)" \
      --threads 4 --cap-gb 17 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot > $O.log 2>&1 || fail "engine $w"
    say "$w: $(( $(date +%s) - s )) s, c0z $(( $(wc -l < $O/c0z/short-trades.csv) - 1 ))"
  fi
  cmp -s $O/c0z/short-trades.csv /data/tk957/run/$w/c0z/short-trades.csv || fail "gate $w c0z differs from TK-957"
done
exec 9>&-
say "done; gates passed"
