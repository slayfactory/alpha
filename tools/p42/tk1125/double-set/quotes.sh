#!/bin/bash
# Glue: TK-1125 H-639 item 7: the books at the exits of version 4's lots (`book walk --quotes`, stored books, no engine pass),
# the four cells of the roads in one walk a range; the walk's own prices are checked against the run's walk.tsv.
# usage: quotes.sh [fj oct]
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-dset; Q=$W/q; TICKS=/data/p42-tk599/tick-store
mkdir -p $Q
for R in ${@:-oct fj}; do
  s=$(date +%s); cd $W/$R/v
  /tmp/tk1125-site/bin/alpha-wickentry book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv \
    --cells 7103,8504,8506,8508 --store store --stored-only --stop-at 3,4,6,8,106,108,112,116 --ticks $TICKS \
    --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" --grid-mo 0:125,250:187,500:0,750:62 --threads 3 \
    --out $Q/walk-$R.tsv --quotes $Q/quotes-v4-$R.tsv > $Q/$R.summary 2> $Q/$R.err || { echo FAIL $R; tail -5 $Q/$R.err; exit 1; }
  pick() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2~/^(7103|8504|8506|8508)$/{print $2,$3,$5,$8,$10,$h["real_px"],$h["own_px"]}' $1 | sort | md5sum | cut -c1-32; }
  a=$(pick $Q/walk-$R.tsv); b=$(pick walk.tsv)
  echo "$R walk $([ $a = $b ] && echo equal || echo DIFFER) quotes $(wc -l < $Q/quotes-v4-$R.tsv) wall $(( $(date +%s) - s )) s"
done
echo DONE
