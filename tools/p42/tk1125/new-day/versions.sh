#!/bin/bash
# Glue: TK-1125 new-day chain, versions 1 - 4 by the page's counter from 1 February to `last`, under the launch brake: the size
# plan's files of all three ranges, then `dec28 year` (whole, December to `last`, `last` alone, every month) ->
# W/rows/out/v<b>-year.tsv. Needs the walk and the bars of `day.sh`; nothing of the stick rows. usage (srv): versions.sh <first> <last>
set -euo pipefail
. "$(dirname "$0")/env.sh"
O=$W/rows; mkdir -p $O/out; s=$(date +%s)
N=/data/tk1125/newdays; Q=/tmp/tk1125-site/site; FJ=/tmp/tk1125-po/fj/new4; AS=/tmp/tk1125-exam2/B/new
rm -rf $O/size; ram 16
(cd $W && $BIN/alpha-look assembly --bars $W/m42 --size --size-flight 4 --site 4 3 2 1 --quotes $Q/quotes-fj.tsv $Q/quotes-augsep.tsv $S/all/quotes-oct.tsv \
  --range $N/2026-02-01_2026-07-31 2026-02-01 2026-07-31 $FJ 0 0 0 --range /data/tk1125/augsep 2026-08-01 2026-09-30 $AS 0 0 0 \
  --range $R 2026-10-01 $L $S/all 0 0 0 --tape $STORE --threads 4 --out $O/size) > $O/size.log 2>&1 || { tail -8 $O/size.log; exit 1; }
for b in 1 2 3 4; do half=0.5; [ $b = 4 ] && half=0.3333333333333333; $BIN/dec28 year $FD $LD v$b $O/size/$b $half $O/out; done
wall versions
