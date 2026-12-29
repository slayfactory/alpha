#!/bin/bash
# Glue: TK-1125 H-636 (`kb/task/TK-1125/delay-tail.md`), on srv: the 7 and 12 ms cells of one engine pass, the repaired post-only
# rule of H-621, lists, news, walk. The stored pass's binaries and book stores are read and copied only. Computes nothing.
# usage: srv7.sh engine <fj|oct> 7 [crossed-file] | news <fj|oct> 7 | walk <fj|oct> 7 | list <fj|oct> 7 [b]
set -euo pipefail
export LC_ALL=C
STAGE=$1; R=$2; F=${3:-4}
PO=/tmp/tk1125-po; W=/tmp/tk1125-dt7; P=$W/log; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
ENGINE=/tmp/tk1125-br/bin-engine/alpha-wickentry; LOOK=/tmp/tk1125-br/bin-road3/alpha-look; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
case $R in
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31
    BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31 ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18
    BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 ;;
  *) echo "range: fj | oct"; exit 2 ;;
esac
case $F in
  7) ;;
  *) echo "the delay argument is 7 (it runs the 7 and the 12 ms cells together)"; exit 2 ;;
esac
# engine cells, repaired post-only rule: 2507 version 1's order, 9107 version 4's, 9707 the same on a 3 % blow (7 ms);
# 2512 / 9112 the 12 ms twins. `cell(id, near, blow 3 %, delay)` from the stored cell 1504's row.
CELLS="2507 9107 9707 2512 9112"
CROSSED_CELLS="2507:2:0 9107:2:-0.05 9707:2:-0.05 2512:2:0 9112:2:-0.05"
# 7117: 7107 with no wait for the news of the fill (critic 29.12, section 8: the news counted once after a fill)
COPIES="3407:2507:7:7 7107:9107:7:7 7117:9107:0:7 3707:9707:7:7 3412:2512:12:12 7112:9112:12:12"
KEPT="3407 7107 7117 3707 3412 7112"
D="--from $FROM --to $TO"
S=$W/$R; GRIDS="0 500 250 750"
mkdir -p $S $P
wall() { echo "wall $R $F $1 $(( $(date +%s) - s )) s" | tee -a $P/wall.tsv; }
room() { [ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }; }
# `split <from dir> <to dir> <cell:as ...>`: the rows of these cells, renamed, of every tsv of a run
split_run() {
  local from=$1 to=$2; shift 2
  for p in $GRIDS; do
    mkdir -p $to/p$p
    for f in $from/p$p/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at -v k="$*" 'BEGIN{OFS="\t"; n=split(k,x," "); for(i=1;i<=n;i++){split(x[i],y,":"); as[y[1]]=(y[2]==""?y[1]:y[2])}}
        NR==1{print; next} ($c in as){if(as[$c]!=$c) $c=as[$c]; print}' $f > $to/p$p/${f##*/}
    done
  done
}

if [ "$STAGE" = engine ]; then
  CROSSED=${4:-}
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  for p in $GRIDS; do
    room; G=$S/run$F${CROSSED:+b}/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v ids="$CELLS" -v gate="${CROSSED:+no}" 'BEGIN{OFS="\t"}
      function cell(id,   near, small, f, k, q) { $0=row; k=$3; q=$4
        near = substr(id,1,1)=="9"; small = substr(id,2,1)=="7"; f = substr(id,3,2)+0
        if (near && sub(/;bb=2;/, ";bo=-0.05;bb=2;", k)+sub(/;bb=2;/, ";bo=-0.05;bb=2;", q)!=2) exit 1
        if (small && sub(/;be=5;/, ";be=3;", k)+sub(/;be=5;/, ";be=3;", q)!=2) exit 1
        if (sub(/;bf=4;/, ";bf=" f ";", k)+sub(/;ml=4;/, ";ml=" f ";", k)+sub(/;bf=4;/, ";bf=" f ";", q)+sub(/;ml=4;/, ";ml=" f ";", q)!=4) exit 1
        if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
        $1=id; $3=k; $4=q; $7="dt-" id; print }
      NR==1{print} $1==1504{row=$0; if (gate=="") print row; n=split(ids, c, " "); for(i=1;i<=n;i++) cell(c[i])}' $N/run/p$p/cells.in > $G/cells.in
    [ $(wc -l < $G/cells.in) = $([ -z "$CROSSED" ] && echo 7 || echo 6) ] || { echo "cells.in: $(wc -l < $G/cells.in) lines"; p42_lock_release; exit 1; }
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays $([ -n "$CROSSED" ] && echo "--crossed-file $CROSSED" || echo --crossed-first-pass) --timeout-s 3600 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; p42_lock_release; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall engine-p$p
    if [ -z "$CROSSED" ]; then
      a=$(awk -F'\t' 'NR==1||$1==1504' $G/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' 'NR==1||$1==1504' $N/run/p$p/fills.tsv | md5sum | cut -c1-32)
      echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER)"
      [ $a = $b ] || { p42_lock_release; exit 1; }
    fi
    echo "grid $p lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
  done
  p42_lock_release
elif [ "$STAGE" = news ]; then
  # the list stages of this range are over: their books (some 900 MB of /tmp) are not read again
  KIND=new; cd $S; rm -rf $S/books; room; s=$(date +%s)
  split_run run${F}b new$F/run $CELLS
  cells=; for c in $COPIES; do cells="$cells --cell $c"; done
  cd $KIND$F
  $NEW book stop-news --run run/p0 run/p500 run/p250 run/p750 $cells --ticks $TICKS --out sn --threads 6 > stop-news.tsv
  for p in $GRIDS; do
    for f in sn/p$p/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at -v k="$KEPT" 'BEGIN{n=split(k,x," "); for(i=1;i<=n;i++) keep[x[i]]=1} NR==1 || ($c in keep)' $f > $f.part; mv $f.part $f
    done
  done
  wall stop-news-$KIND
elif [ "$STAGE" = walk ]; then
  # the new rule's lots walked through the books: the assembly's warm store, copied, plus the new exits and sends
  D4=$S/new$F; cd $D4; room; s=$(date +%s)
  [ -d store ] || cp -a $PO/$R/new4/store store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  cat warm.tsv
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  $NEW book warm --list sends.tsv --store store --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  cat warm-sends.tsv; wall warm
  # never over a finished walk
  if [ -s walk.tsv ]; then echo "walk $R: walked already"; exit 0; fi
  s=$(date +%s)
  $LOOK assembly --range $N $FROM $TO $PWD 0 0 0 --gaps --variants 3407:7:2 7107:7:2 7117:7:2 3707:7:2 3412:12:2 7112:12:2 --tape $TICKS --out $D4/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
  $NEW book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only \
    --stop-at 0,4,7,8,12,14,16,24,108,114,116,124,132 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out walk.tsv.new > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
  mv walk.tsv.new walk.tsv
  wall walk
elif [ "$STAGE" = list ]; then
  # the sends of the new cells the best quote crosses (`--stage crossed`), from the run's own orders
  cells="$CROSSED_CELLS"
  O=$S/crossed$F; B=$S/books; mkdir -p $O; s=$(date +%s); RUNDIR=$S/run$F${4:+b}
  [ -d $B ] || cp -a $PO/$R/books $B
  look() { $LOOK bounce-grid --stage crossed --dir $N $D --runs $RUNDIR/p0 $RUNDIR/p500 $RUNDIR/p250 $RUNDIR/p750 --cell $cells --tape $TICKS --out $O "$@"; }
  # SKIP_WARM=1: the moments are listed and their books already stored (a stopped stage resumed)
  [ -n "${SKIP_WARM:-}" ] || {
  look
  $NEW book warm --list $O/moments.tsv --store $B --warm-min 90 --threads 6 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
  cat $O/warm.tsv
  }
  look --books $B
  wc -l $O/crossed.tsv
  wall crossed
else
  echo "stage: engine | news | walk | list"; exit 2
fi
echo DONE
