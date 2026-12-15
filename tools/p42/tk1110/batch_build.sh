#!/bin/bash
# TK-1110 (protocol A3): the batch table of the 32 entry lines, one `breakout tick` call per window (P42_XBATCH, signal phase only: P42_SIGSX_ONLY), windows through a pool of JOBS x THREADS
# (TK-1054 part 2 driver idea: 2 x 4); CHECK=1 turns on P42_XBATCH_CHECK (every config's view compared with its own single table, byte for byte; gate G3); the engine lock is taken once here. The signal cache is the standard one: the executable's hash is in its key, so the first call of a binary is cold.
#   systemd-run --unit=tk1110-batch --collect -p MemoryMax=50G -p CPUQuota=760% bash batch_build.sh <bin> <entry lines file> <out root> [windows...]
set -uo pipefail
BIN=${1:?binary}; VAR=${2:?entry lines file}; OUT=${3:?out root}; shift 3
WINS=${*:-y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd}
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
. ${WINDOWS_SH:-/data/tk1107c/code/windows1107.sh}
. $HERE/../tk1054/engine-lock.sh
declare -A OWN=([y08]=2025-08-01,2025-08-31 [y09]=2025-09-01,2025-09-30 [y10]=2025-10-01,2025-10-31 [y11]=2025-11-01,2025-11-30 [y12]=2025-12-01,2025-12-31
  [m01]=2026-01-01,2026-01-31 [m02]=2026-02-01,2026-02-28 [m03]=2026-03-01,2026-03-31 [m04]=2026-04-01,2026-04-30 [m05]=2026-05-01,2026-05-31 [m06]=2026-06-01,2026-06-30
  [wa]=2026-07-01,2026-08-25 [wb]=2026-08-26,2026-09-24 [wc]=2026-09-25,2026-11-13 [n1]=2026-11-14,2026-11-24 [fwd]=2026-11-25,2026-12-10)
THREADS=${THREADS:-4}; JOBS=${JOBS:-2}; SIGC=${SIGC-/data/p42-sigcache}
mkdir -p $OUT; p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
one() {
  local w=$1 CA TR SY TS
  case $w in
    m0*) CA=/data/tk1055/r/tk947w/$w/cache; TR=/data/tk1055/r/tk947w/$w/aggtrades; SY=$(cat /data/tk1055/r/tk947w/$w/symbols.txt); TS=/data/tk1055/r/tk947w/ticks ;;
    y*) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS25 ;;
    fwd) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat $(p42_fwd_syms)); TS=$P42_TICKS ;;
    *) CA=${P42_CACHE[$w]}; TR=${P42_TRADES[$w]}; SY=$(cat ${P42_SYMS[$w]}); TS=$P42_TICKS ;;
  esac
  mkdir -p $OUT/$w; local s=$(date +%s)
  env P42_T0=${P42_WT0[$w]} P42_SIDES=short P42_XWIN=$w P42_XOWN=${OWN[$w]} P42_XGRAPH=$P42_GRAPH P42_XHORIZON_H=${HORIZON_H:-72} P42_XBATCH=$OUT/$w/batch P42_SIGSX_ONLY=1 ${CHECK:+"P42_XBATCH_CHECK=$OUT/$w/scratch"} \
    $BIN breakout tick --cache $CA --trades $TR --variants $VAR --out $OUT/$w/engine --symbols "$SY" --threads $THREADS --cap-gb ${CAP_GB:-8} \
      --tick-store $TS --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot ${SIGC:+--sig-cache $SIGC} > $OUT/$w.log 2>&1
  echo "$w rc=$? $(( $(date +%s) - s )) s" | tee -a $OUT/walls.txt
}
run=0
for w in $WINS; do
  while [ $run -ge $JOBS ]; do wait -n; run=$((run-1)); done
  one $w & run=$((run+1))
done
wait
