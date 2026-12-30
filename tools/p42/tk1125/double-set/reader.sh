#!/bin/bash
# Glue: TK-1125 H-639, after the engine passes: the gates, the exit news, the lots of H-633 (S at 4 / 6 / 8 ms) and of the
# neighbour run (version 4 at 3 ms) beside the new ones, one walk of the later sales over all of them, the tables. Computes
# nothing. usage: reader.sh <look of this branch> <k: the last engine pass> <gate|news|walk|count|base|double|join|cap|h642|months>...
set -euo pipefail
export LC_ALL=C
LOOK=$1; K=$2; shift 2
W=/tmp/tk1125-dset; SS=/tmp/tk1125-ss; H=/tmp/tk1125-po; NB=$W/nb/d23; TICKS=/data/p42-tk599/tick-store
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
GRIDS="0 500 250 750"
NEWCELLS="3504 3506 3508 3703"
range() {
  R=$1
  case $R in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31 ;;
    oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18 ;;
  esac
  S=$W/$R; V=$S/v
}
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s"; }
room() { [ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 3000 ] || { echo "STOP: under 3000 MB on /tmp"; exit 1; }; }
body() { awk -F'\t' -v c=$2 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") at=i; if(!at) at=1; next} $at==c{$at=""; print}' OFS='\t' "$1" | md5sum | cut -c1-32; }
same() { # <label> <file a> <cell a> <file b> <cell b>
  local a=$(body $2 $3) b=$(body $4 $5)
  echo "gate $1: $([ $a = $b ] && echo equal || echo DIFFER) ($(awk -F'\t' -v c=$3 '$1==c' $2 | wc -l) / $(awk -F'\t' -v c=$5 '$1==c' $4 | wc -l))"
}
column() { head -1 $1 | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'; }

for STAGE in "$@"; do
  if [ $STAGE = count ] || [ $STAGE = base ] || [ $STAGE = double ] || [ $STAGE = join ] || [ $STAGE = cap ] || [ $STAGE = h642 ] || [ $STAGE = months ]; then
    # `count` and `base` (the 4 ms rows and the stresses) read H-633's stored 4 ms lots, no new cell; `double` (3 ms and as
    # in life) reads the new ones; `join` = items 6 - 8, all roads, with the books of `quotes.sh`. A range a run (every cell is held in memory with its lots' prints), `count` both at once
    sets="${RANGES:-oct fj}"; [ $STAGE = count ] && sets="fj,oct"
    for set in $sets; do
      s=$(date +%s); A=; B=; clocks="4:8504:8704"; O=$W/out-$STAGE
      for r in ${set/,/ }; do
        range $r
        [ $STAGE = double ] || [ $STAGE = join ] || [ $STAGE = cap ] || [ $STAGE = h642 ] || [ $STAGE = months ] || V=$SS/$r/v
        A="$A --range $N $FROM $TO $V 0 0 0"; B="$B --second-range $N $FROM $TO $V 0 0 0"
      done
      name=double; Q=
      [ $STAGE != join ] || { name=double-join; Q="--quotes $W/q/quotes-v4-$set.tsv"; }
      [ $STAGE != cap ] || { name=double-cap; Q="--quotes $W/q/quotes-v4-$set.tsv"; }
      [ $STAGE != h642 ] || { name=double-h642; Q="--quotes $W/q/quotes-v4-$set.tsv"; }
      [ $STAGE != months ] || { name=double-months; Q="--quotes $W/q/quotes-v4-$set.tsv"; }
      [ $STAGE != count ] || name=double-count
      [ $STAGE != double ] && [ $STAGE != join ] && [ $STAGE != cap ] && [ $STAGE != h642 ] || clocks="3:7103:8703 4:8504:8704 6:8506:8706 8:8508:8708"
      [ $STAGE != months ] || clocks="4:8504:8704"
      [ $STAGE = count ] || O=$O-$set
      mkdir -p $O; R=$set
      $LOOK assembly $A $B --sticks $name --stick-cells $clocks $Q --tape $TICKS --threads 8 --out $O > $O/run.log 2>&1 || { tail -20 $O/run.log; exit 1; }
      wall $STAGE
    done
    continue
  fi
  for R in ${RANGES:-oct fj}; do
    range $R
    if [ $STAGE = gate ]; then
      for p in $GRIDS; do same "engine $R p$p 4ms against H-633's version 4" $S/pass$K/p$p/fills.tsv 3504 $SS/$R/pass2/p$p/fills.tsv 3504; done
    elif [ $STAGE = news ]; then
      s=$(date +%s); room; rm -rf $V; mkdir -p $V
      copies=; for c in $NEWCELLS; do f=$((10#${c:2:2})); copies="$copies --cell 8${c:1}:$c:$f:$f"; done
      (cd $V && $NEW book stop-news --run $S/pass$K/p0 $S/pass$K/p500 $S/pass$K/p250 $S/pass$K/p750 $copies --ticks $TICKS --out sn --threads 6 > stop-news.tsv)
      for p in $GRIDS; do
        same "news $R p$p 4ms against H-633's version 4 lots" $V/sn/p$p/fills.tsv 8504 $SS/$R/v/sn/p$p/fills.tsv 8504
        for x in $V/sn/p$p/*.tsv; do
          at=$(column $x); at=${at:-1}; n=${x##*/}
          awk -F'\t' -v c=$at 'NR==1 || substr($c,1,1)=="8"' $x > $x.part; mv $x.part $x
          # H-621's exit-without-a-book charge (1504), H-633's S (87xx), the neighbour run's version 4 at 3 ms (7103)
          for from in "$H/$R/new4/sn/p$p/$n|^1504$" "$SS/$R/v/sn/p$p/$n|^87" "$NB/$R/ms3/sn/p$p/$n|^7103$"; do
            y=${from%|*}; want=${from#*|}
            [ "$(head -1 $x)" = "$(head -1 $y)" ] || { echo "header differs: $x $y"; exit 1; }
            yat=$(column $y); yat=${yat:-1}
            awk -F'\t' -v c=$yat -v w="$want" 'NR>1 && $c ~ w' $y >> $x
          done
        done
      done
      wall news
    elif [ $STAGE = walk ]; then
      s=$(date +%s); room; cd $V
      [ -d $S/books-read ] || cp -a /dev/shm/tk1125-assembly/$R/store $S/books-read
      ln -sfn $S/books-read store
      awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
      $NEW book warm --list exits.tsv --store $S/books-read --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
      awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
      $NEW book warm --list sends.tsv --store $S/books-read --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
      wall warm; s=$(date +%s); room
      variants=; for c in 7103:3 8504:4 8506:6 8508:8 8703:3 8704:4 8706:6 8708:8; do variants="$variants $c:2"; done
      $LOOK assembly --range $N $FROM $TO $V 0 0 0 --variants $variants --gaps --no-crossing-ok --tape $TICKS --out $V/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
      wall gaps; s=$(date +%s)
      pids=
      for p in $GRIDS; do
        $NEW book walk --beyond-after --fills in/p$p/fills.tsv --store store --stored-only \
          --stop-at 0,2,3,4,6,8,16,103,104,106,108,112,116,132 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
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
