#!/bin/bash
# R7 (critic F2): month B context for EVERY coin the main selector arms in B (no ONLY filter), same exporter as the base month.
set -e
cd /data/tk1125/code-r7
export OMP_NUM_THREADS=3 OPENBLAS_NUM_THREADS=3 NUMBA_NUM_THREADS=3
export R7_MS0=1789344000000 R7_MS1=1791936000000 PYTHONPATH=/data/tk1125/code-r7
unset ONLY
rm -rf /data/tk1125/r7-month-b/ctx-all.tmp
s=$(date +%s)
/data/tk592/venv/bin/python wick_entry_export.py ctx /data/tk1125/coin-fit/s1/attrs.npz /data/tk1125/setups/tape/events.npz /data/tk1125/levers/watch/watch.npz /data/tk1125/wick-k1 /data/tk1125/r7-month-b/ctx-all.tmp
echo "WALL export $(( $(date +%s) - s )) s"
