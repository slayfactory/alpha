#!/bin/bash
# Glue: TK-1125 H-607 / H-608 (`kb/task/TK-1125/bounce-grid.md`), the server side. Computes nothing: the frozen engine and readers of
# the honest look do. Run files in /dev/shm, launcher and logs in /data/tk1125/bounce-grid.
# usage: srv.sh engine <fj|oct> [spec file] | walk <fj|oct>
#   systemd-run --unit=tk1125-bgrid-engine --collect -p MemoryMax=20G bash /data/tk1125/bounce-grid/srv.sh engine oct
#   systemd-run --unit=tk1125-bgrid-walk --collect -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash .../srv.sh walk oct
# A spec file holds lines `id bounce offset` (new cells); without it the page's 29 cells.
set -euo pipefail
export LC_ALL=C
STAGE=$1; R=$2; SPECFILE=${3:-}
P=/data/tk1125/bounce-grid; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
# the engine of PS-1515 (commit 8cbdf80ab): the look's one refuses `bo` under zero. Its cell 1504 is gated against the stored fills below
ENGINE=/data/tk1125/short/alpha-wickentry.86e118ae
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
case $R in
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31
    BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31 ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm
    BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 ;;
  *) echo "range: fj | oct"; exit 2 ;;
esac
S=/dev/shm/tk1125-bounce-grid/$R${SPECFILE:+-2}
GRIDS="0 500 250 750"
TABLES="fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv"
free_mb() { df --output=avail -BM /dev/shm | tail -1 | tr -dc 0-9; }
need() { [ "$(free_mb)" -ge 1500 ] || { echo "STOP: $(free_mb) MB free on /dev/shm, under 1500"; exit 1; }; }
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s" | tee -a $P/wall.tsv; }
files="$(sha256sum $ENGINE | cut -c1-64) $(sha256sum $NEW | cut -c1-64)"
[ "$files" = '869d31f819b4e4b6a874363dd5eb515010db6a5e426d67e7af52910d458602eb 493146eca16e467727087a172b4774bb0de5c97a7d08efcad558866fe0b8fb5d' ] ||
  { echo "not the look's engine or reader"; exit 1; }
spec() { # id:bounce:offset of every new cell
  if [ -n "$SPECFILE" ]; then awk 'NF==3{printf "%s:%s:%s ", $1, $2, $3}' "$SPECFILE"; return; fi
  local i=6000 b o
  for b in 1 1.2 1.4 1.6 1.8 2.2 2.5 3; do i=$((i + 1)); printf '%s:%s:0 ' $i $b; done
  for o in -1.5 -1 -0.7 -0.5 -0.3 -0.15 0.15 0.3 0.5; do i=$((i + 1)); printf '%s:2:%s ' $i $o; done
  for b in 1 1.5 3; do for o in -0.7 -0.5 -0.3 0.3; do i=$((i + 1)); printf '%s:%s:%s ' $i $b $o; done; done
}
SPEC="$(spec)"
mkdir -p $S $P
cd $S

if [ "$STAGE" = engine ]; then
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  for p in $GRIDS; do
    need; G=$S/run/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(spec, c, " ");
      for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=$3; q=$4;
        if(x[2]!="2"){a=sub(/;bb=2;/, ";bb=" x[2] ";", k)+sub(/;bb=2;/, ";bb=" x[2] ";", q); if(a!=2) exit 1}
        if(x[3]!="0"){a=sub(/;bb=/, ";bo=" x[3] ";bb=", k)+sub(/;bb=/, ";bo=" x[3] ";bb=", q); if(a!=2) exit 1}
        $1=x[1]; $3=k; $4=q; $7="bg-b" x[2] "-o" x[3]; print}}' $N/run/p$p/cells.in > $G/cells.in
    [ "$(wc -l < $G/cells.in)" -eq $(( $(echo $SPEC | wc -w) + 2 )) ]
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $G > $G/stdout.json 2> $G/stderr.log &
    e=$!
    while kill -0 $e 2>/dev/null; do
      [ "$(free_mb)" -ge 1024 ] || { kill $e; echo "stopped: $(free_mb) MB free in /dev/shm"; p42_lock_release; exit 1; }
      sleep 3
    done
    wait $e || { tail -5 $G/stderr.log; p42_lock_release; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall engine-p$p
    a=$(awk -F'\t' 'NR==1||$1==1504' $G/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' 'NR==1||$1==1504' $N/run/p$p/fills.tsv | md5sum | cut -c1-32)
    echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER) lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
    [ $a = $b ] || { p42_lock_release; exit 1; }
  done
  p42_lock_release
  du -sh $S
elif [ "$STAGE" = walk ]; then
  need; s=$(date +%s)
  cells="--cell 3404:1504:4:4"; kept="1504 3404"
  for c in $SPEC; do id=${c%%:*}; cells="$cells --cell $((id + 1000)):$id:4:4"; kept="$kept $((id + 1000))"; done
  $NEW book stop-news --run run/p0 run/p500 run/p250 run/p750 $cells --ticks $TICKS --out sn --threads 6 > stop-news.tsv
  for p in $GRIDS; do
    for f in sn/p$p/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at -v k="$kept" 'BEGIN{n=split(k,x," "); for(i=1;i<=n;i++) keep[x[i]]=1} NR==1 || ($c in keep)' $f > $f.part; mv $f.part $f
    done
  done
  rm -rf run/p*/fills-parts.tsv
  wall stop-news
  need; s=$(date +%s)
  [ -d store ] || cp -as $N/warm-store store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  cat warm.tsv; wall warm-books
  need; s=$(date +%s)
  $NEW book walk --beyond-after --fills sn/p0/fills.tsv sn/p500/fills.tsv sn/p250/fills.tsv sn/p750/fills.tsv --store store --stored-only --threads 3 --out walk.tsv > walk.summary 2> walk.err ||
    { tail -20 walk.err; exit 1; }
  wall walk
  for c in 1504 3404; do
    a=$(awk -F'\t' -v c=$c 'BEGIN{OFS="\t"} NR>1 && $2==c{$17=""; print}' walk.tsv | sort | md5sum | cut -c1-32); b=$(awk -F'\t' -v c=$c 'BEGIN{OFS="\t"} NR>1 && $2==c{$17=""; print}' $N/walk-news.tsv | sort | md5sum | cut -c1-32)
    echo "walk rows of $c but the age of the book: $([ $a = $b ] && echo equal || echo DIFFER) to the look's ($(awk -F'\t' -v c=$c 'NR>1 && $2==c' walk.tsv | wc -l) / $(awk -F'\t' -v c=$c 'NR>1 && $2==c' $N/walk-news.tsv | wc -l))"
  done
  du -sh $S
else
  echo "stage: engine | walk"; exit 2
fi
echo DONE
