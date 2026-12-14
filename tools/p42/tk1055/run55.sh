#!/bin/bash
# TK-1055 (protocol v2): the 13 engine cells x 14 windows, ONE `breakout tick --jobs` call per window (jobs A, B, C = the cell files), all 8 threads, one engine process at a time (lock /data/p42-engine.lock).
# Reuses the window table of tools/p42/tk957/windows.sh and the call of tools/p42/tk1045/run45.sh; the gate G1-a compares base, p10k6, p10h0 with the stored TK-1053 cells byte for byte in every window.
#   systemd-run --unit=tk1055-run --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1055/code/run55.sh <bin> <cells dir> <out root> <P42_XE file>
# lock: engine-lock.sh = the TK-1054 part 2 ticket queue in front of /data/p42-engine.lock (copy of /data/tk1054/src-p2b/tools/p42/tk1054/engine-lock.sh; this run is class research)
# env: THREADS (8), KEEP=1 (--keep-orders), WINS (smoke slice), GATE=0 (no G1-a compare, smoke only), REF (stored TK-1053 batch b run dir).
set -uo pipefail
. ${WINDOWS:-/data/tk1055/r/windows55.sh}
BIN=$1; CD=$2; R=$3; export P42_XE=$4; LOG=$R/run.log
REF=${REF:-/data/tk1053/run/b/run}
THREADS=${THREADS:-8}
mkdir -p $R
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" > /dev/null; do sleep 5; done; }
[ -s "$P42_XE" ] || fail "no P42_XE $P42_XE"
say "start bin=$BIN md5=$(md5sum < $BIN | cut -c1-8) cells=$(cat $CD/cells_?.txt | grep -c .) xe=$P42_XE rows=$(wc -l < $P42_XE) threads=$THREADS keep=${KEEP:-0}"
. ${ENGINE_LOCK:-/data/tk1055/code/engine-lock.sh}; p42_lock_acquire || fail "lock busy"   # TK-1054 part 2 queue: research class waits behind PRIORITY=speed tickets, then the plain flock
KO=""; [ "${KEEP:-0}" = 1 ] && KO="--keep-orders"
T_START=$(date +%s.%N); ENG=0
for w in ${WINS:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc}; do
  case $w in
    m0*) CA=/data/tk1055/r/tk947w/$w/cache; TR=/data/tk1055/r/tk947w/$w/aggtrades; SY=/data/tk1055/r/tk947w/$w/symbols.txt; TS=/data/tk1055/r/tk947w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS25 ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=${P42_SYMS[$w]}; TS=$P42_TICKS ;;
  esac
  O=$R/run
  JF=$R/jobs_$w.txt
  : > $JF; for j in A B C; do echo "$CD/cells_$j.txt $R/$j/run/$w" >> $JF; done
  [ -s $R/C/run/$w/p10n30/short-trades.csv ] && continue
  idle; rm -rf $R/A/run/$w $R/B/run/$w $R/C/run/$w
  TIMEFORMAT='%R %U %S'
  { time P42_T0=${P42_WT0[$w]} P42_SIDES=short $BIN breakout tick --cache $CA --trades $TR --jobs $JF --symbols "$(cat $SY)" \
      --threads $THREADS --cap-gb 8 --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH $KO --ftab @hot > $R/$w.log 2>&1 || fail "engine $w"; } 2> $R/$w.time
  read -r RE US SY_ < $R/$w.time
  ENG=$(awk -v a="$ENG" -v b="$RE" 'BEGIN{printf "%.2f", a+b}')
  IDLE=$(awk -v u="$US" -v s="$SY_" -v r="$RE" -v t="$THREADS" 'BEGIN{printf "%.3f", 1-(u+s)/(r*t)}')
  if [ "${GATE:-1}" = 1 ]; then
    for c in x_e25_cn p10k6 p10h0; do
      cmp $R/A/run/$w/$c/short-trades.csv $REF/$w/$c/short-trades.csv >> $LOG 2>&1 || fail "gate G1-a $w $c != $REF/$w/$c"
    done
  fi
  say "$w: wall $RE s, user $US s, sys $SY_ s, thread idle share $IDLE, gates PASS; base $(( $(wc -l < $R/A/run/$w/x_e25_cn/short-trades.csv) - 1 )) rows; free $(df -BG --output=avail /data | tail -1 | tr -d " G") GB"
done
T_END=$(date +%s.%N)
say "run done: engine wall sum $ENG s, chain wall $(awk -v a="$T_END" -v b="$T_START" 'BEGIN{printf "%.1f", a-b}') s, engine share of chain $(awk -v e="$ENG" -v a="$T_END" -v b="$T_START" 'BEGIN{printf "%.3f", e/(a-b)}')"
