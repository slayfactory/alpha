#!/bin/bash
# TK-985 Part 3 + arm 2 (PS-1332 §3, PS-1341, PS-1342): 72 stop × take / time / no-hard-stop cells + 10 s1 cells, 16 windows (y08…y12, m01…m06, wa, wb, wc, n1, fwd).
#   systemd-run --unit=tk985-p3 --collect -p MemoryMax=12G -p CPUQuota=300% -p Nice=10 bash /data/tk985/code/run3.sh <bin> <cells file> <out root>
# Gates: G3 = x_e25_cn vs /data/tk960/b2, k5n_e25 vs /data/tk960/b3; G3b = k5n_e25_s30 vs /data/tk960/b3 — short-trades.csv byte-equal (fwd: stored list = byte prefix).
# ONE engine process at a time (/data/p42-engine.lock), bot excluded. Copy of /data/tk960/code/run.sh with these windows, binary, threads and gates.
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=$1; CELLS=$2; R=$3; LOG=$R/run.log
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
LAST=$(tail -1 $CELLS | cut -d' ' -f1)
say "start bin=$BIN md5=$(md5sum < $BIN | cut -c1-8) cells=$(grep -c . $CELLS)"
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy"
for w in y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd; do
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=/data/tk947/w/$w/symbols.txt; TS=/data/tk947/w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25 ;;
    fwd) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(p42_fwd_syms); TS=$P42_TICKS ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS ;;
  esac
  O=$R/run/$w
  [ -s $O/$LAST/short-trades.csv ] && continue
  idle; rm -rf $O; mkdir -p $R/run; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR --variants $CELLS --out $O --symbols "$(cat $SY)" \
    --threads 3 --cap-gb 8 --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine $w"
  for g in "x_e25_cn b2" "k5n_e25 b3" "k5n_e25_s30 b3"; do
    set -- $g; REF=/data/tk960/$2/run/$w/$1/short-trades.csv
    [ -s $REF ] || fail "no reference $REF"
    head -c $(stat -c %s $REF) $O/$1/short-trades.csv | cmp - $REF >> $LOG 2>&1 || fail "gate $w $1 != $REF"
    [ $w = fwd ] || cmp $O/$1/short-trades.csv $REF >> $LOG 2>&1 || fail "gate $w $1 longer than $REF"
  done
  say "$w: $(( $(date +%s) - s )) s, G3 + G3b PASS; x_e25_cn $(( $(wc -l < $O/x_e25_cn/short-trades.csv) - 1 )) trades"
done
say "run done"
