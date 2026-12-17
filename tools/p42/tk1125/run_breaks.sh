#!/bin/bash
# TK-1125 break signal at the return on srv: the base fills from the stored levers shards (stage fills), the tape features per fill (stage feat, one pool), the rules / walk-forward / controls (stage agg); wall per stage printed.
# usage: STAGE=fills|feat|agg|all NPROC=4 systemd-run --unit=tk1125-breaks --property=Nice=19 --property=MemoryMax=20G bash run_breaks.sh
set -e
export PYTHONPATH=/data/tk1125/code-brk
PY=/data/tk592/venv/bin/python
OUT=/data/tk1125/breaks
LEV=/data/tk1125/levers
cd /data/tk1125/code-brk
mkdir -p $OUT
ST=${STAGE:-all}
if [ "$ST" = "fills" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY breaks.py fills /data/tk1125/coin-fit/s1/attrs.npz /data/tk1125/setups/tape/events.npz $LEV/watch/watch.npz $LEV/s2,$LEV/s3 $OUT; echo "WALL fills $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "feat" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY breaks.py feat $OUT ${NPROC:-4}; echo "WALL feat $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "hold" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY breaks.py hold $OUT ${NPROC:-4}; echo "WALL hold $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "protect" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY breaks.py protect $OUT ${NPROC:-4}; echo "WALL protect $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY breaks.py agg $OUT; echo "WALL agg $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "spot" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY breaks.py spot $OUT; echo "WALL spot $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "report" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY breaks.py auc $OUT; $PY breaks.py report $OUT; echo "WALL report $(( $(date +%s) - s )) s"; fi
