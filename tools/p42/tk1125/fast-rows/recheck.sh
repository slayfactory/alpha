#!/bin/bash
# Glue: TK-1125 fast rows, srv: the head's `alpha-rows` (sources in $W/v2) beside the old one as `bin/alpha-rows.<tag>`, then
# the gate and the first rows over the eight tables against the old `first.tsv`, byte by byte. usage: recheck.sh <tag>
set -euo pipefail
. /dev/shm/tk1125-rows/env.sh
TAG=$1
cd $W/v2
nice -n 5 cargo build --release -p alpha-rows --target-dir $W/v2tgt -j 4
[ ! -e $W/bin/alpha-rows.$TAG ] || { echo "STOP: bin/alpha-rows.$TAG exists"; exit 1; }
cp $W/v2tgt/release/alpha-rows $W/bin/alpha-rows.$TAG
cd $W
# the eight tables of first.tsv by name: the directory may get other ranges
T=$(ls tables/lots-2026-02-01_2026-07-31-*ms.tsv.zst tables/lots-2026-10-01_2026-12-18-*ms.tsv.zst)
s=$(date +%s)
nice -n 5 bin/alpha-rows.$TAG --threads 4 --gate --rows first.rows $T > first-$TAG.tsv
echo "wall gate + first rows $(( $(date +%s) - s )) s"
cmp first.tsv first-$TAG.tsv && echo "SAME as first.tsv ($(wc -l < first-$TAG.tsv) lines)"
