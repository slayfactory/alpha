#!/bin/bash
# TK-1125 levers, the FIX pass (turbo-critic L4 item 9): the decoded-tape cache (stage cache), the own-sigma depths (stage kal), the item-9 runs over the same windows (stage run2, 8 niced shards), the aggregation (stage agg2).
# usage: STAGE=cache|kal|run2|agg2|all systemd-run --unit=tk1125-lev2 --property=Nice=19 --property=MemoryMax=40G bash run_levers2.sh
set -e
export PYTHONPATH=/data/tk1125/code-lev3
PY=/data/tk592/venv/bin/python
OUT=/data/tk1125/levers
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
OLD=/data/tk1125/coin-fit/s2
cd /data/tk1125/code-lev3
ST=${STAGE:-all}
if [ "$ST" = "cache" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY levers.py tape_cache $ATTRS $EV $OUT/watch/watch.npz $OUT/tape-cache; echo "WALL cache $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "kal" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY levers.py attrs_kal $ATTRS $OUT/attrs-kal.npz; echo "WALL kal $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "run2" ] || [ "$ST" = "all" ]; then s=$(date +%s); RUNS_FROM=v2 ATTRS_KAL=$OUT/attrs-kal.npz TAPE_CACHE=$OUT/tape-cache $PY levers.py run $ATTRS $EV $OUT/watch/watch.npz $OUT/s5; echo "WALL run2 $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg2" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY levers.py agg $ATTRS $EV $OUT/watch/watch.npz $OUT/s2,$OUT/s3,$OUT/s4,$OUT/s5 $OUT/rep2 $OLD; echo "WALL agg2 $(( $(date +%s) - s )) s"; fi
