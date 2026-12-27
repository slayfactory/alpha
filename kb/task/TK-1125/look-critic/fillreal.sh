#!/bin/bash
# launcher of the Rust reader `alpha-wickentry retune fill-real` (no engine, no lock): the $ that traded at our price or beyond it in the ms and
# the second of each fill; live lots of grid 0 on the coins of the fine step, a coin and a month at a time (whole months went over 3 GB), two lanes
O=/data/tk1125/look-critic; B=/data/tk1125/newdays/alpha-wickentry; R=/data/tk1125/newdays/2026-02-01_2026-07-31
awk -F'\t' '$1==1504 && $2==0 && $7==1{print strftime("%Y-%m", $5/1000, 1), $3}' $R/read/lots.tsv | sort -u > $O/fine-coins.txt
one() { d=$O/fr/$1-$2; mkdir -p $d; awk -F'\t' -v m=$1 -v c=$2 'NR==1||($1==3404 && $5==c && $3==m)' $R/sn/p0/fills.tsv > $d/fills.tsv
  "$B" retune fill-real --fills $d/fills.tsv --root /data/p42-tk599/tick-store --out $d --books 3404:live --focus $2 --threads 1 > $d/log 2>&1 || echo "$1 $2 rc=$?"
  find $d -type f ! -name lots.tsv ! -name log -delete; }
export -f one; export O B R
rm -rf $O/fr; xargs -P 2 -L 1 bash -c 'one "$0" "$1"' < $O/fine-coins.txt; echo "DONE $(wc -l < $O/fine-coins.txt) coin-months"
