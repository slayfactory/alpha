#!/bin/bash
# TK-1108 part B: ONE window, ONE variants file (N entry configs), ONE mode — the wall time of the whole `breakout tick` call, its CPU use and the stage lines of its log.
#   systemd-run --unit=tk1108b-bench --collect -p MemoryMax=40G -p Nice=10 bash batch_bench.sh <bin> <variants file> <window> <mode> <out dir>
# mode: prime        phase 1 only (fills the signal cache, P42_SIGSX_ONLY, no table)
#       single       one table per line (P42_XTABLE, the engine's own portfolio run per variant kept — the hook as it is)
#       single-lean  the same with P42_SIGSX_ONLY (no portfolio run: the table work alone)
#       batch        one batch table (P42_XBATCH) with P42_SIGSX_ONLY
#       batch-full   one batch table, the engine's portfolio run per variant kept
#       batch-check  batch + the in-process parity of every config against table::build (P42_XBATCH_CHECK)
# env: THREADS (8), SIGC (signal cache dir, default /data/tk1108b/sigcache), HORIZON_H (72), CAP_GB (8), WINDOWS_SH
set -uo pipefail
BIN=${1:?binary}; VAR=${2:?variants file}; w=${3:?window}; MODE=${4:?mode}; OUT=${5:?out dir}
. ${WINDOWS_SH:-/data/tk1107c/code/windows1107.sh}
. ${ENGINE_LOCK_SH:-"$(dirname "${BASH_SOURCE[0]}")/../tk1054/engine-lock.sh"}
declare -A OWN=([y08]=2025-08-01,2025-08-31 [y09]=2025-09-01,2025-09-30 [y10]=2025-10-01,2025-10-31 [y11]=2025-11-01,2025-11-30 [y12]=2025-12-01,2025-12-31
  [m01]=2026-01-01,2026-01-31 [m02]=2026-02-01,2026-02-28 [m03]=2026-03-01,2026-03-31 [m04]=2026-04-01,2026-04-30 [m05]=2026-05-01,2026-05-31 [m06]=2026-06-01,2026-06-30
  [wa]=2026-07-01,2026-08-25 [wb]=2026-08-26,2026-09-24 [wc]=2026-09-25,2026-11-13 [n1]=2026-11-14,2026-11-24 [fwd]=2026-11-25,2026-12-10)
THREADS=${THREADS:-8}; SIGC=${SIGC-/data/tk1108b/sigcache}
case $w in
  m0*) CA=/data/tk1055/r/tk947w/$w/cache; TR=/data/tk1055/r/tk947w/$w/aggtrades; SY=$(cat /data/tk1055/r/tk947w/$w/symbols.txt); TS=/data/tk1055/r/tk947w/ticks ;;
  y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS25 ;;
  fwd) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat $(p42_fwd_syms)); TS=$P42_TICKS ;;
  *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS ;;
esac
mkdir -p "$OUT" ${SIGC:+"$SIGC"}
XE=(); 
case $MODE in
  prime) XE=(P42_SIGSX_ONLY=1) ;;
  single) XE=(P42_XTABLE=$OUT/tables) ;;
  single-lean) XE=(P42_XTABLE=$OUT/tables P42_SIGSX_ONLY=1) ;;
  batch) XE=(P42_XBATCH=$OUT/batch P42_SIGSX_ONLY=1) ;;
  batch-full) XE=(P42_XBATCH=$OUT/batch) ;;
  batch-check) XE=(P42_XBATCH=$OUT/batch P42_SIGSX_ONLY=1 P42_XBATCH_CHECK=$OUT/scratch) ;;
  *) echo "mode?"; exit 2 ;;
esac
PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
N=$(grep -cvE '^\s*(#|$)' "$VAR")
read -r l1 l2 l3 < /proc/loadavg
TIMEFORMAT='%R %U %S'
s=$(date +%s%N)
t=$( { time env P42_T0=${P42_WT0[$w]} P42_SIDES=short P42_XWIN=$w P42_XOWN=${OWN[$w]} P42_XGRAPH=$P42_GRAPH P42_XHORIZON_H=${HORIZON_H:-72} "${XE[@]}" \
    $BIN breakout tick --cache $CA --trades $TR --variants $VAR --out $OUT/engine --symbols "$SY" --threads $THREADS --cap-gb ${CAP_GB:-8} \
      --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot ${SIGC:+--sig-cache $SIGC} > $OUT/log 2>&1; echo "rc=$?" >> $OUT/log; } 2>&1 )
e=$(date +%s%N)
set -- $t
awk -v w=$w -v m=$MODE -v n=$N -v real=$1 -v u=$2 -v sy=$3 -v th=$THREADS -v ld="$l1" 'BEGIN{ nc=th; printf "BENCH %s %s N=%d wall %.1f s, cpu %.1f s user + %.1f s sys, idle share of %d threads %.0f %%, load before %s\n", w, m, n, real, u, sy, nc, 100*(1-(u+sy)/(real*nc)), ld }'
grep -E "фаза 1 готова|фаза 2: стена|xgrid batch|готово:|rc=" $OUT/log | cut -c1-400 | head -12
