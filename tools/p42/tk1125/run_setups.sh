#!/bin/bash
# TK-1125 Step 0 on srv: the three stages of setups.py (candidates from the 1-min bars, the tape around the primary events, the catalogue + examples + pictures); niced, 8 workers; wall per stage printed.
# usage: systemd-run --unit=tk1125-setups --property=Nice=19 --property=MemoryMax=40G bash run_setups.sh
set -e
export PYTHONPATH=/data/tk1125/code-setups
PY=/data/tk592/venv/bin/python
OUT=/data/tk1125/setups
cd /data/tk1125/code-setups
s=$(date +%s); $PY setups.py bars $OUT; echo "WALL bars $(( $(date +%s) - s )) s"
s=$(date +%s); $PY setups.py tape $OUT/candidates.npz $OUT/tape; echo "WALL tape $(( $(date +%s) - s )) s"
s=$(date +%s); $PY setups.py agg $OUT/tape/events.npz $OUT/grid.md $OUT/rep; echo "WALL agg $(( $(date +%s) - s )) s"
