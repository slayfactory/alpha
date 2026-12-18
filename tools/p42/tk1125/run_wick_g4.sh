#!/bin/bash
# TK-1125 G4: P2's fill models (`wick_g4_fillq.py`) on the STORED fills of ONE base at ONE grid phase, month 14.10-13.11.2026, on srv (no engine run: the tape slice and the 1-s marks only).
# usage (one unit per base and phase; the queue below starts them):
#   systemd-run --unit=tk1125-g4-r3-0 --property=Nice=19 --property=MemoryMax=7G --setenv=ENG=r3 --setenv=PHASE=0 bash /data/tk1125/code-g4/run_wick_g4.sh
#   ENG r3 = R0's gate cell, r2 = W10s10 (stored P5d: $IN/run-<ENG>-ph<PHASE>.npz); ENG r2base = the R2 base at phase 0 (stored P4/P5: $IN2/run-r2-r2base-ph0.npz), the blind check against P2
set -e
export CODE=${CODE:-/data/tk1125/code-g4}
export OUT=${OUT:-/data/tk1125/wick-g4}
export IN=${IN:-/data/tk1125/p5d-in/runs}
export IN2=${IN2:-/data/tk1125/g4-in}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=${NUMBA_CACHE_DIR:-/data/tk1125/numba-g4}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
cd $CODE
mkdir -p $OUT/runs $OUT/logs $NUMBA_CACHE_DIR
s=$(date +%s)
if [ "$ENG" = "r2base" ]; then SRC=$IN2/run-r2-r2base-ph$PHASE.npz; else SRC=$IN/run-$ENG-ph$PHASE.npz; fi
export G4_ENG=$ENG P5_TAG=ph$PHASE
$PY wick_g4_fillq.py run $SRC $OUT/runs ${NPROC:-2} > $OUT/logs/g4-$ENG-ph$PHASE.log 2>&1
echo "WALL g4 $ENG ph$PHASE $(( $(date +%s) - s )) s" | tee -a $OUT/logs/wall.txt
