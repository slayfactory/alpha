#!/bin/bash
# TK-992 D2 (defs-v1): phase-1 signal dump (P42_SIGSX) of the stored K0N + e / K5N + e cells, NO key changed, tick windows y07 … n1 (block T; fwd excluded).
#   systemd-run --unit=tk992-dump --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 bash tools/p42/tk992/dump.sh /data/tk992/cells.txt /data/tk992/dump
# Gate G-dump: short-trades.csv of the re-run byte-equal to the stored cell (b2 / b3) in every window. ONE engine process at a time (/data/p42-engine.lock).
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=/data/tk903/bin/alpha-tk903.ecd4e417
CELLS=$1; R=$2; LOG=$R/run.log
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy"
for w in y07 y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1; do
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=/data/tk947/w/$w/symbols.txt; TS=/data/tk947/w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25 ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS ;;
  esac
  O=$R/run/$w
  [ -s $O/k5n_e25/short-trades.csv ] && continue
  idle; rm -rf $O; mkdir -p $R/run; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short P42_SIGSX=0:400 $BIN breakout tick --cache $CA --trades $TR --variants $CELLS --out $O --symbols "$(cat $SY)" \
    --threads 6 --cap-gb 20 --tick-store $TS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1 || fail "engine $w"
  for c in x_e25_cn k5n_e25; do
    case $c in x_e25_cn) REF=/data/tk960/b2/run/$w/$c ;; *) REF=/data/tk960/b3/run/$w/$c ;; esac
    cmp -s $O/$c/short-trades.csv $REF/short-trades.csv && say "$w $c G-dump PASS" || say "$w $c G-dump DIFF"
  done
  say "$w: $(( $(date +%s) - s )) s"
done
say "dump done"
