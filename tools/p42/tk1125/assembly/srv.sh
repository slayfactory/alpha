#!/bin/bash
# Glue: TK-1125 H-616 (`kb/task/TK-1125/assembly.md`), the server side. Computes nothing: the frozen engine and readers of the honest
# look do. Run files and the added books in /dev/shm, launcher, logs and tables in /data/tk1125/assembly.
# usage: srv.sh engine <fj|oct> | walk <fj|oct>   (`walk` after `alpha-look assembly --gaps` wrote $S/in)
#   systemd-run --unit=tk1125-asm-engine --collect -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash .../srv.sh engine fj
set -euo pipefail
export LC_ALL=C
STAGE=$1; R=$2
P=/data/tk1125/assembly; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
# the engine of PS-1515 (commit 8cbdf80ab, the one bounce-grid used) with one key added, `tc=1`: an order standing at the extreme also
# fills on a print at its price (`kb/task/TK-1125/assembly/engine-touch.patch`); cell 1504 must still give the stored fills
ENGINE=/data/tk1125/assembly/alpha-wickentry.touch
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
case $R in
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31
    BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31 ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm
    BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 ;;
  *) echo "range: fj | oct"; exit 2 ;;
esac
S=/dev/shm/tk1125-assembly/$R
GRIDS="0 500 250 750"
# engine cells: id:offset:flight[:touch] (offset 0 = live's limit; 1504 itself is kept as the gate)
SPEC="1808:0:8 1816:0:16 6101:-0.05:4 6108:-0.05:8 6116:-0.05:16 6201:0:4:1 6208:0:8:1 6301:-0.05:4:1 6308:-0.05:8:1"
# one-clock copies: dest:source:news:flight
COPIES="3404:1504:4:4 3408:1808:8:8 3416:1816:16:16 7101:6101:4:4 7108:6108:8:8 7116:6116:16:16 7201:6201:4:4 7208:6208:8:8 7301:6301:4:4 7308:6308:8:8"
KEPT="1504 3404 3408 3416 7101 7108 7116 7201 7208 7301 7308"
free_mb() { df --output=avail -BM /dev/shm | tail -1 | tr -dc 0-9; }
need() { [ "$(free_mb)" -ge 1500 ] || { echo "STOP: $(free_mb) MB free on /dev/shm, under 1500"; exit 1; }; }
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s" | tee -a $P/wall.tsv; }
files="$(sha256sum $ENGINE | cut -c1-64) $(sha256sum $NEW | cut -c1-64)"
[ "$files" = '2014f1025426da856b31629f4edfefb366a556d199e6c1faf3945002f6534dcd 493146eca16e467727087a172b4774bb0de5c97a7d08efcad558866fe0b8fb5d' ] ||
  { echo "not the bounce-grid engine or the look's reader"; exit 1; }
mkdir -p $S $P
cd $S

if [ "$STAGE" = engine ]; then
  while systemctl list-units --no-legend --state=active,activating 'tk1125-split-*' | grep -q .; do sleep 60; done
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  for p in $GRIDS; do
    need; G=$S/run/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(spec, c, " ");
      for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=$3; q=$4;
        if(x[2]!="0"){a=sub(/;bb=/, ";bo=" x[2] ";bb=", k)+sub(/;bb=/, ";bo=" x[2] ";bb=", q); if(a!=2) exit 1}
        if(x[3]!="4"){a=sub(/;bf=4;/, ";bf=" x[3] ";", k)+sub(/;ml=4;/, ";ml=" x[3] ";", k)+sub(/;bf=4;/, ";bf=" x[3] ";", q)+sub(/;ml=4;/, ";ml=" x[3] ";", q); if(a!=4) exit 1}
        if(x[4]=="1"){a=sub(/;bb=/, ";tc=1;bb=", k)+sub(/;bb=/, ";tc=1;bb=", q); if(a!=2) exit 1}
        $1=x[1]; $3=k; $4=q; $7="asm-o" x[2] "-" x[3] "ms" (x[4]=="1" ? "-touch" : ""); print}}' $N/run/p$p/cells.in > $G/cells.in
    [ "$(wc -l < $G/cells.in)" -eq $(( $(echo $SPEC | wc -w) + 2 )) ]
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; p42_lock_release; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall engine-p$p
    a=$(awk -F'\t' 'NR==1||$1==1504' $G/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' 'NR==1||$1==1504' $N/run/p$p/fills.tsv | md5sum | cut -c1-32)
    echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER) lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
    [ $a = $b ] || { p42_lock_release; exit 1; }
  done
  p42_lock_release
  need; s=$(date +%s)
  cells=; for c in $COPIES; do cells="$cells --cell $c"; done
  $NEW book stop-news --run run/p0 run/p500 run/p250 run/p750 $cells --ticks $TICKS --out sn --threads 6 > stop-news.tsv
  for p in $GRIDS; do
    for f in sn/p$p/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at -v k="$KEPT" 'BEGIN{n=split(k,x," "); for(i=1;i<=n;i++) keep[x[i]]=1} NR==1 || ($c in keep)' $f > $f.part; mv $f.part $f
    done
  done
  rm -rf run
  # the lots and orders of every cell stay on disk (the near-limit reading takes them for its queue count)
  for p in $GRIDS; do mkdir -p $P/lots/$R/p$p; cp sn/p$p/*.tsv $P/lots/$R/p$p/; done
  wall stop-news
  need; s=$(date +%s)
  [ -d store ] || cp -as $N/warm-store store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  cat warm.tsv; wall warm-books
  # the size asks the book before each send: windows the exits do not cover
  s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  $NEW book warm --list sends.tsv --store store --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  cat warm-sends.tsv; wall warm-sends
  du -sh $S
elif [ "$STAGE" = walk ]; then
  need; s=$(date +%s)
  # every stopped lot also sold 0, f and 100 + 2 f ms after its trigger (the limit at the stop, then the market), f = 4 / 8 / 16
  $NEW book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only \
    --stop-at 0,4,8,16,108,116,132 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
  wall walk
  cp walk.tsv $P/lots/$R/walk.tsv
  for c in 1504 3404; do
    a=$(awk -F'\t' -v c=$c 'BEGIN{OFS="\t"} NR==1{for(i=1;i<=NF;i++) if($i=="beyond_after") n=i; next} $2==c{NF=n; $6=""; $7=""; $17=""; print}' walk.tsv | sort | md5sum | cut -c1-32)
    b=$(awk -F'\t' -v c=$c 'BEGIN{OFS="\t"} NR==1{for(i=1;i<=NF;i++) if($i=="beyond_after") n=i; next} $2==c{NF=n; $6=""; $7=""; $17=""; print}' $N/walk-news.tsv | sort | md5sum | cut -c1-32)
    echo "walk rows of $c but pos, lot and the age of the book: $([ $a = $b ] && echo equal || echo DIFFER) to the look's ($(awk -F'\t' -v c=$c 'NR>1 && $2==c' walk.tsv | wc -l) / $(awk -F'\t' -v c=$c 'NR>1 && $2==c' $N/walk-news.tsv | wc -l))"
  done
  du -sh $S
else
  echo "stage: engine | walk"; exit 2
fi
echo DONE
