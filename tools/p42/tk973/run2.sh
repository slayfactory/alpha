#!/bin/bash
# TK-973 v2 events over the union of the point-in-time top-50 (rankpit.csv), NB10 first, 2 coins at a time; then grids + pool.
#   systemd-run --unit=tk973-ev2 --collect -p Nice=15 -p MemoryMax=24G bash run2.sh
cd /data/tk973
PY=/data/tk592/venv/bin/python
C=/data/tk973/code/tools/p42/tk973
mkdir -p ev2 grid2
{ awk -F, 'NR>1 && $2<=11 {print $3}' rankpit.csv | sort -u; awk -F, 'NR>1 && $2<=50 {print $3}' rankpit.csv | sort -u; } | awk '!s[$0]++' > ev2/list.txt
xargs -P 2 -I{} sh -c "[ -s ev2/{}.npz ] || $PY $C/tk973.py events {} /data/tk973/lv ev2 >> ev2/log 2>&1 || echo FAIL {} >> ev2/log" < ev2/list.txt
echo EVENTS-DONE >> ev2/log
ls ev2/*.npz | xargs -P 2 -I{} sh -c 'b=$(basename {} .npz); [ -s grid2/$b.csv ] || '"$PY $C/report.py"' grid {} grid2/$b.csv >> grid2/log 2>&1 || echo FAIL $b >> grid2/log'
$PY $C/summary.py pool ev2 rankpit.csv pool.csv >> grid2/log 2>&1 || echo FAIL pool >> grid2/log
echo POST-DONE >> grid2/log
