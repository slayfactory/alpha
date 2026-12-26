#!/bin/bash
# The verifier: every lot of the three cells (granted or not) through the stop-news and the book walk of H-590's own reader, as `wait-engine/read.sh`.
set -eu
E=/dev/shm/tk1125-ev17; OLD=/data/tk1125/mark-in-live/alpha-wickentry-third.5630afcf; ids="1504 6001 6007"
$OLD book stop-news --run $E/run/p0 $E/run/p500 $E/run/p250 $E/run/p750 --cell 1504:1504:4:4 --cell 6001:6001:4:4 --cell 6007:6007:4:4 --ticks /data/p42-tk599/tick-store --out $E/sn --threads 4 > $E/sn.tsv
mkdir -p $E/walk
for p in 0 500 250 750; do cp $E/sn/p$p/fills.tsv $E/walk/all-p$p.tsv; echo "p$p $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c) printf "%s:%d ", k, c[k]}' $E/walk/all-p$p.tsv)"; done
awk -F'\t' 'FNR==1{for(i=1;i<=NF;i++) if($i=="coin") c=i; next} {n[$c]++} END{for(x in n) print n[x] "\t" x}' $E/walk/all-p*.tsv | sort -k1,1nr -k2,2 | awk -F'\t' 'BEGIN{OFS="\t"} {print $2, (NR-1)%4}' > $E/walk/parts.tsv
for k in 0 1 2 3; do
  for p in 0 500 250 750; do awk -F'\t' -v k=$k 'FNR==NR{part[$1]=$2; next} FNR==1{for(i=1;i<=NF;i++) if($i=="coin") c=i; print; next} part[$c]==k' $E/walk/parts.tsv $E/walk/all-p$p.tsv > $E/walk/in-p$p.tsv; done
  S=$E/store; rm -rf $S; cp -as /data/tk1125/book-store $S
  printf 'AKEUSDT\t1793897997398\n' > $E/walk/arrival.tsv
  $OLD book store --list $E/walk/arrival.tsv --store $S --threads 2 --streams 1
  s=$(date +%s)
  $OLD book walk --beyond-after --fills $E/walk/in-p0.tsv $E/walk/in-p500.tsv $E/walk/in-p250.tsv $E/walk/in-p750.tsv --store $S --threads 4 --out $E/walk/part-$k.tsv > $E/walk/summary-$k 2> $E/walk/walk.err || { tail -20 $E/walk/walk.err; rm -rf $S; exit 1; }
  echo "part $k wall $(( $(date +%s) - s )) s lots $(( $(wc -l < $E/walk/part-$k.tsv) - 1 )) free $(df --output=avail -BG /dev/shm | tail -1)"
  rm -rf $S
done
echo WALKED
