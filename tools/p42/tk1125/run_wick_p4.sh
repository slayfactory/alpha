#!/bin/bash
# TK-1125 round-2 P4 (the crossing p15 floor x W 10 / 60 x approach share >= 0.33 on 5 / 30 and 10 / 60 s), the R2 base and the ungated reference, with the P3 mark-to-market column, at ONE grid phase (ms) of the 1-s clock, month 14.10-13.11.2026, on srv.
# KIND=r2: wick_p3.py (engine r2, grid clock) on the cells of GROUP (a = ref, R2 base, W10 share 5/30; b = W10 share 10/60, W60 share 5/30, W60 share 10/60); KIND=r3: wick_p3.py (engine r3) on R0's gate cell (gate in the engine) and the ungated reference.
# usage: KIND=r2|r3 GROUP=a|b PHASE=0|250|500|750 NPROC=1 OUT=/data/tk1125/wick-p4 systemd-run --unit=tk1125-p4-$KIND$GROUP-$PHASE --property=Nice=19 --property=MemoryMax=40G bash run_wick_p4.sh
set -e
CODE=${CODE:-/data/tk1125/code-p4p5}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=/data/tk1125/numba-p4p5-${KIND}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-p4}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT/logs $NUMBA_CACHE_DIR
s=$(date +%s)
if [ "$KIND" = "r2" ]; then
  export P3_ENGINE=r2 R2_CLOCK=grid R2_PHASE=$PHASE R2_TAG=ph$PHASE$GROUP R2_ONLY=${ONLY:-}
  if [ "$GROUP" = "a" ]; then export R2_CELLS="10:p15:none,60:2:a0.33@0,10:p15:a0.33@0"; else export R2_CELLS="10:p15:a0.33@1,60:p15:a0.33@0,60:p15:a0.33@1"; fi
  $PY wick_p3.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-1} > $OUT/logs/r2$GROUP-ph$PHASE.log 2>&1
else
  export P3_ENGINE=r3 R3_PHASE=$PHASE R3_TAG=r3ph$PHASE R3_ONLY=${ONLY:-}
  export R3_CELLS="0:0:1:0,0.33:0:1:0"
  $PY wick_p3.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-2} > $OUT/logs/r3-ph$PHASE.log 2>&1
fi
echo "WALL $KIND$GROUP phase $PHASE $(( $(date +%s) - s )) s" | tee -a $OUT/logs/wall.txt
