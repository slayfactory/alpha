#!/bin/bash
# Glue: TK-1125 H-582 (`kb/task/TK-1125/bounce-flight.md`), the read step of run.sh's four grids, the account of H-574: for each flight d
# `book stop-news` d / d writes the 2 % bounce as cell 1504 and the bounces 0.5 / 1 / 1.5 / 3 % as 3001 - 3004, then hold/read.sh (the walk
# with the mended exits, `book hold`, against 1504 = the 2 % bounce at the same flight). One walk for all flights, a part of the coins at a time. The walked lots stay in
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
two() {
  d=$1; O=$W/read/f$d; mkdir -p $O
  awk -F'\t' -v d=$d 'BEGIN{OFS="\t"} FNR==1{if(!done){for(i=1;i<=NF;i++) if($i=="cell") c=i; print; done=1} next} int($c/10000)==d{$c=$c%10000; print}' $W/walk/part-*.tsv > $O/walk.tsv
  WALKBIN=$OLD BIN=$BIN sh /data/tk1125/hold/read.sh $W/sn$d $O --granted --cell b200:$d:1504 --cell b050:$d:3001 --cell b100:$d:3002 --cell b150:$d:3003 --cell b300:$d:3004
  mkdir -p $P/read/f$d; cp -r $O/tables $P/read/f$d/
}
# `book hold` takes about 7 GB a flight: two at a time
tables() {
  for pair in "2 4" "8 12" "20"; do
    pids=""
    for d in $pair; do two $d >> $P/read-$d.log 2>&1 & pids="$pids $!"; done
    for q in $pids; do wait $q; done
  done
  tail -n 3 $P/read-*.log
  echo DONE
}
# `read.sh tables`: the walked lots are there already
if [ "${1:-}" = tables ]; then tables; exit 0; fi
# $1 flight, $2 flight index: the five books of one flight with the flight's `book stop-news`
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
}
i=0; pids=""
for d in 2 4 8 12 20; do i=$((i + 1)); one $d $i > $P/read-$d.log 2>&1 & pids="$pids $!"; done
for q in $pids; do wait $q; done
# one walk for every flight, a part of the coins at a time: each coin-hour of the books is fetched once, and /dev/shm holds one part's store.
# The walk is per lot, so the parts put together are the whole. Cell id in the walk: flight x 10000 + cell.
K=8
mkdir -p $W/walk
for p in 0 500 250 750; do
  for d in 2 4 8 12 20; do
    awk -F'\t' -v d=$d -v head=$([ $d = 2 ] && echo 1 || echo 0) 'BEGIN{OFS="\t"} NR==1{if(head) print; next} {$1=d*10000+$1; print}' $W/sn$d/p$p/fills.tsv
  done > $W/walk/all-p$p.tsv
done
# coins by their number of lots, dealt in turn over the parts
awk -F'\t' -v K=$K 'FNR==1{for(i=1;i<=NF;i++) if($i=="coin") c=i; next} {n[$c]++} END{for(x in n) print n[x] "\t" x}' $W/walk/all-p*.tsv | sort -k1,1nr -k2,2 | awk -F'\t' -v K=$K 'BEGIN{OFS="\t"} {print $2, (NR-1)%K}' > $W/walk/parts.tsv
: > $P/walk.summary
for k in $(seq 0 $((K - 1))); do
  for p in 0 500 250 750; do
    awk -F'\t' -v k=$k 'FNR==NR{part[$1]=$2; next} FNR==1{for(i=1;i<=NF;i++) if($i=="coin") c=i; print; next} part[$c]==k' $W/walk/parts.tsv $W/walk/all-p$p.tsv > $W/walk/in-p$p.tsv
  done
  S=/dev/shm/tk1125-bounce-flight/store; rm -rf $S; cp -as /data/tk1125/book-store $S
  printf 'AKEUSDT\t1793897997398\n' > $W/walk/arrival.tsv
  $OLD book store --list $W/walk/arrival.tsv --store $S --threads 2 --streams 1
  s=$(date +%s)
  $OLD book walk --beyond-after --fills $W/walk/in-p0.tsv $W/walk/in-p500.tsv $W/walk/in-p250.tsv $W/walk/in-p750.tsv --store $S --threads 8 \
    --out $W/walk/part-$k.tsv >> $P/walk.summary 2> $W/walk/walk.err || { tail -20 $W/walk/walk.err; rm -rf $S; exit 1; }
  echo "part $k walk wall $(( $(date +%s) - s )) s lots $(( $(wc -l < $W/walk/part-$k.tsv) - 1 )) store $(du -sm $S | cut -f1) MB free $(df --output=avail -BG /dev/shm | tail -1 | tr -dc 0-9) GB"
  rm -rf $S
done
tables
