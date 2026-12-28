#!/bin/bash
# Glue: TK-1125 H-636, the 12 ms cell from the first engine pass to its walked lots: H-621's `post-only/final.sh` with the first
# pass in front. usage: chain12.sh
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-dt12; S=/tmp/tk1125-br/srv12.sh; O=$W/log
for R in oct fj; do
  bash $S engine $R 12
done
for R in oct fj; do
  bash $S list $R 12
  cp $W/$R/crossed12/crossed.tsv $W/$R/list1-12.tsv; cp $W/$R/crossed12/counts.tsv $O/counts1-12-$R.tsv
done
for R in oct fj; do
  bash $S engine $R 12 $W/$R/list1-12.tsv
  bash $S list $R 12 b
  cp $W/$R/crossed12/crossed.tsv $W/$R/list2-12.tsv; cp $W/$R/crossed12/counts.tsv $O/counts2-12-$R.tsv
  n=$(grep -vc '^#' $W/$R/list1-12.tsv); new=$(comm -13 <(sort $W/$R/list1-12.tsv) <(sort $W/$R/list2-12.tsv) | wc -l)
  echo "NEW-SENDS 12 ms $R: list $n, second pass new $new"
  if [ $((new * 10)) -gt $n ]; then
    sort -u $W/$R/list1-12.tsv $W/$R/list2-12.tsv > $W/$R/list3-12.tsv
    bash $S engine $R 12 $W/$R/list3-12.tsv
    bash $S list $R 12 b
    cp $W/$R/crossed12/counts.tsv $O/counts3-12-$R.tsv
    echo "NEW-SENDS 12 ms $R: third pass new $(comm -13 <(sort $W/$R/list3-12.tsv) <(sort $W/$R/crossed12/crossed.tsv) | wc -l)"
  fi
  bash $S news $R 12 new b
  bash $S walk $R 12
done
# the stored pass's 4 ms lots walked at 12 ms too, into its own directory: the exits of a 4 ms lot read at 12
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
for R in oct fj; do
  H=/tmp/tk1125-po/$R/new4; D=$W/$R/four12; mkdir -p $D
  [ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }
  ln -sfn $H/sn $D/sn; ln -sfn $H/store $D/store
  ( cd $H && $NEW book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only \
    --stop-at 0,4,8,12,16,24,108,116,124,132 --ticks /data/p42-tk599/tick-store --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out $D/walk.tsv ) > $D/walk.summary 2> $D/walk.err || { tail -20 $D/walk.err; exit 1; }
  echo "walked four12 $R"
done
echo CHAIN-DONE
