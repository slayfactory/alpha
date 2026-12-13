#!/bin/bash
# TK-1052 (PS-1388): one engine batch of cells x 14 windows (y08..y12 m01..m06 wa wb wc: the windows that own the entries <= 13.11.2026; n1 / fwd own only later days and are NOT run,
# so the days 11.12 / 12.12.2026 are never reached). Copy of tools/p42/tk1045/run45.sh (itself of tk1036/run.sh) + `--sig-cache` of TK-1051; the empty cells (EMPTY, a list) are compared with the base byte for byte.
#   systemd-run --unit=tk1052-<batch> --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1052/code/run52.sh <bin> <cells file> <out root> <P42_XE file>      (srv)
# env: THREADS (default 8), KEEP=1 (--keep-orders), WINS (smoke slice), OFFS (cells compared with the stored TK-1024 cell, default x_e25_cn), EMPTY (the empty-key cells, default `g0_empty`), SIGC (sig-cache dir, default /data/p42-sigcache; empty = off).
# ONE engine process at a time (/data/p42-engine.lock); no --store-verify (the tick store is proven).
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=$1; CELLS=$2; R=$3; export P42_XE=$4; LOG=$R/run.log
REF=${REF:-/data/tk1024/run}
OFFS="${OFFS-x_e25_cn}"
EMPTY="${EMPTY-g0_empty}"
SIGC=${SIGC-/data/p42-sigcache}
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
LAST=$(tail -1 $CELLS | cut -d' ' -f1)
[ -s "$P42_XE" ] || fail "no P42_XE $P42_XE"
say "start bin=$BIN md5=$(md5sum < $BIN | cut -c1-8) cells=$(grep -c . $CELLS) xe=$P42_XE rows=$(wc -l < $P42_XE)"
exec 9>>/data/p42-engine.lock; flock -w 7200 9 || fail "lock busy"
KO=""; [ "${KEEP:-0}" = 1 ] && KO="--keep-orders"
for w in ${WINS:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc}; do
  case $w in
    m0*) CA=/data/tk947/w/$w/cache; TR=/data/tk947/w/$w/aggtrades; SY=/data/tk947/w/$w/symbols.txt; TS=/data/tk947/w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25 ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS ;;
  esac
  O=$R/run/$w
  [ -s $O/$LAST/short-trades.csv ] && continue
  idle; rm -rf $O; mkdir -p $R/run; s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR --variants $CELLS --out $O --symbols "$(cat $SY)" \
    --threads ${THREADS:-8} --cap-gb 8 --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH $KO --ftab @hot ${SIGC:+--sig-cache $SIGC} > $O.log 2>&1 || fail "engine $w"
  for c in $OFFS; do
    X=$REF/$w/$c/short-trades.csv
    [ -s $X ] || fail "no reference $X"
    cmp $O/$c/short-trades.csv $X >> $LOG 2>&1 || fail "gate G-off $w $c != $X"
  done
  for e in $EMPTY; do [ -d $O/$e ] && { cmp $O/$e/short-trades.csv $O/x_e25_cn/short-trades.csv >> $LOG 2>&1 || fail "gate G0-a $w $e != x_e25_cn"; }; done
  say "$w: $(( $(date +%s) - s )) s, gates PASS; x_e25_cn $(( $(wc -l < $O/x_e25_cn/short-trades.csv) - 1 )) trades; out $(du -sk $O | cut -f1) KB; free $(df -BG --output=avail /data | tail -1 | tr -d " G") GB"
  [ $(df -BG --output=avail /data | tail -1 | tr -d " G") -lt 15 ] && fail "free space under 15 GB"
done
say "run done"
