#!/bin/bash
# Glue: TK-1125 H-582 (`kb/task/TK-1125/bounce-flight.md`), the read step of run.sh's four grids, the account of H-574: for each flight d
# `book stop-news` d / d writes the 2 % bounce as cell 1504 and the bounces 0.5 / 1 / 1.5 / 3 % as 3001 - 3004, then hold/read.sh (the walk
# with the mended exits, `book hold`, against 1504 = the 2 % bounce at the same flight). Two flights at a time. The walked lots stay in
# /dev/shm for cuts.sh and place.sh. Computes nothing.
# systemd-run --unit=tk1125-bounce-flight-read --collect -p MemoryMax=40G -p EnvironmentFile=/root/.chft.env bash /data/tk1125/bounce-flight/read.sh
set -eu
P=/data/tk1125/bounce-flight; W=/dev/shm/tk1125-bounce-flight; R=$W/run
# stop-news and walk: H-574's reader; `book hold --granted`: this branch's build
OLD=/data/tk1125/mark-in-live/alpha-wickentry-third.5630afcf
BIN=$P/alpha-wickentry
TICKS=/data/p42-tk599/tick-store
TABLES="fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv"
cd $P
md5sum $OLD $BIN
# gate: 2 % at 8 ms (4043) is the stored cell 1808 of H-536, lot for lot (the id apart)
rm -rf $W/old; mkdir -p $W/old
tar -xzf /data/tk1125/reject/runs.tgz -C $W/old
for p in 0 500 250 750; do
  a=$(awk -F'\t' '$1==4043' $R/p$p/fills.tsv | cut -f2- | md5sum | cut -c1-32)
  b=$(awk -F'\t' '$1==1808' $W/old/tk1125-reject-run/p$p/fills.tsv | cut -f2- | md5sum | cut -c1-32)
  echo "grid $p gate1808 $([ $a = $b ] && echo equal || echo DIFFER)"
done
rm -rf $W/old
one() {
  d=$1; di=$2
  L=$((4040 + di)); [ $d = 4 ] && L=1504
  ids="$L:1504 $((4010 + di)):3001 $((4020 + di)):3002 $((4030 + di)):3003 $((4050 + di)):3004"
  for p in 0 500 250 750; do
    mkdir -p $W/in$d/p$p
    for f in $TABLES; do
      awk -F'\t' -v ids="$ids" 'BEGIN{n=split(ids, c, " "); for(i=1;i<=n;i++){split(c[i],x,":"); keep[x[1]]=1}} NR==1||($1 in keep)' $R/p$p/$f > $W/in$d/p$p/$f
    done
  done
  copies=""
  for x in $ids; do copies="$copies --cell ${x#*:}:${x%:*}:$d:$d"; done
  $OLD book stop-news --run $W/in$d/p0 $W/in$d/p500 $W/in$d/p250 $W/in$d/p750 $copies --ticks $TICKS --out $W/sn$d --threads 2 > $P/stop-news-$d.tsv
  rm -rf $W/in$d
  # the source rows stand beside their copies: the five books alone are read
  for p in 0 500 250 750; do
    for f in $W/sn$d/p$p/*.tsv; do awk -F'\t' 'NR==1||$1==1504||($1>=3001&&$1<=3004)' $f > $f.part; mv $f.part $f; done
  done
  WALKBIN=$OLD BIN=$BIN sh /data/tk1125/hold/read.sh $W/sn$d $W/read/f$d --granted --cell b200:$d:1504 --cell b050:$d:3001 --cell b100:$d:3002 --cell b150:$d:3003 --cell b300:$d:3004
  mkdir -p $P/read/f$d; cp -r $W/read/f$d/tables $W/read/f$d/walk.summary $P/read/f$d/
}
# two flights at a time: a walk's book store takes about 1 GB of /dev/shm
for pair in "2:1 4:2" "8:3 12:4" "20:5"; do
  pids=""
  for x in $pair; do one ${x%:*} ${x#*:} > $P/read-${x%:*}.log 2>&1 & pids="$pids $!"; done
  for q in $pids; do wait $q; done
done
tail -n 3 $P/read-*.log
echo DONE
