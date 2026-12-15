#!/bin/bash
# TK-1108: the per-signal tables of one entry config for the windows — ONE `breakout tick` call per window with P42_XTABLE (the engine builds phase 1 / the signal cache and the table; its own
# portfolio result of the entry cell and of the P42_XCELLS cells is written beside it for the parity).
#   systemd-run --unit=tk1108-tables --collect -p MemoryMax=40G -p Nice=10 bash build_tables.sh <bin> <cells file: first line = the entry cell> <xref cells file | -> <out dir> [windows…]
# env: THREADS (default 8), WINDOWS_SH (default /data/tk1107c/code/windows1107.sh), SIGC (default /data/p42-sigcache), HORIZON_H (default 72), JOBS (windows at once, default 2)
set -uo pipefail
BIN=${1:?binary}; ENTRY=${2:?entry cells file}; XREF=${3:--}; OUT=${4:?out dir}; shift 4
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
. ${WINDOWS_SH:-/data/tk1107c/code/windows1107.sh}
. ${ENGINE_LOCK_SH:-"$(dirname "${BASH_SOURCE[0]}")/../tk1054/engine-lock.sh"}
declare -A OWN=([y08]=2025-08-01,2025-08-31 [y09]=2025-09-01,2025-09-30 [y10]=2025-10-01,2025-10-31 [y11]=2025-11-01,2025-11-30 [y12]=2025-12-01,2025-12-31
  [m01]=2026-01-01,2026-01-31 [m02]=2026-02-01,2026-02-28 [m03]=2026-03-01,2026-03-31 [m04]=2026-04-01,2026-04-30 [m05]=2026-05-01,2026-05-31 [m06]=2026-06-01,2026-06-30
  [wa]=2026-07-01,2026-08-25 [wb]=2026-08-26,2026-09-24 [wc]=2026-09-25,2026-11-13 [n1]=2026-11-14,2026-11-24 [fwd]=2026-11-25,2026-12-10)
THREADS=${THREADS:-8}; JOBS=${JOBS:-2}; SIGC=${SIGC-/data/p42-sigcache}
mkdir -p $OUT/tables $OUT/log
p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
one() {
  local w=$1 CA TR SY TS
  case $w in
    m0*) CA=/data/tk1055/r/tk947w/$w/cache; TR=/data/tk1055/r/tk947w/$w/aggtrades; SY=$(cat /data/tk1055/r/tk947w/$w/symbols.txt); TS=/data/tk1055/r/tk947w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS25 ;;
    fwd) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat $(p42_fwd_syms)); TS=$P42_TICKS ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS ;;
  esac
  local s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short P42_XTABLE=$OUT/tables/$w P42_XWIN=$w P42_XOWN=${OWN[$w]} P42_XGRAPH=$P42_GRAPH P42_XHORIZON_H=${HORIZON_H:-72} \
    P42_XCELLS=$([ "$XREF" != - ] && echo $XREF) \
    $BIN breakout tick --cache $CA --trades $TR --variants $ENTRY --out $OUT/engine/$w --symbols "$SY" --threads $THREADS --cap-gb ${CAP_GB:-8} \
      --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot ${SIGC:+--sig-cache $SIGC} > $OUT/log/$w.log 2>&1
  echo "$w rc=$? $(( $(date +%s) - s )) s"
}
run=0
for w in $WINS; do
  while [ $run -ge $JOBS ]; do wait -n; run=$((run-1)); done
  one $w & run=$((run+1))
done
wait
