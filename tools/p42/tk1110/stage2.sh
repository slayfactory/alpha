#!/bin/bash
# TK-1110 stage 2 (protocol §10): the picks of the sweep through the ENGINE itself (`breakout tick --variants`), one call per window, windows through a pool of JOBS x THREADS.
#   systemd-run --unit=tk1110-stage2 --collect -p MemoryMax=50G -p CPUQuota=760% bash stage2.sh <bin> <cells file> <out dir> [windows...]
# The cells file: `<name> <engine keys>` lines (pickcells.py). Output: <out>/engine/<window>/ (the engine's own result files, trade lists per cell).
set -uo pipefail
BIN=${1:?binary}; VAR=${2:?cells file}; OUT=${3:?out dir}; shift 3
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
. ${WINDOWS_SH:-/data/tk1107c/code/windows1107.sh}
. $HERE/../tk1054/engine-lock.sh
THREADS=${THREADS:-4}; JOBS=${JOBS:-2}; SIGC=${SIGC-/data/p42-sigcache}
mkdir -p $OUT/engine; p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
one() {
  local w=$1 CA TR SY TS
  case $w in
    m0*) CA=/data/tk1055/r/tk947w/$w/cache; TR=/data/tk1055/r/tk947w/$w/aggtrades; SY=$(cat /data/tk1055/r/tk947w/$w/symbols.txt); TS=/data/tk1055/r/tk947w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS25 ;;
    fwd) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat $(p42_fwd_syms)); TS=$P42_TICKS ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS ;;
  esac
  local s=$(date +%s)
  P42_T0=${P42_WT0[$w]} P42_SIDES=short P42_XHORIZON_H=${HORIZON_H:-72} \
    $BIN breakout tick --cache $CA --trades $TR --variants $VAR --out $OUT/engine/$w --symbols "$SY" --threads $THREADS --cap-gb ${CAP_GB:-8} \
      --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot ${SIGC:+--sig-cache $SIGC} > $OUT/$w.log 2>&1
  echo "$w rc=$? $(( $(date +%s) - s )) s" | tee -a $OUT/walls.txt
}
run=0
for w in $WINS; do
  while [ $run -ge $JOBS ]; do wait -n; run=$((run-1)); done
  one $w & run=$((run+1))
done
wait
