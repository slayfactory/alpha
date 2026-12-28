#!/bin/bash
# Glue: TK-1125 H-623, after the engine passes: the exit news, the walk of the later sales, the tables. Computes nothing.
# usage: reader.sh <k: the last engine pass> <gate|news|walk|tables>...   Cells 3<b><ff> of the engine become 8<b><ff> after the
# exit news; 1504 (the exit-without-a-book charge) is H-621's new-rule 4 ms live cell.
set -euo pipefail
export LC_ALL=C
K=$1; shift
W=/tmp/tk1125-es; H=/tmp/tk1125-po; TICKS=/data/p42-tk599/tick-store
LOOK=$W/bin/alpha-look; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
GRIDS="0 500 250 750"
CELLS="3104 3108 3204 3208 3304 3306 3308 3404 3408 3502 3503 3504 3506 3508"
bounce() { case ${1:1:1} in 1) echo 0.5 ;; 2) echo 0.75 ;; 3) echo 1 ;; 4) echo 1.5 ;; 5) echo 2 ;; esac; }
flight() { echo $((10#${1:2:2})); }
range() {
  R=$1
  case $R in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31 ;;
    oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18 ;;
  esac
  S=$W/$R; V=$S/v
}
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s"; }
# the rows of a tsv without its `cell` column
body() { awk -F'\t' -v c=$2 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") at=i; if(!at) at=1; next} $at==c{$at=""; print}' OFS='\t' "$1" | md5sum | cut -c1-32; }
same() { # <label> <file a> <cell a> <file b> <cell b>
  local a=$(body $2 $3) b=$(body $4 $5)
  echo "gate $1: $([ $a = $b ] && echo equal || echo DIFFER) ($(awk -F'\t' -v c=$3 '$1==c' $2 | wc -l) / $(awk -F'\t' -v c=$5 '$1==c' $4 | wc -l))"
}

for STAGE in "$@"; do
  for R in oct fj; do
    range $R
    if [ $STAGE = gate ]; then
      # the engine's lots at 2 % against H-621's last pass with the same list
      for p in $GRIDS; do
        same "engine $R p$p 4ms" $S/pass$K/p$p/fills.tsv 3504 $H/$R/run4b/p$p/fills.tsv 9101
        same "engine $R p$p 8ms" $S/pass$K/p$p/fills.tsv 3508 $H/$R/run8b/p$p/fills.tsv 9108
      done
    elif [ $STAGE = news ]; then
      s=$(date +%s); rm -rf $V; mkdir -p $V
      copies=; for c in $CELLS; do f=$(flight $c); copies="$copies --cell 8${c:1}:$c:$f:$f"; done
      (cd $V && $NEW book stop-news --run $S/pass$K/p0 $S/pass$K/p500 $S/pass$K/p250 $S/pass$K/p750 $copies --ticks $TICKS --out sn --threads 6 > stop-news.tsv)
      for p in $GRIDS; do
        for x in $V/sn/p$p/*.tsv; do
          at=$(head -1 $x | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
          awk -F'\t' -v c=$at 'NR==1 || substr($c,1,1)=="8"' $x > $x.part; mv $x.part $x
          y=$H/$R/new4/sn/p$p/${x##*/}
          [ "$(head -1 $x)" = "$(head -1 $y)" ] || { echo "header differs: $x $y"; exit 1; }
          awk -F'\t' -v c=$at 'NR>1 && $c==1504' $y >> $x
        done
        same "news $R p$p 4ms" $V/sn/p$p/fills.tsv 8504 $H/$R/new4/sn/p$p/fills.tsv 7101
        same "news $R p$p 8ms" $V/sn/p$p/fills.tsv 8508 $H/$R/new8/sn/p$p/fills.tsv 7108
      done
      wall news
    elif [ $STAGE = walk ]; then
      s=$(date +%s); cd $V
      [ -d $S/books ] || cp -a /dev/shm/tk1125-assembly/$R/store $S/books
      ln -sfn $S/books store
      awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
      $NEW book warm --list exits.tsv --store $S/books --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
      awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
      $NEW book warm --list sends.tsv --store $S/books --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
      wall warm; s=$(date +%s)
      variants=; for c in $CELLS; do variants="$variants 8${c:1}:$(flight $c):$(bounce $c)"; done
      $LOOK assembly --range $N $FROM $TO $V 0 0 0 --variants $variants --gaps --no-crossing-ok --tape $TICKS --out $V/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
      wall gaps; s=$(date +%s)
      pids=
      for p in $GRIDS; do
        $NEW book walk --beyond-after --fills in/p$p/fills.tsv --store store --stored-only \
          --stop-at 0,2,3,4,6,8,16,104,106,108,112,116,132 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
          --grid-mo 0:125,250:187,500:0,750:62 --threads 2 --out walk-p$p.tsv > walk-p$p.summary 2> walk-p$p.err &
        pids="$pids $!"
      done
      for x in $pids; do wait $x || { tail -5 walk-p*.err; exit 1; }; done
      head -1 walk-p0.tsv > walk.tsv
      for p in $GRIDS; do
        [ "$(head -1 walk-p$p.tsv)" = "$(head -1 walk.tsv)" ] || { echo "walk headers differ: p$p"; exit 1; }
        tail -n +2 walk-p$p.tsv >> walk.tsv; rm walk-p$p.tsv
      done
      wc -l walk.tsv; wall walk
    fi
  done
  if [ $STAGE = tables ]; then
    s=$(date +%s); R=both; pids=
    # one reading a delay: every row is set beside the 2 % of its own delay
    for f in 4 8 2 3 6; do
      ranges=; variants=
      for r in fj oct; do
        range $r
        for c in $CELLS; do
          [ $(flight $c) = $f ] || continue
          ranges="$ranges --range $N $FROM $TO $V 0 0 0"; variants="$variants 8${c:1}:$f:$(bounce $c)"
        done
      done
      mkdir -p $W/t$f
      $LOOK assembly $ranges --variants $variants --tape $TICKS --threads 2 --out $W/t$f > $W/t$f/run.log 2>&1 &
      pids="$pids $!"
    done
    for x in $pids; do wait $x || { for l in $W/t*/run.log; do echo "== $l"; tail -n 3 $l; done; exit 1; }; done
    wall tables
  fi
done
echo DONE
