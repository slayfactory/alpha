#!/bin/bash
# TK-1125 pass 4 on srv (the commands as run on 17.12.2026): the draw (bars scan on 8 processes), the reconciliation with the stored pass-3 events, 16 niced shards (one systemd unit each), the reports for two fee sets.
#   code: /data/tk1125/code4 (a copy of tools/p42/tk1125/*.py + bars42.py + ev_tape.py); out: /data/tk1125/out-p4 (events about 1 GB), /data/tk1125/out-p4-recon
cd /data/tk1125/code4
OUT=/data/tk1125/out-p4
PY=/data/tk592/venv/bin/python
nice -n 19 $PY pass4.py draw $OUT > $OUT/draw.log 2>&1
nice -n 19 $PY pass4.py recon /data/tk1125/out-p4-recon > /data/tk1125/out-p4-recon/recon.log 2>&1
for i in $(seq 0 15); do
  systemd-run --unit tk1125-p4-s$i --collect -p MemoryMax=6G -p Nice=19 -p WorkingDirectory=/data/tk1125/code4 \
    bash -c "$PY pass4.py run $OUT $i 16 5400 > $OUT/stdout-$i.log 2>&1; echo \$? > $OUT/EXIT-$i"
done
# when all 16 EXIT-<i> files hold 0:
FEE_MK=1.4 FEE_TK=3.5 nice -n 19 $PY pass4.py agg $OUT > $OUT/agg-1.log 2>&1
FEE_MK=2 FEE_TK=5.5 nice -n 19 $PY pass4.py agg $OUT > $OUT/agg-2.log 2>&1
