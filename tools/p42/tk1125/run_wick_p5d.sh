#!/bin/bash
# TK-1125 P5d: the stops from the deepest rung (`wick_p5d.py`) on the STORED fills of ONE base cell at ONE grid phase, month 14.10-13.11.2026, on srv (no engine run: the tape slice, the 1-s centre and the walker only).
# usage (one unit per base and phase; 8 units, started three at a time):
#   systemd-run --unit=tk1125-p5d-r3-0 --property=Nice=19 --property=MemoryMax=7G --setenv=ENGINE=r3 --setenv=CELL=0.33:0:1:0 --setenv=PHASE=0 --setenv=TAG=ph0 bash /data/tk1125/code-p5d/run_wick_p5d.sh
#   (r2: CELL=10:p15:a0.33@1; PHASE 0 / 250 / 500 / 750; the stored file is $IN/run-<engine>-ph<phase>.npz)
set -e
export CODE=${CODE:-/data/tk1125/code-p5d}
export OUT=${OUT:-/data/tk1125/wick-p5d}
export IN=${IN:-/data/tk1125/p5d-in/runs}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-p5d}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
cd $CODE
mkdir -p $OUT/logs $NUMBA_CACHE_DIR
s=$(date +%s)
export P5_ENGINE=$ENGINE P5_CELL=$CELL P5_PHASE=$PHASE P5_TAG=${TAG:-ph$PHASE} P5_CAPS=${CAPS:-/data/tk1125/p5b-in/capitals.csv} P5_ONLY=${ONLY:-} P5D_STACK=${STACK:-}
$PY wick_p5d.py run $IN/run-$ENGINE-ph$PHASE.npz $OUT ${NPROC:-1} > $OUT/logs/p5d-$ENGINE-${TAG:-ph$PHASE}.log 2>&1
echo "WALL p5d $ENGINE ${TAG:-ph$PHASE} $(( $(date +%s) - s )) s" | tee -a $OUT/logs/wall.txt
