#!/bin/bash
# TK-1125 R5 (the owner's exit list per STACK on the R2 gated base, 1-s grid clock, month 14.10-13.11.2026) on srv: one pass over the armed windows, the base engine cell once per window, every exit cell of R5 on the same fills, a pool over the coins.
# usage: [R5_CELLS=ctrl-live,stk-stopcap2] [R5_TAG=main] [R5_ONLY=A,B] OUT=/data/tk1125/wick-r5 NPROC=6 systemd-run --unit=tk1125-r5 --property=Nice=19 --property=MemoryMax=40G bash run_wick_r5.sh
set -e
CODE=${CODE:-/data/tk1125/code-r5}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-r5}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
export R5_CAPS=${R5_CAPS:-/data/tk1125/wick-r5/base-per-coin.csv}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-r5}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT $NUMBA_CACHE_DIR
s=$(date +%s); $PY wick_r5.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-6}; echo "WALL run ${R5_TAG:-main} $(( $(date +%s) - s )) s"
