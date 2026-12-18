#!/bin/bash
# TK-1125 R6 (the selector «top N by the H-h NATR, no wick memory» on the E1 composed base, 1-s grid clock, month 14.10-13.11.2026) on srv: one pass over the list windows, all cells of R6_CELLS per coin and tape decode, a pool over the coins.
# usage: R6_STAGE=run|count [R6_CELLS="20:3,10:3"] [R6_TAG=c1] [R6_MODE=list|old] [R6_ONLY=A,B] OUT=/data/tk1125/wick-r6 NPROC=4 systemd-run --unit=tk1125-r6 --property=Nice=19 --property=MemoryMax=40G bash run_wick_r6.sh
set -e
CODE=${CODE:-/data/tk1125/code-r6}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-r6}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-r6}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT $NUMBA_CACHE_DIR
s=$(date +%s); $PY wick_r6.py ${R6_STAGE:-run} $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-4}; echo "WALL ${R6_STAGE:-run} ${R6_TAG:-main} $(( $(date +%s) - s )) s"
