#!/bin/bash
# TK-1125 wick-only v3 lever 1 (exit decided by the return reaction) on srv: stage run (the 11 rows x rule a + 5 reaction rules on the same fills, 8 niced processes, the decoded-tape cache), stage agg (per-coin tables, null, last two months).
# CODE=/data/tk1125/code-wo3  V2=/data/tk1125/wick-only-v2 (frozen.npz, stats/, the v2 outputs)  OUT=/data/tk1125/wick-only-v3  V2KB=<v2 kb dir with fills.csv.gz>
# usage: STAGE=run|agg|all systemd-run --unit=tk1125-v3 --property=Nice=19 --property=MemoryMax=40G bash run_wick_v3.sh
set -e
CODE=${CODE:-/data/tk1125/code-wo3}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
V2=${V2:-/data/tk1125/wick-only-v2}
OUT=${OUT:-/data/tk1125/wick-only-v3}
V2KB=${V2KB:-$V2/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_v3.py run $ATTRS $EV $WATCH $V2 $OUT 8; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_v3.py agg $ATTRS $EV $WATCH $OUT $KB $V2KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
