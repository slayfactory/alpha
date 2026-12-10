#!/bin/bash
# TK-979 4-ms read (handoff 5): one read per entry variant of out2; headline k = 2 (taker 4 ms, owner В-162). Limits (3, 4): market-exit bias only (critic review 5 W3).
set -u
cd /data/tk979/code/tools/p42/tk979
PY=/data/tk592/venv/bin/python
for k in 2 1 0 3 4; do
  kb=$k; [ $k = 3 ] && kb=2; [ $k = 4 ] && kb=0   # limits: the same-latency taker file, entry bias zeroed in read.py (review 5 W3)
  adj=/data/tk979/fills4-adj-e$kb.json; [ -f $adj ] || adj=""
  echo "$(date -u +%T) read e$k adj=${adj:-none}"
  TK979_ENT=$k TK979_BYSRC=/data/tk979/fills4-bysrc.npz $PY read.py /data/tk979/out2 /data/tk979/read-e$k.md 12500 /data/tk979/tk977-cd.txt /data/tk979/wall100.txt "$adj" /data/tk979/calib2.json > /data/tk979/read-e$k.log 2>&1 || echo "FAIL read e$k"
  TK979_ENT=$k $PY path.py /data/tk979/out2 /data/tk979/path-e$k.md 12500 /data/tk979/tk977-cd.txt > /data/tk979/path-e$k.log 2>&1 || echo "FAIL path e$k"
done
$PY lat.py /data/tk979/out2 /data/tk979/lat.md /data/tk979/tk977-cd.txt /data/tk979/fills4-bysrc.npz > /data/tk979/lat.log 2>&1 || echo "FAIL lat"
echo "$(date -u +%T) READ ALLDONE"
