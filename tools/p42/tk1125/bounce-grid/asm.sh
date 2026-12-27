#!/bin/bash
# Glue: TK-1125, the assembly's lots of live and of the limit 0.05 % short, at 4 and 8 ms (`kb/task/TK-1125/bounce-grid.md`): copies the
# cells this page quotes, walks them through the assembly's warm store (read only), reads the rows and the touch test. No engine run.
# Computes nothing: `alpha-look bounce-grid` does.
# usage: asm.sh <fj|oct> lots | read | touch          (`lots` once their `wall <range> warm-books` is out; `touch` needs EnvironmentFile)
set -euo pipefail
export LC_ALL=C
R=$1; STAGE=$2
P=/data/tk1125/bounce-grid; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a; A=/dev/shm/tk1125-assembly/$R
KEPT="1504 3404 3408 7101 7108"; GRIDS="0 500 250 750"
case $R in
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; D="--from 2026-02-01 --to 2026-07-31"; G="--gate 2141.191 1119.75 68.059" ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; L=/data/tk1125/line-wait; D="--from 2026-10-01 --to 2026-12-18"
    G="--gate 954.357 406.25 52.408 --charge-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 --charge-walk $L/walk.tsv --charge-cell 504" ;;
  *) echo "range: fj | oct"; exit 2 ;;
esac
K=$P/lots/$R; B=/dev/shm/tk1125-bounce-grid/books
runs="--runs $K/sn/p0 $K/sn/p500 $K/sn/p250 $K/sn/p750"
look() { $P/alpha-look bounce-grid --dir $N $D $runs --tape /data/p42-tk599/tick-store --threads 6 "$@"; }
cd $P
s=$(date +%s)
case $STAGE in
  lots)
    for p in $GRIDS; do
      mkdir -p $K/sn/p$p
      for f in $A/sn/p$p/*.tsv; do
        at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
        awk -F'\t' -v c=$at -v k="$KEPT" 'BEGIN{n=split(k,x," "); for(i=1;i<=n;i++) keep[x[i]]=1} NR==1 || ($c in keep)' $f > $K/sn/p$p/${f##*/}
      done
    done
    $NEW book walk --beyond-after --fills $K/sn/p0/fills.tsv $K/sn/p500/fills.tsv $K/sn/p250/fills.tsv $K/sn/p750/fills.tsv --store $A/store --stored-only --threads 3 --out $K/walk.tsv > $K/walk.summary 2> $K/walk.err ||
      { tail -20 $K/walk.err; exit 1; }
    for c in 1504 3404; do
      a=$(awk -F'\t' -v c=$c 'BEGIN{OFS="\t"} NR>1 && $2==c{$17=""; print}' $K/walk.tsv | sort | md5sum | cut -c1-32); b=$(awk -F'\t' -v c=$c 'BEGIN{OFS="\t"} NR>1 && $2==c{$17=""; print}' $N/walk-news.tsv | sort | md5sum | cut -c1-32)
      echo "walk rows of $c but the age of the book: $([ $a = $b ] && echo equal || echo DIFFER) to the look's ($(awk -F'\t' -v c=$c 'NR>1 && $2==c' $K/walk.tsv | wc -l) / $(awk -F'\t' -v c=$c 'NR>1 && $2==c' $N/walk-news.tsv | wc -l))"
    done
    du -sh $K ;;
  read)
    look $G --walk $K/walk.tsv --cell 7101:2:-0.05 --out $P/asm-$R ;;
  touch)
    # order cell, near cell ("-" = the orders' own touches only), out
    for x in "3404 7101 touch4-$R" "3408 7108 touch8-$R" "7101 - touchnear-$R"; do
      set -- $x
      near=; [ $2 = - ] || near="--near $2 --walk $K/walk.tsv $G --cell 7101:2:-0.05 7108:2:-0.05 3408:2:0"
      echo "== $3: orders $1"
      look --stage touch --order-cell $1 --out $P/$3 > /dev/null
      mkdir -p $B
      $NEW book warm --list $P/$3/moments.tsv --store $B --warm-min 90 --threads 4 > $P/$3/warm.tsv 2> $P/$3/warm.err || { tail -20 $P/$3/warm.err; exit 1; }
      look --stage touch --order-cell $1 --books $B $near --out $P/$3
      [ $2 = - ] || cat $P/$3/three.tsv
    done ;;
  *) echo "stage: lots | read | touch"; exit 2 ;;
esac
echo "wall $R asm-$STAGE $(( $(date +%s) - s )) s" | tee -a $P/wall.tsv
echo DONE
