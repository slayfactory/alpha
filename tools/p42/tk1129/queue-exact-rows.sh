#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md`, srv: the rows of one pair (the month tables `t/<tag>` of every month's directory)
# by `alpha-rows`, as `exchange-queue.sh` reads the stored tables. usage: queue-exact-rows.sh <tag> <road> [months glob]
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq2; cd $W; mkdir -p out
ROWS=/dev/shm/tk1125-dec31/bin/alpha-rows; DD=/tmp/tk1125-dset
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
printf 'V %s: v4 road=%s\nC %s: d4 life=40 caps=300 room=500 road=%s\n' $1 $2 $1 $2 > out/${4:-$1}.rows
files=$(for d in ${3:-*}; do ls $W/$d/t/$1/lots-*.tsv.zst 2>/dev/null || true; done)
$ROWS --threads 6 --extra --one-deposit $B --rows out/${4:-$1}.rows $files > out/${4:-$1}.tsv 2> out/${4:-$1}.err || { tail -20 out/${4:-$1}.err; exit 1; }
cat out/${4:-$1}.tsv
