#!/usr/bin/env bash
set -eu
cd /data/tk-976
C=/data/tk-976/code-fill/tk976
PY=/data/tk592/venv/bin/python
head -1 coins_lat.txt | xargs -I{} $PY $C/stamp.py fill table.npz pred.npz {} fill > fill.log 2>&1
tail -n +2 coins_lat.txt | xargs -P 3 -I{} $PY $C/stamp.py fill table.npz pred.npz {} fill >> fill.log 2>&1
touch fill.DONE
