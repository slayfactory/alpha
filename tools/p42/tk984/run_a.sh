#!/bin/bash
# TK-984 part A (prereg before the run): K0N + e 0,25 (x_e25_cn) and K5N + e 0,25 (k5n_e25) with places p 3 (gate) / p 1 / p 2,
# binary alpha-tk903.ecd4e417, TK-960 windows and universe (2025 y01…y12 + 2026 m01…m06, wa, wb, wc, n1, fwd).
#   systemd-run --unit=tk984-a --collect -p MemoryMax=24G -p CPUQuota=200% -p Nice=19 bash /data/tk984/code/tools/p42/tk984/run_a.sh <cells> <out root>
# Gate: the p 3 cells byte-equal to the stored TK-960 cells (b2 x_e25_cn, b3 k5n_e25) in every window (fwd: the stored list is a byte
# prefix — the live fwd tree is longer).
# Amendment 2 (PS-1339, В-266): 2025 inputs before 28.06.2025 are deleted → WINS25="y08 y09 y10 y11 y12" (env; default = all 12).
# ONE engine process at a time (/data/p42-engine.lock + idle wait), 2 threads.
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
CELLS=$1; R=$2; LOG=$R/run.log
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
LAST=$(tail -1 $CELLS | cut -d' ' -f1)
exec 9>>/data/p42-engine.lock; flock -w 36000 9 || fail "lock busy"
for w in ${WINS25:-$P42_WINS25} m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd; do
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
    --threads 2 --cap-gb 20 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine $w"
  for x in "x_e25_cn /data/tk960/b2" "k5n_e25 /data/tk960/b3"; do
    set -- $x; REF=$2/run/$w/$1/short-trades.csv
    head -$(wc -l < $REF) $O/$1/short-trades.csv | cmp - $REF >> $LOG 2>&1 || fail "gate $w $1 != $REF"
  done
  say "$w: $(( $(date +%s) - s )) s, gate PASS"
done
say "run done"
