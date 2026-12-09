#!/usr/bin/env bash
# TK-976 pipeline on srv (unit tk-976-run, nice 15, ≤ 3 cores): waits for the funding download, then table → premium → pred → bars → events → report.
set -euo pipefail
cd /data/tk-976
PY=/data/tk592/venv/bin/python
C=/data/tk-976/code/tk976
while systemctl is-active -q tk-976-dlf; do sleep 30; done
echo "rest2 $(date -u +%T)"; TK976_REST=rest2 TK976_T0=1793491200000 TK976_T1=1796860800000 $PY $C/dl.py funding funding > rest2.log 2>&1
echo "table $(date -u +%T)"; $PY $C/stamp.py table funding table.npz > table.log 2>&1
$PY $C/stamp.py premlist table.npz premlist.tsv
echo "premium $(date -u +%T)"; $PY $C/dl.py premium funding premlist.tsv > prem.log 2>&1
echo "pred $(date -u +%T)"; $PY $C/stamp.py pred table.npz funding/premium pred.npz > pred.log 2>&1
echo "bars $(date -u +%T)"; $PY $C/stamp.py bars table.npz bars.npz > bars.log 2>&1
$PY $C/stamp.py coins table.npz pred.npz > coins.txt
echo "events $(wc -l < coins.txt) coins $(date -u +%T)"
mkdir -p ev
head -1 coins.txt | xargs -I{} $PY $C/stamp.py events table.npz pred.npz {} ev >> ev.log 2>&1
tail -n +2 coins.txt | xargs -P 3 -I{} $PY $C/stamp.py events table.npz pred.npz {} ev >> ev.log 2>&1
echo "report $(date -u +%T)"; $PY $C/report.py table.npz pred.npz ev bars.npz rep > rep.log 2>&1
echo "done $(date -u +%T)"; touch DONE
