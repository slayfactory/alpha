#!/bin/bash
# TK-1125 H9 (same-side stack cap on h6c: variants 130..134) on srv: run on N niced processes (decoded-tape cache, the frozen windows of v2), agg (the per-coin risk tables); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=4 [ONLY_SYMS=A,B OUT=...] systemd-run --unit=tk1125-h9 --property=Nice=19 --property=MemoryMax=40G bash run_wick_h9.sh
set -e
CODE=${CODE:-/data/tk1125/code-h9}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-h9}
H6KB=${H6KB:-/data/tk1125/wick-h6/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h9.py run $ATTRS $EV $WATCH $OUT ${NPROC:-4}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h9.py agg $OUT $KB $H6KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
