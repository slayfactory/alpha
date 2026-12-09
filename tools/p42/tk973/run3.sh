#!/bin/bash
# TK-973 v3 (prereg chron PS-1315): waits for the 2025 downloads, then events of BTC + 4 majors on both years, the follow lines, readout.
#   systemd-run --unit=tk973-v3 --collect -p Nice=15 -p MemoryMax=24G bash run3.sh
cd /data/tk973
PY=/data/tk592/venv/bin/python
C=/data/tk973/code/tools/p42/tk973
while systemctl list-units --type=service --state=running | grep -q tk973-dl-; do sleep 30; done
mkdir -p ev3
export TK973_TICK0=2025-01-01 TK973_DEFS=H72p12,H72,L30 TK973_RANK=/nonexistent
echo BTCUSDT ETHUSDT SOLUSDT BNBUSDT HYPEUSDT | tr " " "\n" | xargs -P 3 -I{} sh -c "[ -s ev3/{}.npz ] || $PY $C/tk973.py events {} /data/tk973/lv ev3 >> ev3/log 2>&1 || echo FAIL {} >> ev3/log"
echo ETHUSDT SOLUSDT BNBUSDT HYPEUSDT | tr " " "\n" | xargs -P 2 -I{} sh -c "$PY $C/tk973.py follow {} ev3/BTCUSDT.npz ev3 >> ev3/log 2>&1 || echo FAIL follow {} >> ev3/log"
$PY $C/a5.py ev3 v3.md >> ev3/log 2>&1 || echo FAIL a5 >> ev3/log
echo V3-DONE >> ev3/log
