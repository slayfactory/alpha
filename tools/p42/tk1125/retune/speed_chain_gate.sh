#!/bin/bash
# TK-1125 engine speed-up gate chain for bin-3 under ONE hold of the engine lock
cd /data/tk1125/engine-speed
exec 9>>/data/p42-engine.lock
flock 9
echo "lock taken $(date +%T)"
ONLY=$(cat /data/tk1125/retune-v3/ctx/one/2026-1*/windows.tsv | cut -f2 | grep USDT | sort -u | awk "NR%12==1" | paste -sd,)
echo "only: $ONLY"
PERF=1 bash speed_nl.sh new3_100 /data/tk1125/engine-speed/bin-3 s100.tsv
PERF=1 bash speed_nl.sh new3_300 /data/tk1125/engine-speed/bin-3 s300.tsv
THREADS=1 ONLY=$ONLY bash speed_nl.sh k_1t_only /data/tk1125/engine-speed/bin-k s300.tsv
THREADS=1 ONLY=$ONLY bash speed_nl.sh n3_1t_only /data/tk1125/engine-speed/bin-3 s300.tsv
THREADS=8 ONLY=$ONLY bash speed_nl.sh n3_8t_only /data/tk1125/engine-speed/bin-3 s300.tsv
echo "chain2 done $(date +%T)"
