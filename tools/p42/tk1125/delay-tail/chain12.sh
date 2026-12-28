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
echo CHAIN-DONE
