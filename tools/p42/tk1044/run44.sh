#!/bin/bash
# TK-1044 (PS-1386): one engine batch of cells x 14 windows (y08..y12 m01..m06 wa wb wc: the windows that own the entries <= 13.11.2026; n1 / fwd own only later days and are NOT run,
# so the days 11.12 / 12.12.2026 are never reached; protocol section 16 item 2). Copy of the run script of TK-1045 (itself a copy of tools/p42/tk1036/run.sh with P42_XE).
#   systemd-run --unit=tk1044-<batch> --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1044/code/run44.sh <bin> <cells file> <out root> <P42_XE file>      (srv)
# env: THREADS (default 8), KEEP=1 (--keep-orders), WINS (smoke slice), OFFS (cells compared with the stored TK-1024 cell, default x_e25_cn), EMPTY (the empty-xk cell, default g0_xk9).
# Gate G-off: the control x_e25_cn byte-equal to /data/tk1024/run/<w>/x_e25_cn; gate G0-a: the empty-xk cell byte-equal to x_e25_cn.
# ONE engine process at a time (/data/p42-engine.lock, flock); no --store-verify (the tick store is proven).
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=$1; CELLS=$2; R=$3; export P42_XE=$4; LOG=$R/run.log
REF=${REF:-/data/tk1024/run}
OFFS="${OFFS-x_e25_cn}"
EMPTY="${EMPTY-g0_xk9}"
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
LAST=$(tail -1 $CELLS | cut -d' ' -f1)
[ -s "$P42_XE" ] || fail "no P42_XE $P42_XE"
grep -E ' sw[a-z]*=' $CELLS > /dev/null && fail "a cell line carries an sw* key (protocol section 16 item 1)"
say "start bin=$BIN md5=$(md5sum < $BIN | cut -c1-8) sha256=$(sha256sum < $BIN | cut -c1-16) cells=$(grep -c . $CELLS) xe=$P42_XE rows=$(wc -l < $P42_XE)"
exec 9>>/data/p42-engine.lock; flock -w 14400 9 || fail "lock busy"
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
    --threads ${THREADS:-8} --cap-gb 8 --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH $KO --ftab @hot > $O.log 2>&1 || fail "engine $w"
  for c in $OFFS; do
    X=$REF/$w/$c/short-trades.csv
    [ -s $X ] || fail "no reference $X"
    cmp $O/$c/short-trades.csv $X >> $LOG 2>&1 || fail "gate G-off $w $c != $X"
  done
  if [ -n "$EMPTY" ] && [ -d $O/$EMPTY ]; then cmp $O/$EMPTY/short-trades.csv $O/x_e25_cn/short-trades.csv >> $LOG 2>&1 || fail "gate G0-a $w $EMPTY != x_e25_cn"; fi
  say "$w: $(( $(date +%s) - s )) s, gates PASS; x_e25_cn $(( $(wc -l < $O/x_e25_cn/short-trades.csv) - 1 )) trades; out $(du -sk $O | cut -f1) KB; free $(df -BG --output=avail /data | tail -1 | tr -d " G") GB"
  [ $(df -BG --output=avail /data | tail -1 | tr -d " G") -lt 15 ] && fail "free space under 15 GB"
done
say "run done"
