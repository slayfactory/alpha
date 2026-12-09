#!/bin/bash
# TK-956 step 3 (prereg PS-1240): the long mirror of K0z (cell c0z of TK-957: c0 with t1h=0 t24=0 nc24=0), both sides in one run;
# gate: the short side byte-equal to TK-957's c0z of every window. Same binary / trees / windows as TK-957.
#   systemd-run --unit=tk956-long --collect -p MemoryMax=40G -p CPUQuota=400% -p Nice=15 bash /data/tk956/code/tk956/run_long.sh
# ONE engine process at a time (/data/p42-engine.lock); starts after the TK-956 extractions (CPU caps of 08.12).
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
R=/data/tk956/long
LOG=$R/run.log
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
while systemctl is-active --quiet tk956-ext || systemctl is-active --quiet tk956-ext2; do sleep 60; done
grep -E '^c0z ' /data/tk957/cells.txt > $R/cells.txt || fail "no c0z cell"
exec 9>>/data/p42-engine.lock; flock -w 36000 9 || fail "lock busy"
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1 $P42_WINS25; do
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=/data/tk947/w/$w/symbols.txt; TS=/data/tk947/w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25 ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS ;;
  esac
  O=$R/run/$w
  [ -s $O/c0z/long-trades.csv ] && continue
  idle; rm -rf $O; mkdir -p $R/run; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=both $BIN breakout tick --cache $CA --trades $TR --variants $R/cells.txt --out $O --symbols "$(cat $SY)" \
    --threads 4 --cap-gb 20 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine $w"
  if cmp -s $O/c0z/short-trades.csv /data/tk957/run/$w/c0z/short-trades.csv; then g="gate PASS"; else
    # the sides interact in a both-sides run: the long population = a long-only run (no reference for it)
    g="gate FAIL (both-sides short != TK-957) -> long-only run"; mv $O $O.both; mkdir -p $O
    P42_T0=${P42_WT0[$w]} P42_SIDES=long $BIN breakout tick --cache $CA --trades $TR --variants $R/cells.txt --out $O --symbols "$(cat $SY)"       --threads 4 --cap-gb 20 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine long $w"
  fi
  say "$w: $(( $(date +%s) - s )) s, $g; long $(( $(wc -l < $O/c0z/long-trades.csv) - 1 ))"
done
say "run done"
