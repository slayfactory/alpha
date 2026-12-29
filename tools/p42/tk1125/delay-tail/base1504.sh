#!/bin/bash
# Glue: TK-1125 H-636, on srv: the road reader charges a lot without a book from the engine's base cell 1504, which the second
# pass does not carry. Appends 1504's stored rows (the same engine, `gate1504 equal` in the first pass) to <new7>'s `sn/` and
# its walked lots (walked at the same delays in <four7>) to <new7>'s `walk.tsv`. Computes nothing.
# usage: base1504.sh <fj|oct>
set -euo pipefail
export LC_ALL=C
R=$1; N=/tmp/tk1125-dt7/$R/new7; O=/tmp/tk1125-po/$R/new4; F=/tmp/tk1125-dt7/$R/four7
for p in 0 250 500 750; do
  for f in $N/sn/p$p/*.tsv; do
    name=${f##*/}
    [ "$(head -1 $f)" = "$(head -1 $O/sn/p$p/$name)" ] || { echo "$R p$p $name: heads differ"; exit 1; }
    at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
    [ $(awk -F'\t' -v c=$at 'NR>1 && $c==1504' $f | wc -l) = 0 ] || continue
    awk -F'\t' -v c=$at 'NR>1 && $c==1504' $O/sn/p$p/$name >> $f
  done
done
[ "$(head -1 $N/walk.tsv)" = "$(head -1 $F/walk.tsv)" ] || { echo "$R walk heads differ"; exit 1; }
if [ $(awk -F'\t' 'NR>1 && $2==1504' $N/walk.tsv | wc -l) = 0 ]; then awk -F'\t' 'NR>1 && $2==1504' $F/walk.tsv >> $N/walk.tsv; fi
echo "1504 $R: fills $(cat $N/sn/p0/fills.tsv | awk -F'\t' '$1==1504' | wc -l), walked $(awk -F'\t' 'NR>1 && $2==1504' $N/walk.tsv | wc -l)"
