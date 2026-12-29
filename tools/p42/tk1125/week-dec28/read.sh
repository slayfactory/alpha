#!/bin/bash
# Glue: TK-1125 26 - 28.12, items 3 and 4 of `week-dec28.md`: the site's reader writes every order of the four grids with its send
# (`assembly --size`, October - December after August - September, whose price steps it remembers, as the page counts), `dec28` reads the periods and the sticks off them. Computes nothing.
# usage: read.sh      (after run.sh walk and bars.sh)
set -euo pipefail
export LC_ALL=C
W=/dev/shm/tk1125-dec28; R=$W/range; D=$W/pass/all; STORE=$W/store; LOOK=$W/bin/alpha-look
Q=/tmp/tk1125-site/site; AS=/tmp/tk1125-exam2/B/new
cd $W; rm -rf size read; mkdir -p read plain
s=$(date +%s)
while [ "$(free -g | awk '/^Mem/{print $7}')" -lt 8 ]; do sleep 30; done
$LOOK assembly --bars $W/m42 --size --size-flight 4 --site 4 3 2 1 --quotes $Q/quotes-augsep.tsv $D/quotes-oct.tsv \
  --range /data/tk1125/augsep 2026-08-01 2026-09-30 $AS 0 0 0 \
  --range $R 2026-10-01 2026-12-28 $D 0 0 0 --tape $STORE --threads 4 --out $W/size > size.log 2>&1 || { tail -8 size.log; exit 1; }
grep '^still-short' size.log | sort -u > read/still-short.tsv || true
echo "size $(( $(date +%s) - s )) s"
$W/bin/dec28 book v4 size/4 0.3333333333333333 $D/sn/p0/fills.tsv:7101 read
$W/bin/dec28 book v1 size/1 0.5 $D/sn/p0/fills.tsv:3404 read
for b in 2 3; do $W/bin/dec28 book v$b size/$b 0.5 $D/sn/p0/fills.tsv:7101 read; done
cp $R/list/days.tsv plain/days.tsv; cp $R/ctx-db/2026-12/ticks.tsv plain/ticks-2026-12.tsv; cp $D/sn/p0/blow-orders.tsv plain/blow-orders-p0.tsv
$W/bin/dec28 sticks $R/ctx-db $R/list/days.tsv plain/daily.tsv $D/sn/p0/blow-orders.tsv 7101 read
echo "read $(( $(date +%s) - s )) s"
