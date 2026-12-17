#!/bin/bash
# TK-1125 N1 guards (variants 200..225) on srv: run on N niced processes (decoded-tape cache, the frozen windows of v2), agg (per-coin tables); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=3 [ONLY_SYMS=A,B OUT=...] systemd-run --unit=tk1125-n1 --property=Nice=19 --property=MemoryMax=40G bash run_wick_k8.sh
set -e
CODE=${CODE:-/data/tk1125/code-n1}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-n1}
REF=${REF:-/data/tk1125/ref-n1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_n1.py run $ATTRS $EV $WATCH $OUT ${NPROC:-3}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_n1.py agg $OUT $KB $REF; echo "WALL agg $(( $(date +%s) - s )) s"; fi
