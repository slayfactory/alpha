#!/bin/bash
# TK-1125 levers on srv: the watchlist table (stage watch), the windows of the selectors and levers (stage run, 8 niced shards by coin), the aggregation (stage agg); wall per stage printed.
# usage: STAGE=watch|run|agg|all systemd-run --unit=tk1125-levers --property=Nice=19 --property=MemoryMax=40G bash run_levers.sh
set -e
export PYTHONPATH=/data/tk1125/code-lev
PY=/data/tk592/venv/bin/python
OUT=/data/tk1125/levers
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
OLD=/data/tk1125/coin-fit/s2
cd /data/tk1125/code-lev
mkdir -p $OUT
ST=${STAGE:-all}
if [ "$ST" = "watch" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY levers.py watch $OUT/watch; echo "WALL watch $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY levers.py run $ATTRS $EV $OUT/watch/watch.npz $OUT/s2; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY levers.py agg $ATTRS $EV $OUT/watch/watch.npz $OUT/s2 $OUT/rep $OLD; echo "WALL agg $(( $(date +%s) - s )) s"; fi
