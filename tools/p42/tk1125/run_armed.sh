#!/bin/bash
# TK-1125 pass 2 on srv: 4 niced shards of wick_armed.py (320 coin-days), then the reports, the reconciliation with pass 1 and the coin-hour count / ceiling.
#   systemd-run --unit tk1125-armed --collect -p MemoryMax=16G -p Nice=19 /data/tk1125/code2/run_armed.sh
cd /data/tk1125/code2
OUT=/data/tk1125/out-armed
PY=/data/tk592/venv/bin/python
rm -f $OUT/events-*.npz $OUT/meta-*.json $OUT/run-*.log
for i in 0 1 2 3; do $PY wick_armed.py run $OUT $i 4 3000 > $OUT/stdout-$i.log 2>&1 & done
wait
FEE_MK=1.4 FEE_TK=3.5 $PY wick_armed.py agg $OUT > $OUT/agg-1.log 2>&1
FEE_MK=2 FEE_TK=5.5 $PY wick_armed.py agg $OUT > $OUT/agg-2.log 2>&1
$PY recon.py /data/tk1125/out-nostop $OUT > $OUT/recon.log 2>&1
$PY ceiling.py hours $OUT > $OUT/hours.log 2>&1
FEE_MK=1.4 FEE_TK=3.5 $PY ceiling.py ceiling $OUT $OUT/hours.json > $OUT/ceiling.log 2>&1
echo finished > $OUT/DONE
