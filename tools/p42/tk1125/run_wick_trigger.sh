#!/bin/bash
# TK-1125 wick-only v3 (the entry trigger) on srv: run (the 19 settings of wick_trigger.py + the timing shuffle of the two head rows on 8 niced processes, reading the decoded-tape cache), agg (the per-coin tables); wall per stage printed.
# frozen.npz (the windows and the frozen variants) is copied from the v2 run, it does not depend on the trigger.
# usage: STAGE=run|agg|all CODE=/data/tk1125/code-wo3 OUT=/data/tk1125/wick-only-v3 systemd-run --unit=tk1125-wo3 --property=Nice=19 --property=MemoryMax=40G bash run_wick_trigger.sh
# env: N_DRAWS (default 1000), ONLY_SYMS=A,B (smoke), NO_NULL=1 (skip the timing shuffle)
set -e
CODE=${CODE:-/data/tk1125/code-wo3}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-only-v3}
V2=${V2:-/data/tk1125/wick-only-v2}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
KB=$OUT/kb
cd $CODE
mkdir -p $OUT $KB
[ -f $OUT/frozen.npz ] || cp $V2/frozen.npz $OUT/frozen.npz
ST=${STAGE:-all}
if [ "$ST" = "run" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_trigger.py run $ATTRS $EV $WATCH $OUT 8; echo "WALL run $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY wick_trigger.py agg $ATTRS $EV $WATCH $OUT $KB $V2/kb; echo "WALL agg $(( $(date +%s) - s )) s"; fi
