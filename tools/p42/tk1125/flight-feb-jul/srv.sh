#!/bin/bash
# Glue: TK-1125, the flight curve on 1 February - 31 July 2026 (`kb/task/TK-1125/flight-feb-jul.md`). Computes nothing: the frozen engine
# and the readers of the honest look do (`tools/p42/tk1125/new-days/srv.sh`), over its context, its books and its charge pool.
# usage: srv.sh engine | read   (`kb/task/TK-1125/flight-feb-jul/counts.rs` is copied into the work dir before `read`)
#   systemd-run --unit=tk1125-flight-engine --collect -p MemoryMax=20G bash /data/tk1125/flight-feb-jul/srv.sh engine
#   systemd-run --unit=tk1125-flight-read --collect -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash .../srv.sh read
set -euo pipefail
export LC_ALL=C
STAGE=$1
P=/data/tk1125/flight-feb-jul; N=/data/tk1125/newdays/2026-02-01_2026-07-31; OPEN=/data/tk1125/newdays/open.ok
FROM=2026-02-01; TO=2026-07-31
ENGINE=/data/tk1125/thin-window/alpha-wickentry.1ac79503
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
TICKS=/data/p42-tk599/tick-store; A=/data/tk1125/all-coins
BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31
GRIDS="0 500 250 750"
TABLES="fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv"
# new engine cells: id:life:flight (life w = as live). The 2 ms live (9402), 4 ms live (1504) and 4 ms 1 s (9430) are the look's own
SPEC="2005:w:5 2006:w:6 1808:w:8 3755:1000:5 3765:1000:6 3785:1000:8"
# one-clock copies: dest:source:news:flight
COPIES="3402:9402:2:2 3404:1504:4:4 3405:2005:5:5 3406:2006:6:6 3408:1808:8:8 4404:9430:4:4 4405:3755:5:5 4406:3765:6:6 4408:3785:8:8"
KEPT="1504 3402 3404 3405 3406 3408 4404 4405 4406 4408"
need() { local free; free=$(df --output=avail -BM /data | tail -1 | tr -dc 0-9); [ "$free" -ge 2000 ] || { echo "STOP: $free MB free on /, under 2000"; exit 1; }; }
wall() { echo "wall $1 $(( $(date +%s) - s )) s" | tee -a $P/wall.tsv; }
files="$(sha256sum $ENGINE | cut -c1-64) $(sha256sum $NEW | cut -c1-64)"
[ "$files" = 'ae7a1d0a047cc9955ebde5f325d5d675c99d656d62da9170e40ea3f9960c6b3c 493146eca16e467727087a172b4774bb0de5c97a7d08efcad558866fe0b8fb5d' ] ||
  { echo "not the look's engine or reader"; exit 1; }
cd $P

if [ "$STAGE" = engine ]; then
  : > wall.tsv
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  for p in $GRIDS; do
    need; G=$P/run/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(spec, c, " ");
      for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=$3; q=$4;
        if(x[2]!="w"){a=sub(/;bl=w;/, ";bl=" x[2] ";", k)+sub(/;bl=w;/, ";bl=" x[2] ";", q); if(a!=2) exit 1}
        if(x[3]!=4){a=sub(/;bf=4;/, ";bf=" x[3] ";", k)+sub(/;ml=4;/, ";ml=" x[3] ";", k)+sub(/;bf=4;/, ";bf=" x[3] ";", q)+sub(/;ml=4;/, ";ml=" x[3] ";", q); if(a!=4) exit 1}
        $1=x[1]; $3=k; $4=q; $7="ff-bl" x[2] "-" x[3] "ms"; print}}' $N/run/p$p/cells.in > $G/cells.in
    [ "$(wc -l < $G/cells.in)" -eq 8 ]
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall engine-p$p
    a=$(awk -F'\t' 'NR==1||$1==1504' $G/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' 'NR==1||$1==1504' $N/run/p$p/fills.tsv | md5sum | cut -c1-32)
    echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER)"
    [ $a = $b ] || { p42_lock_release; exit 1; }
  done
  p42_lock_release
  du -sh $P
elif [ "$STAGE" = read ]; then
  need
  # the look's cells and the new ones in one runs directory a grid, then one clock at every flight
  s=$(date +%s)
  for p in $GRIDS; do
    mkdir -p in/p$p
    for f in $TABLES; do
      a=$N/run/p$p/$f; b=run/p$p/$f
      [ -f $b ] || continue
      [ "$(head -1 $a)" = "$(head -1 $b)" ] || { echo "p$p $f: another head"; exit 1; }
      at=$(head -1 $a | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      { awk -F'\t' -v c=$at 'NR==1 || $c==1504 || $c==9402 || $c==9430' $a; awk -F'\t' -v c=$at 'NR>1 && $c!=1504' $b; } > in/p$p/$f
    done
  done
  cells=; for c in $COPIES; do cells="$cells --cell $c"; done
  $NEW book stop-news --run in/p0 in/p500 in/p250 in/p750 $cells --ticks $TICKS --out sn --threads 6 > stop-news.tsv
  rm -rf in
  for p in $GRIDS; do
    for f in sn/p$p/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at -v k="$KEPT" 'BEGIN{n=split(k,x," "); for(i=1;i<=n;i++) keep[x[i]]=1} NR==1 || ($c in keep)' $f > $f.part; mv $f.part $f
    done
  done
  wall stop-news
  # books: the look's warm store as links (a rebuilt hour replaces its link by a rename, the look's file is never written)
  need; s=$(date +%s)
  [ -d store ] || cp -as $N/warm-store store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 12 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  cat warm.tsv; wall warm-books
  need; s=$(date +%s)
  $NEW book walk --beyond-after --fills sn/p0/fills.tsv sn/p500/fills.tsv sn/p250/fills.tsv sn/p750/fills.tsv --store store --stored-only --threads 3 --out walk.tsv > walk.summary 2> walk.err ||
    { tail -20 walk.err; exit 1; }
  wall walk
  # the charge pool is one-clock-live's: the walked lots of 1504 (and 3404) must be the look's, row for row
  for c in 1504 3404; do
    a=$(awk -F'\t' -v c=$c 'NR>1 && $2==c' walk.tsv | sort | md5sum | cut -c1-32); b=$(awk -F'\t' -v c=$c 'NR>1 && $2==c' $N/walk-news.tsv | sort | md5sum | cut -c1-32)
    echo "walk rows of $c: $([ $a = $b ] && echo equal || echo DIFFER) to the look's ($(awk -F'\t' -v c=$c 'NR>1 && $2==c' walk.tsv | wc -l) / $(awk -F'\t' -v c=$c 'NR>1 && $2==c' $N/walk-news.tsv | wc -l))"
  done
  # the lot of the broken warm book (BABYUSDT short, 5 June), out of every one-clock cell; 1504 stays as it is: it is the pool
  awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} !($h["coin"]=="BABYUSDT" && $h["sd"]==-1 && $h["cell"]!=1504 && $h["t_in_ms"]>=1780651800000 && $h["t_in_ms"]<1780651802000)' walk.tsv > walk-nobaby.tsv
  echo "BABYUSDT rows taken out: $(( $(wc -l < walk.tsv) - $(wc -l < walk-nobaby.tsv) ))"
  s=$(date +%s)
  read_as() { # <base cell> <walk> <out> [more]
    local cell=$1 walk=$2 out=$3; shift 3
    $NEW book new-days --run sn/p0 sn/p500 sn/p250 sn/p750 --walk $walk --days $N/list/days.tsv --ticks $N/ctx-db/*/ticks.tsv --books $N/books.tsv \
      --from $FROM --to $TO --opened $OPEN --cell $cell --stage read --rows --broken $N/broken.tsv --out $out "$@" > $out.log 2>&1 || { tail -20 $out.log; exit 1; }
  }
  read_as 1504 walk.tsv read
  read_as 1504 walk-nobaby.tsv read-nobaby
  # the worst of the three prices: the reader writes it for the base cell alone (lots dumped too, for the lateness count)
  for c in 3404 3408 4404 4408; do read_as $c walk-nobaby.tsv base-$c --dump-lots base-$c-lots.tsv; done
  # the seen days' one-clock lots of the look (their books, their walk), for the lateness count alone
  S=/data/tk1125/newdays/2026-10-01_2026-12-18
  $NEW book new-days --run $S/sn/p0 $S/sn/p500 $S/sn/p250 $S/sn/p750 --walk $S/walk-news.tsv --days $S/list/days.tsv --ticks $S/ctx-db/*/ticks.tsv --books $S/books.tsv \
    --from 2026-10-01 --to 2026-12-18 --cell 3404 --stage read --out seen --dump-lots seen-lots.tsv > seen.log 2>&1 || { tail -20 seen.log; exit 1; }
  R=/opt/rbuild; RUSTUP_HOME=$R/rustup CARGO_HOME=$R/cargo $R/cargo/bin/rustc --edition 2021 -O counts.rs -o counts
  ./counts $P $N $S > counts.tsv
  wall readings
  du -sh $P store
else
  echo "stage: engine | read"; exit 2
fi
echo DONE
