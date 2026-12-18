#!/bin/bash
# TK-1125 R3 (the stack cap x re-entry on the E1 composed base, 1-s grid clock, month 14.10-13.11.2026) on srv: one pass over the armed windows, all cells of R3_CELLS per coin and tape decode, a pool over the coins.
# usage: [R3_CELLS="0:4:1:1,0.33:2:1:0"] [R3_TAG=main] [R3_ONLY=A,B] OUT=/data/tk1125/wick-r3 NPROC=8 systemd-run --unit=tk1125-r3 --property=Nice=19 --property=MemoryMax=40G bash run_wick_r3.sh
set -e
CODE=${CODE:-/data/tk1125/code-r3}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-r3}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-r3}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT $NUMBA_CACHE_DIR
s=$(date +%s); $PY wick_r3.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-8}; echo "WALL run ${R3_TAG:-main} $(( $(date +%s) - s )) s"
