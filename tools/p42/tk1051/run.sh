#!/bin/bash
# TK-1051: copy of tools/p42/tk1036/run.sh with the signal cache (--sig-cache $SIGC; SIGC= empty turns it off; a cell with lq=N turns it off itself: the cache has no ladder pivot) -
#   a repeat of a window with the same binary skips phase 1; the GCD sidecars then go to <sig-cache>/gcd. The binary of TK-1051 also puts them next to the tick store without a cache.
# TK-1036 (PS-1378): 16 cells (2 stored controls as the byte gate + 14 param-only cells) x 16 windows; WINS="m02" = the smoke slice. Copy of tools/p42/tk1024/run.sh.
#   systemd-run --unit=tk1024-run --collect -p MemoryMax=40G -p CPUQuota=300% -p Nice=10 bash /data/tk1024/code/run.sh <bin> <cells file> <out root>      (srv)
# Gate G-off: every `off` cell byte-equal to the stored cell of /data/tk985/p3/run (short-trades.csv; fwd: the stored list is a byte prefix). A copy of /data/tk985/code/run3.sh with the cells and the gate list of this task.
# ONE engine process at a time (/data/p42-engine.lock); no --store-verify (the tick store is proven).
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=$1; CELLS=$2; R=$3; LOG=$R/run.log
REF=${REF:-/data/tk1024/run}
SIGC=${SIGC-/data/p42-sigcache}
grep -qE " lq=[1-9]" $CELLS && SIGC=
OFFS="${OFFS-x_e25_cn cn_s6p0_m2}"
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
LAST=$(tail -1 $CELLS | cut -d' ' -f1)
say "start bin=$BIN md5=$(md5sum < $BIN | cut -c1-8) cells=$(grep -c . $CELLS)"
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || fail "lock busy"
for w in ${WINS:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}; do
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
    --threads ${THREADS:-3} --cap-gb 8 --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot ${SIGC:+--sig-cache $SIGC} > $O.log 2>&1 || fail "engine $w"
  for c in $OFFS; do
    X=$REF/$w/$c/short-trades.csv
    [ -s $X ] || fail "no reference $X"
    head -c $(stat -c %s $X) $O/$c/short-trades.csv | cmp - $X >> $LOG 2>&1 || fail "gate G-off $w $c != $X"
    [ $w = fwd ] || cmp $O/$c/short-trades.csv $X >> $LOG 2>&1 || fail "gate G-off $w $c longer than $X"
  done
  say "$w: $(( $(date +%s) - s )) s, G-off PASS (2 cells); x_e25_cn $(( $(wc -l < $O/x_e25_cn/short-trades.csv) - 1 )) trades; out $(du -sk $O | cut -f1) KB; free $(df -BG --output=avail /data | tail -1 | tr -d " G") GB"; [ $(df -BG --output=avail /data | tail -1 | tr -d " G") -lt 15 ] && fail "free space under 15 GB"
done
say "run done"
