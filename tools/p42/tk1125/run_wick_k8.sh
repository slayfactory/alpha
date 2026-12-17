#!/bin/bash
# TK-1125 K8 / K4 / switch on h6c (variants 180..187) on srv: run on N niced processes (decoded-tape cache, the frozen windows of v2), agg (per-coin tables); wall per stage printed.
# K8_GUARD=1 (default) = one order per price; K8_GUARD=0 = h6c as it was (the reconcile run); agg takes the guard-off run dir as a 4th argument of `wick_k8.py agg` for the with / without table.
# usage: STAGE=run|agg|all NPROC=3 [ONLY_SYMS=A,B OUT=...] systemd-run --unit=tk1125-k8 --property=Nice=19 --property=MemoryMax=40G bash run_wick_k8.sh
set -e
CODE=${CODE:-/data/tk1125/code-k8}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-k8}
H6KB=${H6KB:-/data/tk1125/wick-h6/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_k8.py run $ATTRS $EV $WATCH $OUT ${NPROC:-3}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_k8.py agg $OUT $KB $H6KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
