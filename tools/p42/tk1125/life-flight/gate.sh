#!/bin/sh
# Glue: TK-1125 H-574 (`kb/task/TK-1125/life-flight.md`), the gate of the lives at 4 ms: H-530 kept no lot list, so its stored table
# `long-wait/life-rows.tsv` (copied here as life-rows.tsv) is made again from this run's raw lots (no `book stop-news`, as H-530) and set
# beside it: every row of live, 50 ms and 1 s, every column both tables hold. Computes nothing.
# systemd-run --unit=tk1125-life-flight-gate --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env \
#   sh /data/tk1125/life-flight/gate.sh
set -eu
P=/data/tk1125/life-flight; W=/dev/shm/tk1125-life-flight; R=$W/run; BIN=/data/tk1125/mark-in-live/alpha-wickentry-third.5630afcf
TABLES="fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv"
for p in 0 500 250 750; do
  mkdir -p $W/gate-in/p$p
  for f in $TABLES; do awk -F'\t' 'NR==1||$1==1504||$1==3301||$1==3305' $R/p$p/$f > $W/gate-in/p$p/$f; done
done
cd $P
WALKBIN=$BIN BIN=$BIN sh /data/tk1125/hold/read.sh $W/gate-in $W/read/gate --cell live:0:1504 --cell life:50:3301 --cell life:1000:3305
rm -rf $W/gate-in
mkdir -p $P/read/gate; cp -r $W/read/gate/tables $P/read/gate/
awk -F'\t' '
  FNR==1{for(i=1;i<=NF;i++) head[FILENAME,i]=$i; n[FILENAME]=NF; next}
  { k=$1" "$2" "$3" "$4 }
  FNR!=NR && !(k in old){next}
  FNR==NR{ if($3=="live"||($3=="life"&&($4==50||$4==1000))){for(i=5;i<=NF;i++) v[k,head[FILENAME,i]]=$i; old[k]=1} next}
  { rows++; for(i=5;i<=NF;i++){h=head[FILENAME,i]; if((k,h) in v){cmp++; if(v[k,h]!=$i){bad++; if(bad<=8) print "differs", k, h, v[k,h], $i}}} }
  END{print "gate-life rows " rows+0 " of " length(old) ", values " cmp+0 ", different " bad+0}' $P/life-rows.tsv $P/read/gate/tables/hold-rows.tsv
echo DONE
