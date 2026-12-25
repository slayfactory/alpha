#!/bin/sh
# Glue: TK-1125 H-574 (`kb/task/TK-1125/life-flight.md`), the read step of run.sh's four grids, the account of H-539: for each flight d,
# `book stop-news` d / d (one clock: no stop sent before the news of the fill, the order's flight d) writes live as cell 1504, the 50 ms
# life as 3301 and the 1 s life as 3305; then hold/read.sh (the walk with the mended exits, `book hold`), each flight against its own live.
# Live at 8 ms (1808) comes from H-536's runs (same binary, context). The walked lots stay in /dev/shm for place.sh. Computes nothing.
# systemd-run --unit=tk1125-life-flight-read --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env \
#   sh /data/tk1125/life-flight/read.sh
set -eu
P=/data/tk1125/life-flight; W=/dev/shm/tk1125-life-flight; R=$W/run
# the reader H-571 built from t3/tk1125-mark-in-live (not landed): its `stop-news`, `walk` and `hold` code equals this branch, `stick-share` is its own
BIN=/data/tk1125/mark-in-live/alpha-wickentry-third.5630afcf
TICKS=/data/p42-tk599/tick-store
# flight:live:50ms:1s
FLIGHTS="4:1504:3301:3305 5:2005:3751:3755 6:2006:3761:3765 8:1808:3781:3785"
TABLES="fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv"
cd $P
md5sum $BIN
rm -rf $W/old; mkdir -p $W/old
tar -xzf /data/tk1125/reject/runs.tgz -C $W/old
for p in 0 500 250 750; do
  for f in $TABLES; do
    a=$W/old/tk1125-reject-run/p$p/$f; b=$R/p$p/$f
    [ "$(head -1 $a)" = "$(head -1 $b)" ] || { echo "p$p $f: another head"; exit 1; }
    awk -F'\t' '$1==1808' $b | grep -q . || awk -F'\t' '$1==1808' $a >> $b
  done
done
rm -rf $W/old
for spec in $FLIGHTS; do
  d=$(echo $spec | cut -d: -f1); L=$(echo $spec | cut -d: -f2); S=$(echo $spec | cut -d: -f3); O=$(echo $spec | cut -d: -f4)
  for p in 0 500 250 750; do
    mkdir -p $W/in$d/p$p
    for f in $TABLES; do awk -F'\t' -v l=$L -v s=$S -v o=$O 'NR==1||$1==l||$1==s||$1==o' $R/p$p/$f > $W/in$d/p$p/$f; done
  done
  $BIN book stop-news --run $W/in$d/p0 $W/in$d/p500 $W/in$d/p250 $W/in$d/p750 --cell 1504:$L:$d:$d --cell 3301:$S:$d:$d --cell 3305:$O:$d:$d \
    --ticks $TICKS --out $W/sn$d --threads 4 > $P/stop-news-$d.tsv
  cat $P/stop-news-$d.tsv
  rm -rf $W/in$d
  # the source rows stand beside their copies: the three books alone are read
  for p in 0 500 250 750; do
    for f in $W/sn$d/p$p/*.tsv; do awk -F'\t' 'NR==1||$1==1504||$1==3301||$1==3305' $f > $f.part; mv $f.part $f; done
  done
  WALKBIN=$BIN BIN=$BIN sh /data/tk1125/hold/read.sh $W/sn$d $W/read/f$d --cell live:$d:1504 --cell ms50:$d:3301 --cell s1:$d:3305
  rm -rf $W/sn$d
  mkdir -p $P/read/f$d; cp -r $W/read/f$d/tables $W/read/f$d/walk.summary $P/read/f$d/
done
sh $P/place.sh
echo DONE
