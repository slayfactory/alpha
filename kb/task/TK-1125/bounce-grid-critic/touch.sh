#!/bin/bash
# Counts live's unfilled orders that the price touched and no more, by the executor's stored reader (`alpha-look bounce-grid`, its near table), on a copy of the
# order rows: the price is moved 0.04997 % away from the market, so that the reader's "within 0.05 %" means "came to the extreme itself" and "within 0.15 %" = "within
# 0.1 % of it"; `late` also starts the reading 1 ms after the arrival (the engine takes the prints of the arrival's own ms as before it). Computes nothing itself.
# touch.sh <new|seen> <same|late>   (seen: the lots of the limit 0.1 % short, stored by PS-1515)
set -euo pipefail
R=$1; M=$2; O=/data/tk1125/bounce-grid-critic; W=/dev/shm/tk1125-bgcrit-$R-$M; mkdir -p $W; trap 'rm -rf $W' EXIT
ADD=0; [ $M = late ] && ADD=1
if [ $R = new ]; then N=/data/tk1125/newdays/2026-02-01_2026-07-31; S=$N/sn; K=$N/walk-news.tsv; D="--from 2026-02-01 --to 2026-07-31 --gate 2141.191 1119.75 68.059"; MAP="3404:3404 1504:1504 1504:7001"; C="7001:2:-0.05"
else N=/data/tk1125/newdays/2026-10-01_2026-12-18; S=/data/tk1125/short/run; K=/data/tk1125/short/walk.tsv; D="--from 2026-10-01 --to 2026-12-18 --gate 1000.40 406.25 52.40"; MAP="1504:3404 1504:1504 1731:7001 1731:7002"; C="7001:2:-0.05 7002:2:-0.15"; fi
for p in 0 500 250 750; do mkdir -p $W/p$p; for f in fills blow-orders cells rr-lots; do
  awk -F'\t' -v OFS='\t' -v m="$MAP" -v f=$f -v add=$ADD 'BEGIN{n=split(m,x," ")} NR==1{print; next} {c=$1; for(i=1;i<=n;i++){split(x[i],y,":"); if(y[1]==c){l=$0; $1=y[2]; if(f=="blow-orders" && y[2]==3404){$12=sprintf("%.14g",$12*(1-$5*0.0004997)); if($11!="filled")$9=$9+add} print; $0=l}}}' $S/p$p/$f.tsv > $W/p$p/$f.tsv; done; done
awk -F'\t' -v OFS='\t' -v m="$MAP" 'BEGIN{n=split(m,x," ")} NR==1{print; next} {c=$2; for(i=1;i<=n;i++){split(x[i],y,":"); if(y[1]==c){l=$0; $2=y[2]; print; $0=l}}}' $K > $W/walk.tsv
/data/tk1125/bounce-grid/alpha-look.b51258e4 bounce-grid --dir $N $D --runs $W/p0 $W/p500 $W/p250 $W/p750 --walk $W/walk.tsv --cell $C --tape /data/p42-tk599/tick-store --threads 1 --draws 10 --out $W/out | tail -2
cp $W/out/near.tsv $O/near-$R-$M.tsv
