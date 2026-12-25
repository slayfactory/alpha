#!/bin/sh
# verifier, TK-1125 H-574: `book hold` of the page over grid 0 at 4 ms, all lots / without the evening / without 22 - 24 October. Computes nothing itself.
cd /dev/shm/vq-lf; B=/data/tk1125/mark-in-live/alpha-wickentry-third.5630afcf
a=$((20749*86400000+71400000)); b=$((20750*86400000+5460000)); c=$((20748*86400000)); d=$((20751*86400000-1))
one() { n=$1; lo=$2; hi=$3; mkdir -p x$n; awk -F'\t' -v lo=$lo -v hi=$hi 'NR==1{for(i=1;i<=NF;i++) c[$i]=i; print; next} { t=$(c["t_in_ms"])+0; if(t<lo||t>hi) print}' w4/walk.tsv > x$n/walk.tsv
 $B book hold --run sn4/p0 --walk x$n/walk.tsv --days /data/tk1125/blow-elsewhere/days.tsv --threads 1 --out x$n/tables --cell live:4:1504 --cell ms50:4:3301 --cell s1:4:3305 > x$n/hold.log 2> x$n/hold.err || tail -3 x$n/hold.err; }
one all 0 1 & one eve $a $b & one block $c $d & wait
for n in all eve block; do echo "$n $(wc -l < x$n/walk.tsv)"; awk -F'\t' '$2=="all"{printf "  %s %s $%.1f fall %.1f lots %s\n",$1,$3,$5*4,$13,$15*4}' x$n/tables/hold-rows.tsv; done
