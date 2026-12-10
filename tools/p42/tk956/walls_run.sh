#!/bin/bash
# TK-956 pass 2 runner (after the 21:38 UTC 07.12 OOM kill of tk956-walls on a heavy coin-day, BTWUSDT 2026-10-21):
#   pass A — 2 workers, address space ≤ 9 GiB each, follows pass 1; a coin-day over the cap → an «err» line, left for pass B;
#   pass B — 1 worker, ≤ 22 GiB, the coin-days pass A left (walls.py re-runs every err day; done days are skipped).
#   systemd-run --unit tk956-walls -p MemoryMax=24G -p CPUQuota=150% -p Nice=15 bash /data/tk956/code/tk956/walls_run.sh
P=/data/tk943/venv/bin/python
C=/data/tk956/code/tk956
$P $C/walls.py /data/tk956/store /data/tk956/walls 2 --follow tk956-ext --mem-gb 9 >> /data/tk956/walls.log 2>&1
echo "pass B $(date -u +%FT%TZ)" >> /data/tk956/walls.log
$P $C/walls.py /data/tk956/store /data/tk956/walls 1 --mem-gb 22 >> /data/tk956/walls.log 2>&1
echo "walls_run done $(date -u +%FT%TZ)" >> /data/tk956/walls.log
