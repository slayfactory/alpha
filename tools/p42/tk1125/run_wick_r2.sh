#!/bin/bash
# TK-1125 R2 (entry depth in %, leg window W, one slide gate; two clocks) on srv: one pass over the armed windows, all cells of R2_CELLS per coin and tape decode, a pool over the coins.
# usage: R2_CLOCK=grid|event R2_CELLS="10:p15:none,20:none:none" R2_TAG=flags [R2_ONLY=A,B] OUT=/data/tk1125/wick-r2 NPROC=8 systemd-run --unit=tk1125-r2 --property=Nice=19 --property=MemoryMax=40G bash run_wick_r2.sh
set -e
CODE=${CODE:-/data/tk1125/code-r2}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-r2}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-r2}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT $NUMBA_CACHE_DIR
s=$(date +%s); $PY wick_r2.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-8}; echo "WALL run ${R2_CLOCK:-grid} ${R2_TAG:-} $(( $(date +%s) - s )) s"
