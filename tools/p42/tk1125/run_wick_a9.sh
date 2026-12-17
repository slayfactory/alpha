#!/bin/bash
# TK-1125 A9 (order flow of h6c and the re-peg step: cells = steps, settings 160..) on srv: run on N niced processes over the windows of the month 14.10-13.11 (decoded-tape cache, the frozen windows of v2); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=4 [A9_SET=diag|final ONLY_SYMS=A,B OUT=... RUN_TAG=run] systemd-run --unit=tk1125-a9 --property=Nice=19 --property=MemoryMax=40G bash run_wick_a9.sh
set -e
CODE=${CODE:-/data/tk1125/code-a9}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-a9}
H6KB=${H6KB:-/data/tk1125/wick-h6/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_a9.py run $ATTRS $EV $WATCH $OUT ${NPROC:-4}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_a9_agg.py $OUT $KB $H6KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
