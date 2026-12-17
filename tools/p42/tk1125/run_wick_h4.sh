#!/bin/bash
# TK-1125 H4 (virtual entry that waits for a stall) on srv: run (the paired tape pass over the 830 v2 headline fills), agg (the per-coin tables); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=3 systemd-run --unit=tk1125-h4 --property=Nice=19 --property=MemoryMax=40G bash run_wick_h4.sh
set -e
CODE=${CODE:-/data/tk1125/code-h45}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-h4}
V3KB=${V3KB:-/data/tk1125/wick-only-v3/kb}
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h4.py run $V3KB $OUT ${NPROC:-3}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h4_agg.py $V3KB $OUT $KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
