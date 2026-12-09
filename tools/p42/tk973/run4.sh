#!/bin/bash
# TK-973 v4 (prereg chron PS-1322): after the 2025 downloads of the 8 majors — H72p12 events, stop-limit delay rows, readout a7.
#   systemd-run --unit=tk973-v4 --collect -p Nice=15 -p MemoryMax=24G bash run4.sh      (≤ 2 processes: srv is shared)
cd /data/tk973
PY=/data/tk592/venv/bin/python
C=/data/tk973/code/tools/p42/tk973
MAJ="XRPUSDT DOGEUSDT AVAXUSDT ADAUSDT LINKUSDT LTCUSDT BCHUSDT DOTUSDT"
while systemctl list-units --type=service --state=running | grep -q tk973-dl4-; do sleep 30; done
mkdir -p ev4
export TK973_TICK0=2025-01-01 TK973_DEFS=H72p12 TK973_RANK=/nonexistent
echo $MAJ | tr " " "\n" | xargs -P 2 -I{} sh -c "[ -s ev4/{}.npz ] || $PY $C/tk973.py events {} /data/tk973/lv ev4 >> ev4/log 2>&1 || echo FAIL events {} >> ev4/log"
echo $MAJ | tr " " "\n" | xargs -P 2 -I{} sh -c "$PY $C/tk973.py sl {} ev4/{}.npz ev4 >> ev4/log 2>&1 || echo FAIL sl {} >> ev4/log"
$PY $C/a7.py ev4 v4.md > /dev/null 2>> ev4/log || echo FAIL a7 >> ev4/log
echo V4-DONE >> ev4/log
