#!/bin/bash
# TK-1125 the ladder inside an armed episode on srv: the variant of every armed window under the levers base (stage vf), every setting over the same decoded tape (stage run, 8 niced shards by coin), the aggregation (stage agg); wall per stage printed.
# usage: STAGE=vf|run|agg|all systemd-run --unit=tk1125-ladder-ep --property=Nice=19 --property=MemoryMax=40G bash run_ladder_ep.sh
set -e
export PYTHONPATH=/data/tk1125/code-ladder
PY=/data/tk592/venv/bin/python
OUT=/data/tk1125/ladder-ep
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
BASE=/data/tk1125/levers/s2
REF=$OUT/ref-casebook-fills.csv
cd /data/tk1125/code-ladder
mkdir -p $OUT
ST=${STAGE:-all}
if [ "$ST" = "vf" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY ladder_ep.py vf $ATTRS $EV $WATCH $BASE $OUT/vf.npz; echo "WALL vf $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY ladder_ep.py run $ATTRS $EV $WATCH $OUT/vf.npz $OUT/s1; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY ladder_ep.py agg $ATTRS $EV $WATCH $OUT/s1 $OUT/rep $REF; echo "WALL agg $(( $(date +%s) - s )) s"; fi
