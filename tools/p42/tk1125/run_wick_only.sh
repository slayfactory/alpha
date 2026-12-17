#!/bin/bash
# TK-1125 wick-only ladder on srv: stage stats (pooled depth / range quantiles over the bursts, no money), frozen (the armed windows + the frozen variant + the stored base fills, from the levers shards s2),
# run (the settings of wick_only.py on 8 niced processes, reading the decoded-tape cache), agg (the per-coin tables); wall per stage printed.
# v2 (live target, reasoned time-out): CODE=/data/tk1125/code-wo2 OUT=/data/tk1125/wick-only-v2 (frozen.npz and stats/ copied from the v1 OUT, they do not depend on the exit rule); agg reads V1=<v1 kb dir> for the v1 columns.
# usage: STAGE=stats|frozen|run|agg|all systemd-run --unit=tk1125-wo --property=Nice=19 --property=MemoryMax=40G bash run_wick_only.sh
set -e
CODE=${CODE:-/data/tk1125/code-wo}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-only}
V1=${V1:-}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
S2=/data/tk1125/levers/s2
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
ST=${STAGE:-all}
if [ "$ST" = "stats" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_only.py stats $ATTRS $EV $WATCH $OUT/stats 8; echo "WALL stats $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "frozen" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_only.py frozen $ATTRS $EV $WATCH $S2 $OUT; echo "WALL frozen $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_only.py run $ATTRS $EV $WATCH $OUT 8; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_only.py agg $ATTRS $EV $WATCH $OUT $KB $V1; echo "WALL agg $(( $(date +%s) - s )) s"; fi
