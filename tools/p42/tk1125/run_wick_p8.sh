#!/bin/bash
# TK-1125 round-2 P8 (critic record spec v3 §6): the leg window W 90 / 120 under the approach-share gate >= 0.33 (5 / 30 s as the brief says, 10 / 60 s as R0's gate cell is defined in P4), p15 floor, with the P3 mark-to-market column, at ONE grid phase (ms) of the 1-s clock, month 14.10-13.11.2026, on srv.
# The fifth cell is W60 / 5 / 30 = P4's W60s5: the blind check that adding 90 to the engine's window list left the other cells unchanged (its fills must equal P4's stored ones).
# usage: PHASE=0|250|500|750 NPROC=1 OUT=/data/tk1125/wick-p8 CODE=/data/tk1125/code-p8 systemd-run --unit=tk1125-p8-$PHASE --property=Nice=19 --property=MemoryMax=40G bash run_wick_p8.sh
set -e
CODE=${CODE:-/data/tk1125/code-p8}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=/data/tk1125/numba-p8
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-p8}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT/logs $NUMBA_CACHE_DIR
s=$(date +%s)
export P3_ENGINE=r2 R2_CLOCK=grid R2_PHASE=$PHASE R2_TAG=p8ph$PHASE R2_ONLY=${ONLY:-}
export R2_CELLS="90:p15:a0.33@0,120:p15:a0.33@0,90:p15:a0.33@1,120:p15:a0.33@1,60:p15:a0.33@0"
$PY wick_p3.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-1} > $OUT/logs/p8-ph$PHASE.log 2>&1
echo "WALL p8 phase $PHASE $(( $(date +%s) - s )) s" | tee -a $OUT/logs/wall.txt
