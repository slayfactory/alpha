#!/bin/bash
# TK-1125 round-2 P1: the R2 base (W60 / floor 2 % / approach share >= 0.33 on 5 / 30 s, gate in the engine = wick_r2.py), R0's gate cell (W10 / own p15 floor / share >= 0.33 on 10 / 60 s = wick_r3.py gate0.33-capnone-reoff)
# and the ungated reference (E1 base; both drivers carry it, as a cross-check) at ONE grid phase (ms) of the 1-s clock, month 14.10-13.11.2026, on srv.
# usage: KIND=r2|r3 PHASE=0|250|500|750 NPROC=2 [ONLY=A,B] OUT=/data/tk1125/wick-p1r2 systemd-run --unit=tk1125-p1r2-$KIND-$PHASE --property=Nice=19 --property=MemoryMax=40G bash run_p1_phases_r2.sh
set -e
CODE=${CODE:-/data/tk1125/code-p1r2}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=/data/tk1125/numba-p1r2-${KIND}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-p1r2}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT/logs $NUMBA_CACHE_DIR
s=$(date +%s)
if [ "$KIND" = "r2" ]; then
  export R2_CLOCK=grid R2_PHASE=$PHASE R2_TAG=ph$PHASE R2_ONLY=${ONLY:-}
  export R2_CELLS="10:p15:none,60:2:a0.33@0"
  $PY wick_r2.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-2} > $OUT/logs/r2-ph$PHASE.log 2>&1
else
  export R3_PHASE=$PHASE R3_TAG=ph$PHASE R3_ONLY=${ONLY:-}
  export R3_CELLS="0:0:1:0,0.33:0:1:0"
  $PY wick_r3.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-2} > $OUT/logs/r3-ph$PHASE.log 2>&1
fi
echo "WALL $KIND phase $PHASE $(( $(date +%s) - s )) s" | tee -a $OUT/logs/wall.txt
