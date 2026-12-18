#!/bin/bash
# TK-1125 round-2 P5: R5's stack stop cells (ctrl-live, the stack stop 2 % of the capital, stop 2 % + take 2 %) on the fills of ONE base cell at ONE grid phase, month 14.10-13.11.2026, on srv.
# usage: ENGINE=r2|r3 CELL='10:p15:a0.33@0' PHASE=0|250|500|750 TAG=name NPROC=1 CAPS=<csv> OUT=/data/tk1125/wick-p5 systemd-run --unit=tk1125-p5-<tag> --property=Nice=19 --property=MemoryMax=40G --setenv=... bash run_wick_p5.sh
set -e
CODE=${CODE:-/data/tk1125/code-p4p5}
export PYTHONPATH=$CODE
export NUMBA_CACHE_DIR=/data/tk1125/numba-p4p5-p5-${ENGINE}
export TAPE_CACHE=${TAPE_CACHE:-/data/tk1125/levers/tape-cache}
PY=/data/tk592/venv/bin/python
OUT=${OUT:-/data/tk1125/wick-p5}
SRC=${SRC:-/data/tk1125/wick-k1}
ATTRS=/data/tk1125/coin-fit/s1/attrs.npz
EV=/data/tk1125/setups/tape/events.npz
WATCH=/data/tk1125/levers/watch/watch.npz
cd $CODE
mkdir -p $OUT/logs $NUMBA_CACHE_DIR
s=$(date +%s)
export P5_ENGINE=$ENGINE P5_CELL=$CELL P5_PHASE=$PHASE P5_TAG=${TAG:-ph$PHASE} P5_CAPS=${CAPS:-} P5_ONLY=${ONLY:-} P5_STACK=${STACK:-ctrl-live,stk-stopcap2,tog-stopcap2+takepx2}
$PY wick_p5.py run $ATTRS $EV $WATCH $SRC $OUT ${NPROC:-1} > $OUT/logs/p5-$ENGINE-${TAG:-ph$PHASE}.log 2>&1
echo "WALL p5 $ENGINE ${TAG:-ph$PHASE} $(( $(date +%s) - s )) s" | tee -a $OUT/logs/wall.txt
