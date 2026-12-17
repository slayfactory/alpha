#!/bin/bash
# TK-1125 wick-only v3 (rungs from the live burst) on srv: run (the 13 settings of wick_burst.py on 8 niced processes, the decoded-tape cache, the frozen windows copied from the v2 run), agg (the per-coin tables, the nulls); wall per stage printed.
# usage: STAGE=run|agg|all systemd-run --unit=tk1125-wb --property=Nice=19 --property=MemoryMax=40G bash run_wick_burst.sh
set -e
CODE=${CODE:-/data/tk1125/code-wb}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-burst}
V2KB=${V2KB:-/data/tk1125/wick-only-v2/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_burst.py run $ATTRS $EV $WATCH $OUT 8; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_burst.py agg $ATTRS $EV $WATCH $OUT $KB $V2KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
