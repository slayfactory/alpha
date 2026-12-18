#!/bin/bash
# TK-1125 E1 (composed base + exit grid + gate features + latency, one pass over the month's armed windows) on srv.
# usage: [E1_LAT=4] [E1_NO_RECON=1] [E1_ONLY=A,B] OUT=/data/tk1125/wick-e1 NPROC=7 systemd-run --unit=tk1125-e1 --property=Nice=19 --property=MemoryMax=40G bash run_wick_e1.sh
set -e
CODE=${CODE:-/data/tk1125/code-e1}
export PYTHONPATH=$CODE
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-e1}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT
s=$(date +%s); $PY wick_e1.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-7}; echo "WALL run $(( $(date +%s) - s )) s"
