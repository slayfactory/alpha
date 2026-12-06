#!/bin/bash
set -uo pipefail
. /data/tk918/repo/tools/p42/tk903/windows.sh
w=n1; O=/data/tk918-ver/n1
exec 9>>/data/p42-engine.lock; flock -w 3600 9 || { echo lock busy; exit 1; }
rm -rf $O
P42_T0=${P42_WT0[$w]} P42_SIDES=short /data/tk918/bin/alpha-tk918.15b2d7f0 breakout tick --cache ${P42_CACHE[$w]} --trades ${P42_TRADES[$w]} --variants /data/tk918-ver/cells.txt --out $O --symbols "$(cat ${P42_SYMS[$w]})" \
  --threads 6 --cap-gb 20 --tick-store $P42_TICKS --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot > $O.log 2>&1; echo rc=$?
for c in $(cut -d" " -f1 /data/tk918-ver/cells.txt); do cmp -s $O/$c/short-trades.csv /data/tk918/run/hist/n1/$c/short-trades.csv && echo "$c = tk918" || echo "$c DIFF tk918"; done
for c in c0 cn c5n; do cmp -s $O/$c/short-trades.csv /data/tk912/g26/hist/n1/$c/short-trades.csv && echo "$c = tk912" || echo "$c DIFF tk912"; done
cmp -s $O/cnf50s25t24/short-trades.csv /data/tk914/run/hist/n1/cnh10/short-trades.csv && echo "H10 = tk914" || echo "H10 DIFF tk914"
