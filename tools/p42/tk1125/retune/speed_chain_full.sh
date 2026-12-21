#!/bin/bash
# TK-1125 engine speed-up: one hold of the engine lock: single-thread runs of bin-1 / bin-2 on the 12-coin set (clean per-change CPU), then the full 2 991-cell pass with bin-3 (stage label edge = run K header)
cd /data/tk1125/engine-speed
exec 9>>/data/p42-engine.lock
flock 9
echo "lock taken $(date +%T)"
ONLY=$(cat /data/tk1125/retune-v3/ctx/one/2026-1*/windows.tsv | cut -f2 | grep USDT | sort -u | awk "NR%12==1" | paste -sd,)
THREADS=1 ONLY=$ONLY bash speed_nl.sh n1_1t_only /data/tk1125/engine-speed/bin-1 s300.tsv
THREADS=1 ONLY=$ONLY bash speed_nl.sh n2_1t_only /data/tk1125/engine-speed/bin-2 s300.tsv
STAGE=edge PERF=1 bash speed_nl.sh full3 /data/tk1125/engine-speed/bin-3 /data/tk1125/retune-k/cells-k.tsv
echo "chain3 done $(date +%T)"
