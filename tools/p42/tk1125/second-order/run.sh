#!/bin/bash
# Glue: TK-1125 H-632 (`kb/task/TK-1125/second-order.md`), the passes on srv. Computes nothing: the binaries do. All outputs in
# /tmp/tk1125-so (tmpfs); the first orders' runs and lots are H-621's in /tmp/tk1125-po (read only).
# The LIST files are the ones H-621's stored raw runs were made with: a third pass ran for February - July at 4 ms alone.
# usage: run.sh <4|8> <gen|judge|news|walk|tables> [fj oct]   ; GRIDS="0" = one grid (the first reading)
# Second cells: 92<f><k> as built, 93<f><k> after the exit news (f = 0 at 4 ms, 8 at 8 ms; k = 1 row A, 2 row B, 3 control (b)).
set -euo pipefail
export LC_ALL=C
F=$1; STAGE=$2; shift 2; RANGES=${*:-fj oct}
GRIDS=${GRIDS:-0 250 500 750}
W=/tmp/tk1125-so; H=/tmp/tk1125-po; TICKS=/data/p42-tk599/tick-store
GEN=$W/bin/alpha-wickentry; LOOK=$W/bin/alpha-look; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
ROWS="a b c"; [ -n "${ONLY:-}" ] && ROWS=$ONLY
case $F in
  4) B=0; RAW=9101; FIRST=7101; LIST_fj=list3-4.h.tsv; LIST_oct=list1-4.h.tsv; RUN=run4b; NEWS=new4 ;;
  8) B=8; RAW=9108; FIRST=7108; LIST_fj=list1-8.h.tsv; LIST_oct=list1-8.h.tsv; RUN=run8b; NEWS=new8c ;;
  *) echo "flight: 4 | 8"; exit 2 ;;
esac
num() { case $1 in a) echo 1 ;; b) echo 2 ;; c) echo 3 ;; esac; }
range() {
  R=$1
  case $R in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31; LIST=$LIST_fj ;;
    oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18; LIST=$LIST_oct ;;
    *) echo "range: fj | oct"; exit 2 ;;
  esac
  S=$W/$R$F; mkdir -p $S
}
room() { [ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 3000 ] || { echo "STOP: under 3000 MB on /tmp"; exit 1; }; }
wall() { echo "wall $R $F $1 $(( $(date +%s) - s )) s"; }
# `generate <out> <crossed list>`
generate() {
  local raw= news= rows=
  for p in $GRIDS; do raw="$raw $H/$R/$RUN/p$p"; news="$news $H/$R/$NEWS/sn/p$p"; done
  for k in $ROWS; do rows="$rows 92$B$(num $k):$k"; done
  $GEN book second-orders --raw $raw --news $news --raw-cell $RAW --news-cell $FIRST --row $rows --from $FROM --to $TO \
    --crossed $2 --ticks $N/ctx-db --tape $TICKS --threads 4 --out $1
}

# `tables_args <range...>`: the reader's words: the first lots as stored, the second orders' walked lots beside
tables_args() {
  local first= second= fates= cells= save=${R:-}
  for r in "$@"; do
    range $r
    first="$first --range $N $FROM $TO $H/$r/$NEWS 0 0 0"
    second="$second --second-range $N $FROM $TO $S/v 0 0 0"
    fates="$fates $S/gen2"
  done
  [ -n "$save" ] && range $save
  for k in $ROWS; do
    case $k in a) l=A ;; b) l=B ;; c) l=C ;; esac
    cells="$cells 93$B$(num $k):92$B$(num $k):$l"
  done
  echo "$first $second --second-fates $fates --second-cells $cells --flights $F"
}

for r in $RANGES; do
  range $r; room; s=$(date +%s)
  case $STAGE in
    gen)
      # the first pass lists no second send; the gate on the stored first lots is in gate.tsv
      rm -rf $S/gen1; generate $S/gen1 $H/$R/$LIST
      [ "$(wc -l < $S/gen1/gate.tsv)" = 1 ] || { echo "GATE: $(($(wc -l < $S/gen1/gate.tsv) - 1)) lines differ"; head -6 $S/gen1/gate.tsv; exit 1; }
      wall gen ;;
    judge)
      # the second sends the quote or a later taker crosses, then the pass again with them
      O=$S/judge; rm -rf $O; mkdir -p $O; [ -d $W/$R-books ] || cp -a $H/$R/new4/store $W/$R-books
      cells=; for k in $ROWS; do cells="$cells 92$B$(num $k):2:-0.05"; done
      runs=; for p in $GRIDS; do runs="$runs $S/gen1/p$p"; done
      look() { $LOOK bounce-grid --stage crossed --dir $N --from $FROM --to $TO --runs $runs --cell $cells --tape $TICKS --out $O "$@"; }
      look > $O/look1.log
      $NEW book warm --list $O/moments.tsv --store $W/$R-books --warm-min 90 --threads 4 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
      look --books $W/$R-books > $O/look2.log
      cat $O/counts.tsv
      cat $H/$R/$LIST $O/crossed.tsv > $S/list2.tsv
      rm -rf $S/gen2; generate $S/gen2 $S/list2.tsv
      [ "$(wc -l < $S/gen2/gate.tsv)" = 1 ] || { echo "GATE: gen2 differs"; exit 1; }
      wall judge ;;
    news)
      V=$S/v; rm -rf $V; mkdir -p $V
      copies=; for k in $ROWS; do copies="$copies --cell 93$B$(num $k):92$B$(num $k):$F:$F"; done
      runs=; for p in $GRIDS; do runs="$runs $S/gen2/p$p"; done
      (cd $V && $NEW book stop-news --run $runs $copies --ticks $TICKS --out sn --threads 4 > stop-news.tsv)
      for p in $GRIDS; do
        for x in $V/sn/p$p/*.tsv; do
          at=$(head -1 $x | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
          awk -F'\t' -v c=$at 'NR==1 || substr($c,1,2)=="93"' $x > $x.part; mv $x.part $x
          # the lots whose walked exits charge an exit without a book: H-621's new-rule 4 ms live cell
          y=$H/$R/new4/sn/p$p/${x##*/}
          [ -f $y ] || continue
          [ "$(head -1 $x)" = "$(head -1 $y)" ] || { echo "header differs: $x $y"; exit 1; }
          awk -F'\t' -v c=$at 'NR>1 && $c==1504' $y >> $x
        done
      done
      wall news ;;
    walk)
      V=$S/v; cd $V; ln -sfn $W/$R-books store
      awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
      $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 4 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
      awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
      $NEW book warm --list sends.tsv --store store --warm-min 90 --threads 4 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
      wall warm; s=$(date +%s)
      $LOOK assembly $(tables_args $R) --tape $TICKS --threads 4 --gaps --no-crossing-ok --out $V/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
      wall gaps; s=$(date +%s)
      pids=
      for p in $GRIDS; do
        case $p in 0) mo=125 ;; 250) mo=187 ;; 500) mo=0 ;; 750) mo=62 ;; esac
        $NEW book walk --beyond-after --fills in/p$p/fills.tsv --store store --stored-only \
          --stop-at 0,2,3,4,6,8,16,104,106,108,112,116,132 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
          --grid-mo 0:125,250:187,500:0,750:62 --threads 1 --out walk-p$p.tsv > walk-p$p.summary 2> walk-p$p.err &
        pids="$pids $!"
      done
      for x in $pids; do wait $x || { tail -5 walk-p*.err; exit 1; }; done
      first=1
      for p in $GRIDS; do
        if [ $first = 1 ]; then cp walk-p$p.tsv walk.tsv; first=0; else
          [ "$(head -1 walk-p$p.tsv)" = "$(head -1 walk.tsv)" ] || { echo "walk headers differ: p$p"; exit 1; }
          tail -n +2 walk-p$p.tsv >> walk.tsv; fi
        rm walk-p$p.tsv
      done
      wc -l walk.tsv; wall walk; cd $W ;;
    tables) : ;;
    *) echo "stage: gen | judge | news | walk | tables"; exit 2 ;;
  esac
done

if [ $STAGE = tables ]; then
  s=$(date +%s); R="$RANGES"; O=$W/out$F; mkdir -p $O
  $LOOK assembly $(tables_args $RANGES) --tape $TICKS --threads 4 --out $O > $O/run.log 2>&1 || { tail -20 $O/run.log; exit 1; }
  wall tables
  cat $O/verdict.tsv
fi
