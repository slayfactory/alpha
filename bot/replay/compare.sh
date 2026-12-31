#!/bin/bash
# Glue (TK-1129 M8), on srv: the engine's table of the three seen days, the diff tried on the engine against itself and against one spoiled
# ms, and the bot's replay of each day. compare.sh <alpha-bot-replay> <out dir>
# The engine's files are copies under /root/tk1129-tape/engine: sends0.tsv, lots0.tsv (version 4, grid 0), orders-{fj,oct,dec}.tsv (the
# header and cell 7101 of `blow-orders.tsv`, grid 0), list-{fj,oct,dec}.tsv (the refused sends of the last pass).
set -eu
B=$1
O=$2
E=/root/tk1129-tape/engine
TICKS=/data/p42-tk599/tick-store
# 27 and 28 December are not in the tick store: the link store of the period run holds them.
DEC=/dev/shm/tk1125-day30/store
mkdir -p "$O"

"$B" engine --day 2026-04-14 2026-12-04 --grid 0 --store $TICKS --sends $E/sends0.tsv --lots $E/lots0.tsv \
  --orders $E/orders-fj.tsv $E/orders-oct.tsv --refused $E/list-fj.tsv $E/list-oct.tsv --out "$O/engine-a.tsv"
"$B" engine --day 2026-12-28 --grid 0 --store $DEC --sends $E/sends0.tsv --lots $E/lots0.tsv \
  --orders $E/orders-dec.tsv --refused $E/list-dec.tsv --out "$O/engine-b.tsv"

echo "== the engine against itself"
"$B" diff --engine "$O/engine-a.tsv" "$O/engine-b.tsv" --bot "$O/engine-a.tsv" "$O/engine-b.tsv"
echo "== one ms spoiled"
awk -F'\t' 'BEGIN{OFS="\t"} $4=="fill" && !done {$5=$5+1; done=1} {print}' "$O/engine-a.tsv" >"$O/spoiled.tsv"
"$B" diff --engine "$O/engine-a.tsv" --bot "$O/spoiled.tsv"

for day in 2026-04-14:$TICKS:fj 2026-12-04:$TICKS:oct 2026-12-28:$DEC:dec; do
  IFS=: read -r d store list <<<"$day"
  echo "== replay $d"
  /usr/bin/time -f "%es %MkB" "$B" run --day "$d" --grid 0 --store "$store" --books /data/tk1125/book-store \
    --refused "$E/list-$list.tsv" --threads 6 --out "$O/bot-$d.tsv"
done
