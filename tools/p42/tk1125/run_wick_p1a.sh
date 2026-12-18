#!/bin/bash
# TK-1125 P1a (grid phase + grid step on h6c, per coin, month 14.10-13.11.2026) on srv: one process per step (P1A_STEP = the compile-time STEP of the kernels, one numba cache dir per step), then agg (tables, noise band).
# usage: STAGE=run|agg|all STEPS="1000 250 500 2000" NPROC=2 [P1A_ONLY=A,B OUT=...] systemd-run --unit=tk1125-p1a --property=Nice=19 --property=MemoryMax=20G bash run_wick_p1a.sh
set -e
CODE=${CODE:-/data/tk1125/code-p1a}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-p1a}
SRC=${SRC:-/data/tk1125/wick-k1}
K1FILLS=${K1FILLS:-/data/tk1125/wick-k1/kb/fills.csv.gz}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then
  for st in ${STEPS:-1000 250 500 2000}; do
    export P1A_STEP=$st
    export NUMBA_CACHE_DIR=/data/tk1125/numba-p1a-$st
    mkdir -p $NUMBA_CACHE_DIR
    s=$(date +%s); $PY wick_p1a.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-2}; echo "WALL step $st $(( $(date +%s) - s )) s"
  done
fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then
  unset P1A_STEP NUMBA_CACHE_DIR
  s=$(date +%s); if [ -f "$K1FILLS" ]; then $PY wick_p1a_agg.py $OUT $OUT/kb $K1FILLS; else $PY wick_p1a_agg.py $OUT $OUT/kb; fi; echo "WALL agg $(( $(date +%s) - s )) s"
fi
