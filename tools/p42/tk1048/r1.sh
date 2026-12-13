#!/bin/bash
# TK-1048 R1: the score table by 8 shards (one systemd unit per shard, Nice 10, MemoryMax 5G each; srv), optional --mask (gate G1). usage: r1.sh <name> [--mask]
#   then: (head -1 <name>_0.csv; for i in 0..7; do tail -n +2 <name>_$i.csv; done) > <name>48.csv   -> scores48.csv / mask48.csv (cmp = byte gate G1)
N=$1; shift
PY=/data/tk592/venv/bin/python
for i in 0 1 2 3 4 5 6 7; do
  systemd-run --unit=tk1048-$N-$i --collect -p MemoryMax=5G -p Nice=10 --property=WorkingDirectory=/data/tk1048/code sh -c "$PY -I /data/tk1048/code/score48.py /data/tk1048/out/${N}_$i.csv --shard $i/8 $* > /data/tk1048/out/${N}_$i.log 2>&1" > /dev/null 2>&1
done
