#!/bin/bash
# TK-1125 K2 + K3 (floor scale and entry mode switches on h6c: 9 cells, settings 150..158) on srv: run on N niced processes (decoded-tape cache, the frozen windows of v2), agg (switches, per-coin risk tables); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=4 [ONLY_SYMS=A,B OUT=... RUN_TAG=run] systemd-run --unit=tk1125-k23 --property=Nice=19 --property=MemoryMax=40G bash run_wick_k23.sh
set -e
CODE=${CODE:-/data/tk1125/code-k23}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-k23}
H6KB=${H6KB:-/data/tk1125/wick-h6/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_k23.py run $ATTRS $EV $WATCH $OUT ${NPROC:-4}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_k23_agg.py $OUT $KB $H6KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
