#!/bin/bash
# TK-1125 E2 (the second exit list on the E1 composed base, one pass over the month armed windows) on srv.
# usage: [E2_LAT=4] [E2_ONLY=A,B] [E1_RUN=/data/tk1125/wick-e1/run.npz] OUT=/data/tk1125/wick-e2 NPROC=4 systemd-run --unit=tk1125-e2 --property=Nice=19 --property=MemoryMax=40G bash run_wick_e2.sh
set -e
CODE=${CODE:-/data/tk1125/code-e2}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-e2}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT
s=$(date +%s); $PY wick_e2.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-4}; echo "WALL run $(( $(date +%s) - s )) s"
