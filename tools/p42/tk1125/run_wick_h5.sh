#!/bin/bash
# TK-1125 H5 (only a wick may fill: rung levels on a fast centre; virtual limit gated by the last second's move) on srv: run (kernel: control / fast3 / fast10 on every frozen window), runq (the paired jump-gate pass over the
# v2 headline fills), agg (per-coin tables); wall per stage printed.
# usage: STAGE=run|runq|agg|all NPROC=3 systemd-run --unit=tk1125-h5 --property=Nice=19 --property=MemoryMax=40G bash run_wick_h5.sh
set -e
CODE=${CODE:-/data/tk1125/code-h45}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-h5}
V3KB=${V3KB:-/data/tk1125/wick-only-v3/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h5.py run $ATTRS $EV $WATCH $OUT ${NPROC:-3}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "runq" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h5q.py run $V3KB $OUT ${NPROC:-3}; echo "WALL runq $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h5_agg.py $ATTRS $EV $WATCH $V3KB $OUT $KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
