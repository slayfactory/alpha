#!/bin/bash
# Glue: TK-1125 26 - 28.12, the four books of the 4 ms road into a scratch page (`site-sets/srv.sh export` with its last day 28.12 and
# the tick files of the link store), the live page untouched; `site-sets/publish.py` moves it up. usage (srv): export.sh [book ...]  (after
# count.sh new; with books named, only they are exported again into the scratch page already there)
set -euo pipefail
export LC_ALL=C
W=/dev/shm/tk1125-dec28; E=$W/exp; P=/data/pages/ml; S=$W/src/tools/p42/tk1125
BOOKS=${*:-4 3 2 1}
[ $# -gt 0 ] || rm -rf $E
mkdir -p $E/page/data/runs $E/page/data/book $E/src/tools/p42/tk1125
cp -a $W/src/tools/p42/. $E/src/tools/p42/
sed -i 's/^N=\/data\/tk1125\/newdays; END=2026-12-25$/N=\/data\/tk1125\/newdays; END=2026-12-28/' $E/src/tools/p42/tk1125/site-sets/srv.sh
sed -i "s|^ROOT = \"/data/p42-tk599/tick-store\"|ROOT = \"$W/store\"|" $E/src/tools/p42/tk1125/coin_fit.py
sed -i "s|TS=\"/data/p42-tk599/tick-store\"|TS=\"$W/store\"|" $E/src/tools/p42/tk1125/macd_site/volumes.py
grep -q 'END=2026-12-28' $E/src/tools/p42/tk1125/site-sets/srv.sh && grep -q "^ROOT = \"$W/store\"" $E/src/tools/p42/tk1125/coin_fit.py && grep -q "TS=\"$W/store\"" $E/src/tools/p42/tk1125/macd_site/volumes.py || { echo "STOP: a path not set"; exit 1; }
ln -sfn /tmp/tk1125-po/fj/new4 $E/fj; ln -sfn /tmp/tk1125-exam2/B/new $E/augsep; ln -sfn $W/pass/all $E/oct; ln -sfn $W/site-new $E/site
cp $S/macd_site/index.html $E/page/index.html; cp $P/sitecount.wasm $E/page/
export P42_TICKS26=$W/store
for B in $BOOKS; do
  s=$(date +%s)
  while [ "$(free -g | awk '/^Mem/{print $7}')" -lt 10 ]; do sleep 30; done
  W=$E PAGE=$E/page nice -n 10 bash $E/src/tools/p42/tk1125/site-sets/srv.sh export $B
  echo "export $B $(( $(date +%s) - s )) s"
done
du -sh $E/page; echo EXPORT-DONE
