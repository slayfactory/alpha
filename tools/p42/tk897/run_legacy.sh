#!/bin/bash
# TK-897: m06 engine run on the rebuilt wj cache + a trades tree WITHOUT the aggTrades days that were dead links in the original tree (sources were under the deleted /data/p42-tk621/dl).
set -uo pipefail
R=/data/tk897; W=/data/p42-tk686/wj
mkdir -p $R/legacy $R/var
rm -rf $R/legacy/aggtrades; cp -a $W/aggtrades $R/legacy/aggtrades
n=0
while IFS=$'\t' read -r kind sym day size md5; do
  [ "$kind" = aggTrades ] || continue
  f=$R/legacy/aggtrades/$sym/$sym-aggTrades-$day.zip
  [ -L "$f" ] && { rm -f "$f"; n=$((n+1)); }
done < /data/tk893/miss-wj/missing.tsv
echo "removed $n aggTrades links"
head -1 /data/tk893/code/cells-batch2.txt > $R/var/n0.txt
BIN=/data/tk886/bin/alpha-tk886
GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
exec 9>>/data/p42-engine.lock
flock -w 3600 9 || { echo lock; exit 1; }
while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" -e flock > /dev/null; do sleep 5; done
rm -rf $R/out-legacy
P42_T0=2026-05-12 P42_SIDES=short $BIN breakout tick --cache $W/cache --trades $R/legacy/aggtrades --variants $R/var/n0.txt --out $R/out-legacy --symbols "$(cat /data/p42-tk700/universe/m06.txt)" \
  --threads 4 --cap-gb 20 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab @hot > $R/legacy.log 2>&1
echo rc=$?
cmp $R/out-legacy/n0/short-trades.csv /data/tk886/gate/hist/m06/c5n/short-trades.csv && echo BYTE-EQUAL-LEGACY || echo DIFF-LEGACY
grep -E "tick-store|файлов" $R/legacy.log | head -3
