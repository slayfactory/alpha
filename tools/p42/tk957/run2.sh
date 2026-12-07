#!/bin/bash
# TK-957 amendment PS-1233: engine re-run of the age skips.
#   step sigsx — c0 + c5n with the P42_SIGSX dump (members of every signal's level) + the live table; gate byte-equal to the existing c0 / c5n
#   step skip  — c0 / c5n + age cells with --ftab /data/tk957/ftab/<w>.csv (built by ftab.py); gates c0 and c5g (= c5n via the CSV h3n) byte-equal
#   systemd-run --unit=tk957-<step> --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash /data/tk957/code/run2.sh <step>
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
R=/data/tk957
LOG=$R/run2.log
STEP=$1
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy"
grep -E '^(c0|c5n) ' /data/tk947/code/cells-b.txt > $R/cells-sx.txt
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1 $P42_WINS25; do
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=/data/tk947/w/$w/symbols.txt; TS=/data/tk947/w/ticks; REF=/data/tk947/run/hist/$w ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25; REF=/data/tk904/run/hist/$w ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS; REF=/data/tk903/gate/hist/$w ;;
  esac
  O=$R/$STEP/$w
  [ -s $O/done ] && continue
  idle; rm -rf $O; mkdir -p $R/$STEP; s=$(date +%s)
  if [ "$STEP" = sigsx ]; then
    P42_SIGSX=0:400 P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR --variants $R/cells-sx.txt --out $O --symbols "$(cat $SY)" \
      --threads 6 --cap-gb 20 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine $w"
    for c in c0 c5n; do cmp $O/$c/short-trades.csv $REF/$c/short-trades.csv >> $LOG 2>&1 || fail "gate $w $c"; done
  else
    P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR --variants $R/cells-skip.txt --out $O --symbols "$(cat $SY)" \
      --threads 6 --cap-gb 20 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab $R/ftab/$w.csv > $O.log 2>&1 || fail "engine $w"
    cmp $O/c0/short-trades.csv $REF/c0/short-trades.csv >> $LOG 2>&1 || fail "gate $w c0"
    cmp $O/c5g/short-trades.csv $REF/c5n/short-trades.csv >> $LOG 2>&1 || fail "gate $w c5g"
  fi
  echo ok > $O/done
  say "$STEP $w: $(( $(date +%s) - s )) s, gate PASS"
  [ "${ONE:-}" = 1 ] && break
done
say "$STEP done"
