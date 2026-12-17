#!/bin/bash
# TK-1125 H2b (H2 with the per-coin, in-the-moment switch on the buy guard) on srv: run (3 settings of wick_h2b.py: v2, H2 as the reconcile rows, H2b; N niced processes, the decoded-tape cache, the frozen windows copied from the v2 run), agg (the per-coin tables).
# usage: STAGE=run|agg|all NPROC=3 systemd-run --unit=tk1125-h2b --property=Nice=19 --property=MemoryMax=40G bash run_wick_h2b.sh      (ONLY_SYMS=QUSDT,AINUSDT for a smoke)
set -e
CODE=${CODE:-/data/tk1125/code-h2b}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-h2b}
H2KB=${H2KB:-/data/tk1125/wick-h2/kb}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp /data/tk1125/wick-only-v2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h2b.py run $ATTRS $EV $WATCH $OUT ${NPROC:-3}; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_h2b.py agg $ATTRS $EV $WATCH $OUT $KB $H2KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
