#!/bin/bash
# TK-1125 pass 5 on srv (the commands as run on 17.12.2026): the draw (bars scan on 8 processes), 8 niced shards (one systemd unit each, one shard per core), the reports for two fee sets.
#   code: /data/tk1125/code5 (a copy of tools/p42/tk1125/*.py + bars42.py + ev_tape.py); out: /data/tk1125/out-p5; reads the stored pass-4 events /data/tk1125/out-p4
cd /data/tk1125/code5
OUT=/data/tk1125/out-p5
PY=/data/tk592/venv/bin/python
nice -n 19 $PY pass5.py draw $OUT > $OUT/draw.log 2>&1
for i in $(seq 0 7); do
  systemd-run --unit tk1125-p5-s$i --collect -p MemoryMax=7G -p Nice=19 -p WorkingDirectory=/data/tk1125/code5 \
    bash -c "$PY pass5.py run $OUT $i 8 5400 > $OUT/stdout-$i.log 2>&1; echo \$? > $OUT/EXIT-$i"
done
# when all 8 EXIT-<i> files hold 0:
FEE_MK=1.4 FEE_TK=3.5 nice -n 19 $PY pass5.py agg $OUT > $OUT/agg-1.log 2>&1
FEE_MK=2 FEE_TK=5.5 nice -n 19 $PY pass5.py agg $OUT > $OUT/agg-2.log 2>&1
