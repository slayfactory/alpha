#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/exchange-queue.md`, srv: H-650 and H-649. `xent` reads the tape once and writes lot tables,
# `alpha-rows` deals them on one deposit with the launch brake. No engine pass; computes nothing itself. usage: xent.sh
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq; cd $W
ROWS=/dev/shm/tk1125-dec31/bin/alpha-rows
T=/tmp/tk1125-rl/tables; DD=/tmp/tk1125-dset
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
RS="2026-02-01_2026-07-31 2026-08-01_2026-09-30 2026-10-01_2026-12-18 2026-12-19_2026-12-29"
rm -rf ent ent-out; mkdir -p ent ent-out
cat /data/tk1125/augsep/list/symbols.txt /data/tk1125/newdays/*/list/symbols.txt /dev/shm/tk1125-day29/range/list/symbols.txt 2>/dev/null \
  | tr ', ' '\n\n' | grep . | sort -u > ent/symbols.txt || true
echo "symbols $(wc -l < ent/symbols.txt)"
files=; for r in $RS; do files="$files $T/lots-$r-4ms.tsv.zst $T/lots-$r-8ms.tsv.zst"; done
s=$(date +%s)
./xent ent 5 ent/symbols.txt /data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store $files > ent-out/count.tsv
echo "wall scan $(( $(date +%s) - s )) s"
s=$(date +%s)
row() { # <name> <dir> <row>
  echo "$1: $3" > ent-out/$1.rows
  $ROWS --threads 4 --extra --one-deposit $B --rows ent-out/$1.rows ent/$2/lots-*.tsv.zst > ent-out/$1.tsv 2> ent-out/$1.err \
    || { tail -20 ent-out/$1.err; exit 1; }
}
for v in A4-0 A4-6 A11-0 A11-6 B4 B4end B4fly B11 B11end B11fly; do row $v $v "v4 road=4"; done
row V44 V4-4 "v4 road=4"
row V48 V4-8 "v4 road=4"
row V88 V8-8 "v4 road=8"
row V118lo V8-8 "v4 road=8 first=3"
echo "wall rows $(( $(date +%s) - s )) s"
