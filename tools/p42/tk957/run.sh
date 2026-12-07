#!/bin/bash
# TK-957 (prereg PS-1232): power-only bases K0h (liquidity keys halved) and K0z (keys off) next to c0 (gate: byte-equal to the existing c0 of every window).
#   systemd-run --unit=tk957-run --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash /data/tk957/code/run.sh
# ONE engine process at a time (/data/p42-engine.lock), the bot excluded. Same binary / trees as TK-903 / TK-904 / TK-947.
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
R=/data/tk957
LOG=$R/run.log
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
C0=$(grep -E '^c0 ' /data/tk947/code/cells-b.txt)
{ echo "$C0"; echo "$C0" | sed -e 's/^c0 /c0h /' -e 's/t1h=0.6/t1h=0.3/' -e 's/t24=20/t24=10/' -e 's/nc24=190000/nc24=95000/'
  echo "$C0" | sed -e 's/^c0 /c0z /' -e 's/t1h=0.6/t1h=0/' -e 's/t24=20/t24=0/' -e 's/nc24=190000/nc24=0/'; } > $R/cells.txt
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy"
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1 $P42_WINS25; do
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=/data/tk947/w/$w/symbols.txt; TS=/data/tk947/w/ticks; REF=/data/tk947/run/hist/$w/c0 ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25; REF=/data/tk904/run/hist/$w/c0 ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS; REF=/data/tk903/gate/hist/$w/c0 ;;
  esac
  O=$R/run/$w
  [ -s $O/c0z/short-trades.csv ] && continue
  idle; rm -rf $O; mkdir -p $R/run; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR --variants $R/cells.txt --out $O --symbols "$(cat $SY)" \
    --threads 6 --cap-gb 20 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine $w"
  cmp $O/c0/short-trades.csv $REF/short-trades.csv >> $LOG 2>&1 || fail "gate $w c0 != $REF"
  say "$w: $(( $(date +%s) - s )) s, gate PASS; c0 $(( $(wc -l < $O/c0/short-trades.csv) - 1 )) c0h $(( $(wc -l < $O/c0h/short-trades.csv) - 1 )) c0z $(( $(wc -l < $O/c0z/short-trades.csv) - 1 ))"
done
say "run done"
