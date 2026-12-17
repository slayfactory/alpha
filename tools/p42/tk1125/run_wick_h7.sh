#!/bin/bash
# TK-1125 H7 (size by the notional printed through the level) on srv: run (the v2 headline fills of v3-exit-return against the decoded tape, N niced processes), agg (the per-coin tables); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=3 systemd-run --unit=tk1125-h7 --property=Nice=19 --property=MemoryMax=40G bash run_wick_h7.sh
set -e
CODE=${CODE:-/data/tk1125/code-h67}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-h7}
V2KB=${V2KB:-/data/tk1125/wick-only-v3/kb}
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h7.py run $V2KB $OUT ${NPROC:-3}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h7.py agg $OUT $KB $V2KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
