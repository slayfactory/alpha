#!/bin/bash
# TK-1053: the null batches one after another (engine into /dev/shm scratch, compaction to /data/tk1053/out/res_<batch>.json, scratch removed). Copy of tools/p42/tk1045/run_nulls45.sh with the TK-1053 paths.
#   systemd-run --unit=tk1053-nullrun --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1053/code/run_nulls53.sh n3t_0 n3t_1
BIN=/data/tk1053/bin/alpha-tk1051.f880d024
N=/data/tk1053/out
export PYTHONPATH=/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3
for b in "$@"; do
  [ -s $N/res_$b.json ] && continue
  R=/dev/shm/tk1053/$b; mkdir -p $R
  EMPTY="" THREADS=8 bash /data/tk1053/code/run45.sh $BIN $N/cells_$b.txt $R $N/xe_$b.csv || { echo "FAIL $b"; exit 1; }
  /data/tk592/venv/bin/python /data/tk1053/code/nullread53.py $R/run $N/cells_$b.txt $N/touched_keys.json $N/res_$b.json || { echo "FAIL read $b"; exit 1; }
  cp $R/run.log $N/run_$b.log
  rm -rf $R
done
echo "all done"
