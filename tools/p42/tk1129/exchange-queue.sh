#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/exchange-queue.md`, srv. Computes nothing: `alpha-rows` does.
# usage: exchange-queue.sh <rows|year> <rows file> : `rows` = 1.02 - 29.12 (the 3 - 8 ms tables), `year` = the 4 ms tables to 31.12.
set -euo pipefail
export LC_ALL=C
ROWS=${ROWS:-/dev/shm/tk1125-dec31/bin/alpha-rows}; W=${W:-/root/tk1129-xq}; mkdir -p $W/out
T=/tmp/tk1125-rl/tables; N=/dev/shm/tk1125-day31/rows/tables; DD=/tmp/tk1125-dset
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
files=; s=$(date +%s)
if [ $1 = rows ]; then
  for r in 2026-02-01_2026-07-31 2026-08-01_2026-09-30 2026-10-01_2026-12-18 2026-12-19_2026-12-29; do
    files="$files $(ls $T/lots-$r-*.tsv.zst)"
    if [ -f $T/sends-$r-4ms.tsv.zst ]; then files="$files $T/sends-$r-4ms.tsv.zst"; fi
  done
else
  for r in 2026-02-01_2026-07-31 2026-08-01_2026-09-30 2026-10-01_2026-12-18 2026-12-19_2026-12-31; do
    files="$files $N/lots-$r-4ms.tsv.zst $N/sends-$r-4ms.tsv.zst"
  done
fi
$ROWS --threads 8 --extra --one-deposit $B --rows $2 $files > $W/out/$1.tsv 2> $W/out/$1.err || { tail -20 $W/out/$1.err; exit 1; }
echo "wall $1 $(( $(date +%s) - s )) s"
