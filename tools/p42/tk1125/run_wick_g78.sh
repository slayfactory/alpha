#!/bin/bash
# TK-1125 gap rows 7-8 (run stage): MODE=eng -> `wick_g78.py` (the P7 engine: E1 rules, R3 caps ungated, R4's reln_30 cut; cells G78_CELLS or the default list) ; MODE=r2 -> `wick_p3.py run` with P3_ENGINE=r2 (the R2 grid engine with the R3 cap: R2_CELLS "W:floor:gate[:cN]").
# One grid phase (ms) of the 1-s clock, month 14.10-13.11.2026, P3's 1-s marks, on srv.
# usage: MODE=eng|r2 PHASE=0|250|500|750 NPROC=1 OUT=/data/tk1125/wick-g78 [R3_ONLY=A,B | ONLY=A,B] [G78_CELLS=...] [R2_CELLS=...] CODE=<copy of tools/p42/tk1125> systemd-run --unit=tk1125-g78-<mode>-<ms> --property=Nice=19 --property=MemoryMax=40G bash run_wick_g78.sh
set -e
CODE=${CODE:-/data/tk1125/code-g78}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-g78}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
MODE=${MODE:-eng}
PHASE=${PHASE:-0}
OUT=${OUT:-/data/tk1125/wick-g78}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT/logs $NUMBA_CACHE_DIR
s=$(date +%s)
if [ "$MODE" = "r2" ]; then
  export P3_ENGINE=r2 R2_CLOCK=grid R2_PHASE=$PHASE R2_TAG=${R2_TAG:-g78r2ph$PHASE} R2_ONLY=${ONLY:-}
  export R2_CELLS=${R2_CELLS:-"60:2:a0.33@0,60:2:a0.33@0:c2,60:2:a0.33@0:c3,60:2:a0.33@0:c5,120:p15:a0.33@0,120:p15:a0.33@0:c2,120:p15:a0.33@0:c3,120:p15:a0.33@0:c5"}
  $PY wick_p3.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-1} > $OUT/logs/g78-r2-ph$PHASE.log 2>&1
else
  export R3_PHASE=$PHASE R3_TAG=${R3_TAG:-g78-ph$PHASE} R3_ONLY=${ONLY:-${R3_ONLY:-}}
  $PY wick_g78.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-1} > $OUT/logs/g78-eng-ph$PHASE.log 2>&1
fi
echo "WALL g78 $MODE phase $PHASE $(( $(date +%s) - s )) s" | tee -a $OUT/logs/wall.txt
