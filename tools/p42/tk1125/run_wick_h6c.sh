#!/bin/bash
# TK-1125 H6c (leg-speed depth, no floor = setting 14; H6C_MODE=own re-runs setting 13 for the reconcile) on srv: run on N niced processes (decoded-tape cache, the frozen windows of v2), agg (the per-coin tables); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=6 [H6C_MODE=own ONLY_SYMS=A,B OUT=...] systemd-run --unit=tk1125-h6c --property=Nice=19 --property=MemoryMax=40G bash run_wick_h6c.sh
set -e
CODE=${CODE:-/data/tk1125/code-h6c}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-h6c}
V2KB=${V2KB:-/data/tk1125/wick-only-v3/kb}
BURSTKB=${BURSTKB:-/data/tk1125/wick-burst/kb}
H6KB=${H6KB:-/data/tk1125/wick-h6/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h6c.py run $ATTRS $EV $WATCH $OUT ${NPROC:-6}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h6c.py agg $OUT $KB $V2KB $BURSTKB $H6KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
