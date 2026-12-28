#!/bin/bash
# Glue: TK-1125 H-621, the final crossed list (quote or seen): list 1 from the first pass, one more engine pass, its own new sends
# judged and counted (a third pass only if they are more than a tenth of the first list), then the lots. usage: final.sh <4|8>
set -euo pipefail
export LC_ALL=C
F=$1; W=/tmp/tk1125-po; S=$W/src/tools/p42/tk1125/post-only/srv.sh; O=/data/tk1125/post-only
for R in oct fj; do
  bash $S list $R $F
  cp $W/$R/crossed$F/crossed.tsv $W/$R/list1-$F.tsv; cp $W/$R/crossed$F/counts.tsv $O/counts1-$F-$R.tsv
done
for R in oct fj; do
  bash $S engine $R $F $W/$R/list1-$F.tsv
  bash $S list $R $F b
  cp $W/$R/crossed$F/crossed.tsv $W/$R/list2-$F.tsv; cp $W/$R/crossed$F/counts.tsv $O/counts2-$F-$R.tsv
  n=$(grep -vc '^#' $W/$R/list1-$F.tsv); new=$(comm -13 <(sort $W/$R/list1-$F.tsv) <(sort $W/$R/list2-$F.tsv) | wc -l)
  echo "NEW-SENDS $F ms $R: list $n, second pass new $new"
  if [ $((new * 10)) -gt $n ]; then
    sort -u $W/$R/list1-$F.tsv $W/$R/list2-$F.tsv > $W/$R/list3-$F.tsv
    bash $S engine $R $F $W/$R/list3-$F.tsv
    bash $S list $R $F b
    cp $W/$R/crossed$F/counts.tsv $O/counts3-$F-$R.tsv
    echo "NEW-SENDS $F ms $R: third pass new $(comm -13 <(sort $W/$R/list3-$F.tsv) <(sort $W/$R/crossed$F/crossed.tsv) | wc -l)"
  fi
  bash $S news $R $F new b
  bash $S walk $R $F
done
echo CHAIN-DONE
