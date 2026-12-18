#!/bin/bash
# TK-1125 R1 (the h6c ladder on event clocks, per coin, month 14.10-13.11.2026) on srv: one pass over the armed windows, all cells of R1_CELLS per coin and tape decode, a pool over the coins.
# usage: [R1_CELLS="5:0.5,20:1"] [R1_TAG=grid] [R1_ONLY=A,B] OUT=/data/tk1125/wick-r1 NPROC=8 systemd-run --unit=tk1125-r1 --property=Nice=19 --property=MemoryMax=40G bash run_wick_r1.sh
set -e
CODE=${CODE:-/data/tk1125/code-r1}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-r1}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-r1}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT $NUMBA_CACHE_DIR
s=$(date +%s); $PY wick_r1.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-8}; echo "WALL run ${R1_TAG:-grid} $(( $(date +%s) - s )) s"
