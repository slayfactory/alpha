#!/bin/bash
# Glue: TK-1125 fast rows, srv: `check.sh`, then the head's `alpha-rows` (sources in $W/src) as `bin/alpha-rows.<tag>`, its gate
# and one row of `first.tsv` over the eight tables against the same lines of `first.tsv`, and the three refusals. usage: join.sh <tag>
set -euo pipefail
. /dev/shm/tk1125-rows/env.sh
TAG=$1
bash $W/check.sh
cd $W/src
nice -n 5 cargo build --release -p alpha-rows --target-dir $W/tgt -j 4
[ ! -e $W/bin/alpha-rows.$TAG ] || { echo "STOP: bin/alpha-rows.$TAG exists"; exit 1; }
cp $W/tgt/release/alpha-rows $W/bin/alpha-rows.$TAG
cd $W
T=$(ls tables/lots-2026-02-01_2026-07-31-*ms.tsv.zst tables/lots-2026-10-01_2026-12-18-*ms.tsv.zst)
s=$(date +%s)
nice -n 5 bin/alpha-rows.$TAG --threads 4 --gate --row "D4, 4ms: d4 road=4" $T > one-$TAG.tsv
echo "wall gate + one row $(( $(date +%s) - s )) s"
{ head -8 first.tsv; awk -F'\t' '$3 == "D4, 4ms"' first.tsv; } | cmp - one-$TAG.tsv && echo "SAME as first.tsv ($(wc -l < one-$TAG.tsv) lines)"
for row in "f life=30 life=40" "set caps=300,250" "f, wide: big=2"; do
  ! bin/alpha-rows.$TAG --row "$row" $T 2>&1
done
echo JOIN-OK
