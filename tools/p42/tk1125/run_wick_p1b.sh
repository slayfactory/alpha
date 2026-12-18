#!/bin/bash
# TK-1125 P1b (leg window + floor sweep, ids 400..414) on srv: run on N niced processes (decoded-tape cache; every armed window = K1's union of frozen.npz + skipped.npz), agg (per-coin tables); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=2 [ONLY_SYMS=A,B P1B_WHOLE=1 OUT=... BAND=<noise-band.csv>] systemd-run --unit=tk1125-p1b --property=Nice=19 --property=MemoryMax=20G bash run_wick_p1b.sh
set -e
CODE=${CODE:-/data/tk1125/code-p1b}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-p1b}
K1=${K1:-/data/tk1125/wick-k1}                       # frozen.npz + skipped.npz (the windows), run.npz (the fill-by-fill reconcile of variant 14)
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_p1b.py run $ATTRS $EV $WATCH $K1 $OUT ${NPROC:-2}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_p1b_agg.py $OUT $KB $K1/run.npz ${BAND:--}; echo "WALL agg $(( $(date +%s) - s )) s"; fi
