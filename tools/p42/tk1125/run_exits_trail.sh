#!/bin/bash
# TK-1125 trailing stops and exits at the live Kalman centre on srv: one replay pass over the tape of the 8 533 stored fills (stage replay, one pool), the options / walk-forward / tables (stage agg); wall per stage printed.
# usage: STAGE=replay|agg|percoin|all NPROC=4 systemd-run --unit=tk1125-exits-trail --property=Nice=19 --property=MemoryMax=20G bash run_exits_trail.sh
set -e
export PYTHONPATH=/data/tk1125/code-exit
PY=/data/tk592/venv/bin/python
OUT=/data/tk1125/exits-trail
KB=$OUT/kb
cd /data/tk1125/code-exit
mkdir -p $OUT $KB
ST=${STAGE:-all}
if [ "$ST" = "replay" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY exits_trail.py replay $OUT ${NPROC:-4} ${ONLY:+$ONLY}; echo "WALL replay $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "agg" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY exits_trail.py agg $OUT $KB; echo "WALL agg $(( $(date +%s) - s )) s"; fi
if [ "$ST" = "percoin" ] || [ "$ST" = "all" ]; then s=$(date +%s); $PY exits_trail.py percoin $OUT $KB; echo "WALL percoin $(( $(date +%s) - s )) s"; fi
