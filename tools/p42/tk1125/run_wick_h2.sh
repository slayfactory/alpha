#!/bin/bash
# TK-1125 H2 (sell first, buy behind a phase guard) on srv: run (the 5 settings of wick_h2.py on N niced processes, the decoded-tape cache, the frozen windows copied from the v2 run), agg (the per-coin tables); wall per stage printed.
# usage: STAGE=run|agg|all NPROC=3 systemd-run --unit=tk1125-h2 --property=Nice=19 --property=MemoryMax=40G bash run_wick_h2.sh
set -e
CODE=${CODE:-/data/tk1125/code-h2}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-h2}
V2KB=${V2KB:-/data/tk1125/wick-only-v2/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h2.py run $ATTRS $EV $WATCH $OUT ${NPROC:-3}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h2.py agg $ATTRS $EV $WATCH $OUT $KB $V2KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
