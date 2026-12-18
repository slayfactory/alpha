#!/bin/bash
# TK-1125 P7 (R3's cap and the arm A3 on the frozen-centre base, one grid phase, the cells of P7_CELLS or the default list, with P3's 1-s marks) on srv: one pass over the armed windows, a pool over the coins.
# usage: PHASE=0|250|500|750 NPROC=2 [P7_CELLS=...] [R3_ONLY=A,B] OUT=/data/tk1125/wick-p7 systemd-run --unit=tk1125-p7-ph$PHASE --property=Nice=19 --property=MemoryMax=40G bash run_wick_p7.sh
set -e
CODE=${CODE:-/data/tk1125/code-p7}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-p7}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
export R3_PHASE=${PHASE:-0}
export R3_TAG=${R3_TAG:-p7-ph$R3_PHASE}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-p7}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT/logs $NUMBA_CACHE_DIR
s=$(date +%s)
$PY wick_p7.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-2} > $OUT/logs/p7-ph$R3_PHASE.log 2>&1
echo "WALL p7 phase $R3_PHASE $(( $(date +%s) - s )) s" | tee -a $OUT/logs/wall.txt
