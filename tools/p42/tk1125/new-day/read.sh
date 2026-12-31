#!/bin/bash
# Glue: TK-1125 new-day chain, the reading (`week-dec28/read.sh`): the site's reader writes every order of the four grids with its
# send (the files `count.sh`'s run wrote: October - `last` after August - September), the daily klines from 1 October, `dec28` reads the periods
# and the sticks off them. Computes nothing. usage (srv): read.sh <first> <last>      (after run.sh walk and bars.sh)
set -euo pipefail
. "$(dirname "$0")/env.sh"
D=$S/all
cd "${W:?}"; rm -rf read; mkdir -p read plain
s=$(date +%s)
# the size plan's files are of the count's run (count.sh)
[ -s $W/size/4/feed-0.tsv ] || { echo "STOP: no size files: count.sh first"; exit 1; }
sed -n 's/^still-short-size\t/still-short\t/p' site-new/count.log | sort -u > read/still-short.tsv
$BIN/dec28 book $FD $LD v4 size/4 0.3333333333333333 $D/sn/p0/fills.tsv:7101 read
$BIN/dec28 book $FD $LD v1 size/1 0.5 $D/sn/p0/fills.tsv:3404 read
for b in 2 3; do $BIN/dec28 book $FD $LD v$b size/$b 0.5 $D/sn/p0/fills.tsv:7101 read; done
cp $R/list/days.tsv plain/days.tsv; cp $R/ctx-db/2026-12/ticks.tsv plain/ticks-2026-12.tsv; cp $D/sn/p0/blow-orders.tsv plain/blow-orders-p0.tsv
# the contracts of the run before (those gone since October too) and of the new days
tail -n +2 $PREV/plain/daily.tsv | cut -f1 | sort -u > names-before.txt
python3 -I $GLUE/daily.py names-before.txt cov/names.txt plain/daily.tsv $L
$BIN/dec28 sticks $FD $LD $R/ctx-db $R/list/days.tsv plain/daily.tsv $D/sn/p0/blow-orders.tsv 7101 read
wall read
