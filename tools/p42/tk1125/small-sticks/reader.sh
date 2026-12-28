#!/bin/bash
# Glue: TK-1125 H-633, after the engine passes: the gates, the exit news, the walk of the later sales, the count, the bar, the
# tables. Computes nothing. Cells 3<x> of the engine become 8<x> after the exit news. Version 4's lots are H-623's stored ones
# (`/tmp/tk1125-es/<range>/v`, cells 8504 / 8506 / 8508); 1504 (the exit-without-a-book charge) is H-621's.
# RANGES="oct" reads one range alone (gate, news, walk); FLIGHTS="4 6 8" for count, bar, tables, fast (4 alone without it). <look> = the alpha-look of this branch. usage: reader.sh <look> <k: the last engine pass> <gate|news|walk|count|bar|tables|fast>...
set -euo pipefail
export LC_ALL=C
LOOK=$1; K=$2; shift 2
W=/tmp/tk1125-ss; ES=/tmp/tk1125-es; H=/tmp/tk1125-po; TICKS=/data/p42-tk599/tick-store
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
GRIDS="0 500 250 750"
CELLS="3504 3704 3706 3708"
range() {
  R=$1
  case $R in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31 ;;
    oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18 ;;
  esac
  S=$W/$R; V=$S/v
}
flight() { echo $((10#${1:2:2})); }
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s"; }
room() { [ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }; }
# the rows of a tsv of one cell, without the `cell` column
body() { awk -F'\t' -v c=$2 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") at=i; if(!at) at=1; next} $at==c{$at=""; print}' OFS='\t' "$1" | md5sum | cut -c1-32; }
same() { # <label> <file a> <cell a> <file b> <cell b>
  local a=$(body $2 $3) b=$(body $4 $5)
  echo "gate $1: $([ $a = $b ] && echo equal || echo DIFFER) ($(awk -F'\t' -v c=$3 '$1==c' $2 | wc -l) / $(awk -F'\t' -v c=$5 '$1==c' $4 | wc -l))"
}

for STAGE in "$@"; do
  if [ $STAGE = count ] || [ $STAGE = bar ] || [ $STAGE = tables ] || [ $STAGE = fast ]; then
    # the ranges of one run: both together (the bar needs the two); `fast` one range at a time (it also holds each lot at three sizes)
    sets="fj,oct"; [ $STAGE = fast ] && sets="fj oct"
    for set in $sets; do
      s=$(date +%s); R=$set
      A=; B=
      for r in ${set/,/ }; do range $r; A="$A --range $N $FROM $TO $ES/$R/v 0 0 0"; B="$B --second-range $N $FROM $TO $V 0 0 0"; done
      R=$set
      # one flight a run: every cell is held in memory with its lots' prints (about 3 GB a cell of S on February - July)
      for F in ${FLIGHTS:-4}; do
        O=$W/out-$STAGE-$F; [ $STAGE = fast ] && O=$O-$set; mkdir -p $O
        $LOOK assembly $A $B --sticks $STAGE --stick-cells $F:850$F:870$F --tape $TICKS --threads 4 --out $O > $O/run.log 2>&1 || { tail -20 $O/run.log; exit 1; }
        wall $STAGE-$F
      done
    done
    continue
  fi
  for R in ${RANGES:-oct fj}; do
    range $R
    if [ $STAGE = gate ]; then
      for p in $GRIDS; do same "engine $R p$p 4ms" $S/pass$K/p$p/fills.tsv 3504 $H/$R/run4b/p$p/fills.tsv 9101; done
    elif [ $STAGE = news ]; then
      s=$(date +%s); room; rm -rf $V; mkdir -p $V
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
        same "news $R p$p 4ms against H-621" $V/sn/p$p/fills.tsv 8504 $H/$R/new4/sn/p$p/fills.tsv 7101
        same "news $R p$p 4ms against the stored version 4 lots" $V/sn/p$p/fills.tsv 8504 $ES/$R/v/sn/p$p/fills.tsv 8504
      done
      wall news
    elif [ $STAGE = walk ]; then
      s=$(date +%s); room; cd $V
      # its own store (the judge of a later pass may be writing $S/books): a copy of it, the range's store without one
      [ -d $S/books-read ] || cp -a $([ -d $S/books ] && echo $S/books || echo /dev/shm/tk1125-assembly/$R/store) $S/books-read
      ln -sfn $S/books-read store
      awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
      $NEW book warm --list exits.tsv --store $S/books-read --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
      awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
      $NEW book warm --list sends.tsv --store $S/books-read --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
      wall warm; s=$(date +%s); room
      variants=; for c in $CELLS; do variants="$variants 8${c:1}:$(flight $c):2"; done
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
done
echo DONE
