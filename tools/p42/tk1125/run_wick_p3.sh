#!/bin/bash
# TK-1125 P3 (mark-to-market column of the grid engine: every open position marked at each 1-s close) on srv: the cells of R2_CELLS in one pass over the armed windows, a pool over the coins.
# usage: R2_CELLS="10:p15:none,60:2:a0.33@0,10:p15:a0.33@1" R2_TAG=p3 OUT=/data/tk1125/wick-p3 NPROC=3 systemd-run --unit=tk1125-p3 --property=Nice=19 --property=MemoryMax=40G bash run_wick_p3.sh
set -e
CODE=${CODE:-/data/tk1125/code-p3}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-p3}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-p3}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT $NUMBA_CACHE_DIR
s=$(date +%s); $PY wick_p3.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-3}; echo "WALL run ${R2_TAG:-p3} $(( $(date +%s) - s )) s"
