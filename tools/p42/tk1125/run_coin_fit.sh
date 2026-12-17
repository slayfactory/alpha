#!/bin/bash
# TK-1125 per-coin walk-forward fit on srv: stage 1 (the attributes of every burst), stage 2 (the windows, 8 niced shards by coin), the aggregation; wall per stage printed.
# usage: systemd-run --unit=tk1125-coin-fit --property=Nice=19 --property=MemoryMax=40G bash run_coin_fit.sh
set -e
export PYTHONPATH=/data/tk1125/code-fit
PY=/data/tk592/venv/bin/python
OUT=/data/tk1125/coin-fit
cd /data/tk1125/code-fit
if [ "$STAGE" != "2" ]; then s=$(date +%s); $PY coin_fit.py bursts /data/tk1125/setups/tape/events.npz $OUT/s1; echo "WALL bursts $(( $(date +%s) - s )) s"; fi
if [ "$STAGE" != "1" ]; then
s=$(date +%s); $PY coin_fit.py run $OUT/s1/attrs.npz $OUT/s2; echo "WALL run $(( $(date +%s) - s )) s"
s=$(date +%s); $PY coin_fit.py agg $OUT/s1/attrs.npz $OUT/s2 $OUT/rep; echo "WALL agg $(( $(date +%s) - s )) s"
fi
