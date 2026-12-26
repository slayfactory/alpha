#!/bin/bash
# Glue: TK-1125 H-590 (`kb/task/TK-1125/wait-engine.md`), the read of run.sh's four grids, the account of H-582 (`bounce-flight/read.sh`): for
# each flight d `book stop-news` d / d (flight 4: the stop 8 ms after the fill) writes that flight's plain cell as 1504; one `book walk` for all
# lots, a part of the coins at a time; `book hold --by-step` (this branch) for each flight. All in /dev/shm but the tables. Computes nothing.
# systemd-run --unit=tk1125-wait-engine-read --collect -p MemoryMax=40G -p EnvironmentFile=/root/.chft.env bash /data/tk1125/wait-engine/read.sh
set -eu
P=/data/tk1125/wait-engine; W=/dev/shm/tk1125-wait-engine; R=$W/run
# stop-news and walk: H-574's reader, as the last runs; hold: this branch's build
OLD=/data/tk1125/mark-in-live/alpha-wickentry-third.5630afcf
BIN=$P/alpha-wickentry
TICKS=/data/p42-tk599/tick-store
TABLES="fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv"
cd $P
md5sum $OLD $BIN
# flight : final id=run id ...
F4="1504=1504 6001=6001 6002=6002 6003=6003 6004=6004 6005=6005 6007=6007 6008=6008"
F5="1504=6105 6106=6106"
F6="1504=6205 6206=6206"
for d in 4 5 6; do
  eval ids=\$F$d
  for p in 0 500 250 750; do
    mkdir -p $W/in$d/p$p
    for f in $TABLES; do
      awk -F'\t' -v ids="$ids" 'BEGIN{n=split(ids, c, " "); for(i=1;i<=n;i++){split(c[i],x,"="); keep[x[2]]=1}} NR==1||($1 in keep)' $R/p$p/$f > $W/in$d/p$p/$f
    done
  done
  copies=""
  for x in $ids; do copies="$copies --cell ${x%=*}:${x#*=}:$d:$d"; done
  $OLD book stop-news --run $W/in$d/p0 $W/in$d/p500 $W/in$d/p250 $W/in$d/p750 $copies --ticks $TICKS --out $W/sn$d --threads 8 > $P/stop-news-$d.tsv
  rm -rf $W/in$d
  # the source rows of a renamed cell stand beside its copy: the final ids alone are read
  for p in 0 500 250 750; do
    for f in $W/sn$d/p$p/*.tsv; do
      awk -F'\t' -v ids="$ids" 'BEGIN{n=split(ids, c, " "); for(i=1;i<=n;i++){split(c[i],x,"="); keep[x[1]]=1}} NR==1||($1 in keep)' $f > $f.part; mv $f.part $f
    done
  done
done
# one walk for every flight, a part of the coins at a time (`/dev/shm` floor). Cell id in the walk: flight x 10000 + cell.
K=4
mkdir -p $W/walk
for p in 0 500 250 750; do
  for d in 4 5 6; do
    awk -F'\t' -v d=$d -v head=$([ $d = 4 ] && echo 1 || echo 0) 'BEGIN{OFS="\t"} NR==1{if(head) print; next} {$1=d*10000+$1; print}' $W/sn$d/p$p/fills.tsv
  done > $W/walk/all-p$p.tsv
done
awk -F'\t' 'FNR==1{for(i=1;i<=NF;i++) if($i=="coin") c=i; next} {n[$c]++} END{for(x in n) print n[x] "\t" x}' $W/walk/all-p*.tsv | sort -k1,1nr -k2,2 | awk -F'\t' -v K=$K 'BEGIN{OFS="\t"} {print $2, (NR-1)%K}' > $W/walk/parts.tsv
: > $P/walk.summary
for k in $(seq 0 $((K - 1))); do
  for p in 0 500 250 750; do
    awk -F'\t' -v k=$k 'FNR==NR{part[$1]=$2; next} FNR==1{for(i=1;i<=NF;i++) if($i=="coin") c=i; print; next} part[$c]==k' $W/walk/parts.tsv $W/walk/all-p$p.tsv > $W/walk/in-p$p.tsv
  done
  S=$W/store; rm -rf $S; cp -as /data/tk1125/book-store $S
  printf 'AKEUSDT\t1793897997398\n' > $W/walk/arrival.tsv
  $OLD book store --list $W/walk/arrival.tsv --store $S --threads 2 --streams 1
  s=$(date +%s)
  $OLD book walk --beyond-after --fills $W/walk/in-p0.tsv $W/walk/in-p500.tsv $W/walk/in-p250.tsv $W/walk/in-p750.tsv --store $S --threads 8 \
    --out $W/walk/part-$k.tsv >> $P/walk.summary 2> $W/walk/walk.err || { tail -20 $W/walk/walk.err; rm -rf $S; exit 1; }
  echo "part $k walk wall $(( $(date +%s) - s )) s lots $(( $(wc -l < $W/walk/part-$k.tsv) - 1 )) store $(du -sm $S | cut -f1) MB free $(df --output=avail -BG /dev/shm | tail -1 | tr -dc 0-9) GB"
  rm -rf $S
done
for d in 4 5 6; do
  O=$W/read/f$d; mkdir -p $O
  awk -F'\t' -v d=$d 'BEGIN{OFS="\t"} FNR==1{if(!done){for(i=1;i<=NF;i++) if($i=="cell") c=i; print; done=1} next} int($c/10000)==d{$c=$c%10000; print}' $W/walk/part-*.tsv > $O/walk.tsv
  case $d in
    4) cells="live:4:1504 w244:4:6001 w100:4:6002 w366:4:6003 w500:4:6004 held4:4:6005 hd4:4:6007 bn4:4:6008" ;;
    5) cells="live:5:1504 w244:5:6106" ;;
    6) cells="live:6:1504 w244:6:6206" ;;
  esac
  list=""
  for c in $cells; do list="$list --cell $c"; done
  s=$(date +%s)
  $BIN book hold --run $W/sn$d/p0 $W/sn$d/p500 $W/sn$d/p250 $W/sn$d/p750 --walk $O/walk.tsv --days /data/tk1125/blow-elsewhere/days.tsv --threads 6 --out $O/tables \
    --by-step --granted $list > $O/hold.log 2> $O/hold.err || { tail -5 $O/hold.err; exit 1; }
  mkdir -p $P/read/f$d; cp -r $O/tables $P/read/f$d/
  echo "flight $d hold wall $(( $(date +%s) - s )) s"
done
echo DONE
