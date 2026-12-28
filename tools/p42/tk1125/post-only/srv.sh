#!/bin/bash
# Glue: TK-1125 H-621 (`kb/task/TK-1125/post-only.md`), the server side. Computes nothing: the engine and the readers do. Work in
# /tmp/tk1125-po (tmpfs), logs and the small results in /data/tk1125/post-only.
# usage: srv.sh engine <fj|oct> <4|8> [crossed-file] | news <fj|oct> <4|8> <off|new> | walk <fj|oct> <4|8> | list <fj|oct> <4|8>
#   systemd-run --unit=tk1125-po-<x> --collect -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash .../srv.sh engine fj 4
# Engine cells: 1504 live and 6101 the limit 0.05 % short under the stored rule (the gate), 2504 and 9101 the same with bx=4 (post-only
# refused by the quote alone). 8 ms: 1808 / 6108, 2808 / 9108.
set -euo pipefail
export LC_ALL=C
STAGE=$1; R=$2; F=${3:-4}
W=/tmp/tk1125-po; P=/data/tk1125/post-only; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
ENGINE=$W/bin/alpha-wickentry; LOOK=$W/bin/alpha-look; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
case $R in
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31
    BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31 ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18
    BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 ;;
  *) echo "range: fj | oct"; exit 2 ;;
esac
case $F in
  4) OFFS="1504 6101"; NEWS="2504:1504 9101:6101"; COPIES="3404:1504:4:4 7101:6101:4:4"; KEPT="1504 3404 7101" ;;
  8) OFFS="1808 6108"; NEWS="2808:1808 9108:6108"; COPIES="3408:1808:8:8 7108:6108:8:8"; KEPT="3408 7108" ;;
  *) echo "flight: 4 | 8"; exit 2 ;;
esac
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
  # a second pass with the list runs the new cells alone
    for p in $GRIDS; do
    room; G=$S/run$F${CROSSED:+b}/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v offs="$OFFS" -v news="$NEWS" -v f="$F" -v gate="${CROSSED:+no}" 'BEGIN{OFS="\t"}
      function cell(id, bx, off,   k, q) { $0=row; k=$3; q=$4
        if (off) { if (sub(/;bb=/, ";bo=-0.05;bb=", k)+sub(/;bb=/, ";bo=-0.05;bb=", q)!=2) exit 1 }
        if (f!=4) { if (sub(/;bf=4;/, ";bf=" f ";", k)+sub(/;ml=4;/, ";ml=" f ";", k)+sub(/;bf=4;/, ";bf=" f ";", q)+sub(/;ml=4;/, ";ml=" f ";", q)!=4) exit 1 }
        if (bx) { if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1 }
        $1=id; $3=k; $4=q; $7="po-" id; print }
      NR==1{print} $1==1504{row=$0; split(offs,o," "); split(news,n," ")
        if (gate=="") { if (o[1]==1504) print row; else cell(o[1],0,0); cell(o[2],0,1) }
        split(n[1],a,":"); cell(a[1],1,0); split(n[2],b,":"); cell(b[1],1,1) }' $N/run/p$p/cells.in > $G/cells.in
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays $([ -n "$CROSSED" ] && echo "--crossed-file $CROSSED" || echo --crossed-first-pass) --timeout-s 1800 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; p42_lock_release; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall engine-p$p
    if [ -z "$CROSSED" ] && [ $F = 4 ]; then
      a=$(awk -F'\t' 'NR==1||$1==1504' $G/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' 'NR==1||$1==1504' $N/run/p$p/fills.tsv | md5sum | cut -c1-32)
      echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER)"
      [ $a = $b ] || { p42_lock_release; exit 1; }
    fi
    echo "grid $p lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
  done
  p42_lock_release
elif [ "$STAGE" = news ]; then
  # `off`: the stored rule's cells, copied and compared with the assembly's stored lots. `new`: bx=4 under the stored ids.
  KIND=$4; cd $S; room; s=$(date +%s)
  if [ $KIND = off ]; then
    split_run run$F off$F/run $OFFS
  else
    split_run run$F${5:+b} new$F/run $NEWS
  fi
  cells=; for c in $COPIES; do cells="$cells --cell $c"; done
  cd $KIND$F
  $NEW book stop-news --run run/p0 run/p500 run/p250 run/p750 $cells --ticks $TICKS --out sn --threads 6 > stop-news.tsv
  for p in $GRIDS; do
    for f in sn/p$p/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at -v k="$KEPT" 'BEGIN{n=split(k,x," "); for(i=1;i<=n;i++) keep[x[i]]=1} NR==1 || ($c in keep)' $f > $f.part; mv $f.part $f
    done
  done
  if [ $KIND = off ]; then
    for p in $GRIDS; do
      for c in $COPIES; do c=${c%%:*}
        a=$(awk -F'\t' -v c=$c 'NR>1 && $1==c' sn/p$p/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' -v c=$c 'NR>1 && $1==c' /data/tk1125/assembly/lots/$R/p$p/fills.tsv | md5sum | cut -c1-32)
        echo "gate $R grid $p cell $c: $([ $a = $b ] && echo equal || echo DIFFER) ($(awk -F'\t' -v c=$c 'NR>1 && $1==c' sn/p$p/fills.tsv | wc -l) / $(awk -F'\t' -v c=$c 'NR>1 && $1==c' /data/tk1125/assembly/lots/$R/p$p/fills.tsv | wc -l)) lots"
      done
    done
  fi
  wall stop-news-$KIND
elif [ "$STAGE" = walk ]; then
  # the new rule's lots walked through the books: the assembly's warm store, copied, plus the new exits and sends
  D4=$S/new$F; cd $D4; room; s=$(date +%s)
  [ -d store ] || cp -a /dev/shm/tk1125-assembly/$R/store store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  cat warm.tsv
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  $NEW book warm --list sends.tsv --store store --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  cat warm-sends.tsv; wall warm
  s=$(date +%s)
  $LOOK assembly --range $N $FROM $TO $PWD 0 0 0 --gaps --tape $TICKS --out $D4/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
  $NEW book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only \
    --stop-at 0,4,8,16,108,116,132 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
  wall walk
elif [ "$STAGE" = list ]; then
  # the sends of the new cells the best quote crosses (`--stage crossed`), from the run's own orders
  case $F in 4) cells="2504:2:0 9101:2:-0.05" ;; 8) cells="2808:2:0 9108:2:-0.05" ;; esac
  O=$S/crossed$F; B=$S/books; mkdir -p $O; s=$(date +%s); RUNDIR=$S/run$F${4:+b}
  [ -d $B ] || cp -a /dev/shm/tk1125-assembly/$R/store $B
  look() { $LOOK bounce-grid --stage crossed --dir $N $D --runs $RUNDIR/p0 $RUNDIR/p500 $RUNDIR/p250 $RUNDIR/p750 --cell $cells --tape $TICKS --out $O "$@"; }
  look
  $NEW book warm --list $O/moments.tsv --store $B --warm-min 90 --threads 6 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
  cat $O/warm.tsv
  look --books $B
  wc -l $O/crossed.tsv
  wall crossed
else
  echo "stage: engine | news | walk | list"; exit 2
fi
echo DONE
