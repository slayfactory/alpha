#!/bin/bash
# TK-1125 pass 3 on srv: the draw of ~1 000 un-picked in-state coin-days, 8 niced shards of the pass-2 fill / exit code, the reports for the two fee sets, the reconciliation with the stored pass-2 events.
#   one unit per shard (MemoryMax 7G, Nice 19):  systemd-run --unit tk1125-unp-s<i> --collect -p MemoryMax=7G -p Nice=19 -p WorkingDirectory=/data/tk1125/code3 bash -c "... run <out> <i> 8 3000"
cd /data/tk1125/code3
OUT=/data/tk1125/out-unp
PY=/data/tk592/venv/bin/python
nice -n 19 $PY unpicked.py draw $OUT 1000 1127 > $OUT/draw.log 2>&1
for i in 0 1 2 3 4 5 6 7; do nice -n 19 $PY unpicked.py run $OUT $i 8 3000 > $OUT/stdout-$i.log 2>&1 & done
wait
FEE_MK=1.4 FEE_TK=3.5 nice -n 19 $PY unpicked.py agg $OUT /data/tk1125/out-armed > $OUT/agg-1.log 2>&1
FEE_MK=2 FEE_TK=5.5 nice -n 19 $PY unpicked.py agg $OUT /data/tk1125/out-armed > $OUT/agg-2.log 2>&1
nice -n 19 $PY unpicked.py recon /data/tk1125/out-unp-recon /data/tk1125/out-armed > /data/tk1125/out-unp-recon/recon.log 2>&1
echo finished > $OUT/DONE
