#!/bin/sh
# Glue: TK-1125 H-516, PS-1528, `book backinside` over cell 1700 of the re-check map; computes nothing.
# systemd-run --unit=tk1125-backinside --wait --collect -p MemoryMax=16G -p CPUQuota=400% sh /data/tk1125/backinside/run.sh
set -eu
P=/data/tk1125/backinside; R=/data/tk1125/recheck; C=/data/tk1125/blow-elsewhere
cd $P
s=$(date +%s)
$P/alpha-wickentry book backinside --run $R/run/p0 $R/run/p500 $R/run/p250 $R/run/p750 --walk $R/walk.tsv --days $C/days.tsv \
  --ticks $C/ctx --out out --threads 4 > run.log 2>&1 || { tail -20 run.log; exit 1; }
echo "wall $(( $(date +%s) - s )) s"
