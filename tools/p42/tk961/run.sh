#!/bin/bash
# TK-961 (critic of TK-960; copy of tools/p42/tk960/run.sh, threads 2): engine lever cells on the c0 key line, 2025 y01…y12 + 2026 m01…m06 (TK-947 honest trees), wa, wb, wc, n1, fwd.
#   systemd-run --unit=tk960-<batch> --collect -p MemoryMax=24G -p CPUQuota=600% -p Nice=15 bash /data/tk960/code/run.sh <cells file> <out root>
# Gate: c0 (and c5n when present) byte-equal to the reference lists (2025 TK-904, 2026 TK-947 / TK-903). ONE engine process at a time (/data/p42-engine.lock), bot excluded.
# fwd: the reference ends 04.12, the live tree is longer → gate = the reference is a byte prefix of the new list (trades after 04.12 are cut by the analysis).
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
CELLS=$1; R=$2; LOG=$R/run.log
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
LAST=$(tail -1 $CELLS | cut -d' ' -f1)
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy"
for w in $P42_WINS25 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd; do
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=/data/tk947/w/$w/symbols.txt; TS=/data/tk947/w/ticks; REF=/data/tk947/run/hist/$w ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25; REF=/data/tk904/run/hist/$w ;;
    fwd) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(p42_fwd_syms); TS=$P42_TICKS; REF=/data/tk903/gate/fwd ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS; REF=/data/tk903/gate/hist/$w ;;
  esac
  O=$R/run/$w
  [ -s $O/$LAST/short-trades.csv ] && continue
  idle; rm -rf $O; mkdir -p $R/run; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR --variants $CELLS --out $O --symbols "$(cat $SY)" \
    --threads 2 --cap-gb 20 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine $w"
  for c in c0 c5n; do [ -d $O/$c ] && { head -$(wc -l < $REF/$c/short-trades.csv) $O/$c/short-trades.csv | cmp - $REF/$c/short-trades.csv >> $LOG 2>&1 || fail "gate $w $c != $REF"; }; done
  say "$w: $(( $(date +%s) - s )) s, gate PASS; c0 $(( $(wc -l < $O/c0/short-trades.csv) - 1 ))"
done
say "run done"
