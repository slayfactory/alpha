#!/bin/bash
# TK-1125 H8 (the working pieces stacked: H1 block + H2 first-buy guard + H4 stall entry + H6 depth) on srv: run (the kernel rows of wick_h8.py, N niced processes, the decoded-tape cache, the frozen windows of the v2 run), agg (per-coin tables).
# usage: STAGE=run|agg|all NPROC=8 systemd-run --unit=tk1125-h8 --property=Nice=10 --property=MemoryMax=40G bash run_wick_h8.sh      (ONLY_SYMS=QUSDT,AINUSDT for a smoke; H8_VARS=0,1,... = kernel rows)
set -e
CODE=${CODE:-/data/tk1125/code-h8}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-h8}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
WOD=${WOD:-/data/tk1125/wick-only-v2}
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h8.py run $ATTRS $EV $WATCH $WOD $OUT ${NPROC:-8}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h8.py agg $OUT $KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
