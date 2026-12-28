#!/bin/bash
# Glue (TK-1125 H-624): `book walk --quotes` of the 8 ms lots' two cells, as site-sets/srv.sh walks the 4 ms ones.
set -euo pipefail
export LC_ALL=C
O=/tmp/tk1125-size/q8; mkdir -p $O; PO=/tmp/tk1125-po
for R in fj oct; do
  cd $PO/$R/new8
  s=$(date +%s)
  nice -n 10 /tmp/tk1125-site/bin/alpha-wickentry book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --cells 3408,7108 --store store --stored-only \
    --stop-at 8,116 --ticks /data/p42-tk599/tick-store --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 2 --out $O/walk-$R.tsv --quotes $O/quotes-$R.tsv > $O/walk-$R.summary 2> $O/walk-$R.err || { grep -m3 -iE 'error|no tape|exit on|panic' $O/walk-$R.err; exit 1; }
  pick() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2==3408||$2==7108{print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort | md5sum | cut -c1-32; }
  a=$(pick $O/walk-$R.tsv); b=$(pick walk.tsv)
  echo "walk $R: cells 3408 and 7108 $([ $a = $b ] && echo equal || echo DIFFER) to the pass's walk, $(( $(date +%s) - s )) s, quotes $(wc -l < $O/quotes-$R.tsv)"
done
echo DONE
