#!/bin/bash
# TK-1125 K1 (h6c on every armed window + the coin's own book decides the stand-aside) on srv: run on N niced processes (decoded-tape cache, the 5 713 stored windows + the 5 976 the base rule did not keep), agg (per-coin tables); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=3 [ONLY_SYMS=A,B OUT=...] systemd-run --unit=tk1125-k1 --property=Nice=19 --property=MemoryMax=40G bash run_wick_k1.sh
set -e
CODE=${CODE:-/data/tk1125/code-k1}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-k1}
H6KB=${H6KB:-/data/tk1125/wick-h6/kb}
CRITIC=${CRITIC:-/data/tk1125/critic-h6c}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
[ -f $OUT/skipped.npz ] || cp $CRITIC/skipped.npz $OUT/skipped.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_k1.py run $ATTRS $EV $WATCH $OUT ${NPROC:-3}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_k1.py agg $OUT $KB $H6KB $CRITIC; echo "WALL agg $(( $(date +%s) - s )) s"; fi
