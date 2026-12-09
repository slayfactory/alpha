#!/bin/bash
# TK-977 step 1: one batch (prereg kb/task/TK-977/prereg.md). Run under systemd-run (MemoryMax 24G, CPUQuota ≤ 300 %).
set -euo pipefail
PY=/data/tk943/venv/bin/python
C=/data/tk977/code/tk977
W=/data/tk956/walls
MD=/data/tk956/model
ST=/box/alpha/tk956/store
O=/data/tk977/out
mkdir -p $O
cd $C
echo "$(date -u +%FT%T) eps"; [ -d $O/eps ] || $PY run.py eps $W /data/tk956/jobs3000.csv $O
echo "$(date -u +%FT%T) gate"; $PY run.py gate $MD | tee $O/gate.log; grep -q "GATE PASS" $O/gate.log
echo "$(date -u +%FT%T) score"; [ -f $O/s/summ.npz ] || $PY run.py score $W $MD $O 3
echo "$(date -u +%FT%T) theta"; $PY run.py theta $MD $O
echo "$(date -u +%FT%T) fill A"; $PY run.py fill $ST $W $MD $O 3 7
echo "$(date -u +%FT%T) fill B"; $PY run.py fill $ST $W $MD $O 1 22
echo "$(date -u +%FT%T) read"; $PY read.py $O > $O/read.log
echo "$(date -u +%FT%T) step 1 batch done"
