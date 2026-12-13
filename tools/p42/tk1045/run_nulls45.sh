#!/bin/bash
# TK-1045: the null batches one after another (engine into /dev/shm scratch, compaction to /data/tk1045/out/nulls/res_<batch>.json, scratch removed).
#   systemd-run --unit=tk1045-nullrun --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1045/code/run_nulls45.sh <batch>...
BIN=/data/tk999/bin/alpha-tk999.65dcbf12
N=/data/tk1045/out/nulls
export PYTHONPATH=/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3
for b in "$@"; do
  [ -s $N/res_$b.json ] && continue
  R=/dev/shm/tk1045/$b; mkdir -p $R
  EMPTY="" THREADS=8 bash /data/tk1045/code/run45.sh $BIN $N/cells_$b.txt $R $N/xe_$b.csv || { echo "FAIL $b"; exit 1; }
  /data/tk592/venv/bin/python /data/tk1045/code/nullread45.py $R/run $N/cells_$b.txt $N/res_$b.json || { echo "FAIL read $b"; exit 1; }
  cp $R/run.log $N/run_$b.log
  rm -rf $R
done
echo "all done"
