#!/bin/bash
# Glue: TK-1125, the four books' trade files and feeds of the 6 ms road into a scratch page (`site-sets/srv.sh export`), the live page
# untouched; `site-sets/publish.py` moves it up. usage: export.sh   (needs count.sh 6 in $W/c6)
set -euo pipefail
export LC_ALL=C
W=${W:-/tmp/tk1125-6ms}; E=$W/exp; P=/data/pages/ml
rm -rf $E; mkdir -p $E/page/data/runs $E/page/data/book
ln -s $W/fj/new6 $E/fj; ln -s $W/augsep/new6 $E/augsep; ln -s $W/octdec6 $E/oct; ln -s $W/c6 $E/site; ln -s $W/src $E/src
cp $P/index.html $E/page/; cp $P/sitecount.wasm $E/page/
for B in 4 3 2 1; do
  s=$(date +%s)
  W=$E PAGE=$E/page LIVE_CELL=3406 NEAR_CELL=7106 nice -n 10 bash $E/src/tools/p42/tk1125/site-sets/srv.sh export $B
  echo "export $B $(( $(date +%s) - s )) s"
done
cp $P/sitecount.wasm $E/page/sitecount.wasm
