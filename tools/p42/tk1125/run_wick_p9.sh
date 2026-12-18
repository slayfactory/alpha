#!/bin/bash
# TK-1125 P9 (R6's selector cells on R0's gate cell, the four grid phases in one pass: one tape decode per window, per phase one grid filter, gated + ungated kernel, with P3's 1-s marks) on srv: a pool over the coins.
# usage: NPROC=4 [P9_PHASES=0,250,500,750] [P9_SELS=20:3,10:3,40:3,20:1,20:6] [P9_ONLY=A,B] OUT=/data/tk1125/wick-p9 systemd-run --unit=tk1125-p9 --property=Nice=19 --property=MemoryMax=40G bash run_wick_p9.sh
set -e
CODE=${CODE:-/data/tk1125/code-p9}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-p9}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
export R3_TAG=${R3_TAG:-p9}
export P9_RANKDIR=${P9_RANKDIR:-/data/tk1125/wick-p9/ranks}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-p9}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT/logs $NUMBA_CACHE_DIR $P9_RANKDIR
s=$(date +%s)
$PY wick_p9.py run $ATTRS $EV $WATCH none $OUT ${NPROC:-4} > $OUT/logs/p9-${R3_TAG}.log 2>&1
echo "WALL p9 ${R3_TAG} phases ${P9_PHASES:-0,250,500,750} $(( $(date +%s) - s )) s" | tee -a $OUT/logs/wall.txt
