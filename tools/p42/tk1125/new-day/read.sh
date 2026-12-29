#!/bin/bash
# Glue: TK-1125 new-day chain, the reading (`week-dec28/read.sh`): the site's reader writes every order of the four grids with its
# send (`assembly --size`, October - `last` after August - September), the daily klines from 1 October, `dec28` reads the periods
# and the sticks off them. Computes nothing. usage (srv): read.sh <first> <last>      (after run.sh walk and bars.sh)
set -euo pipefail
. "$(dirname "$0")/env.sh"
D=$S/all; Q=/tmp/tk1125-site/site; AS=/tmp/tk1125-exam2/B/new
cd "${W:?}"; rm -rf size read; mkdir -p read plain
s=$(date +%s); ram 10
$BIN/alpha-look assembly --bars $W/m42 --size --size-flight 4 --site 4 3 2 1 --quotes $Q/quotes-augsep.tsv $D/quotes-oct.tsv \
  --range /data/tk1125/augsep 2026-08-01 2026-09-30 $AS 0 0 0 \
  --range $R 2026-10-01 $L $D 0 0 0 --tape $STORE --threads 4 --out $W/size > size.log 2>&1 || { tail -8 size.log; exit 1; }
grep '^still-short' size.log | sort -u > read/still-short.tsv || true
wall size
$BIN/dec28 book $FD $LD v4 size/4 0.3333333333333333 $D/sn/p0/fills.tsv:7101 read
$BIN/dec28 book $FD $LD v1 size/1 0.5 $D/sn/p0/fills.tsv:3404 read
for b in 2 3; do $BIN/dec28 book $FD $LD v$b size/$b 0.5 $D/sn/p0/fills.tsv:7101 read; done
cp $R/list/days.tsv plain/days.tsv; cp $R/ctx-db/2026-12/ticks.tsv plain/ticks-2026-12.tsv; cp $D/sn/p0/blow-orders.tsv plain/blow-orders-p0.tsv
# the contracts of the run before (those gone since October too) and of the new days
tail -n +2 $PREV/plain/daily.tsv | cut -f1 | sort -u > names-before.txt
python3 -I $GLUE/daily.py names-before.txt cov/names.txt plain/daily.tsv $L
$BIN/dec28 sticks $FD $LD $R/ctx-db $R/list/days.tsv plain/daily.tsv $D/sn/p0/blow-orders.tsv 7101 read
wall read
