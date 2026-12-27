#!/bin/bash
# Glue: TK-1125, the site's December to the 25th for the books on the near limit (owner «и почему декабрь по 18-ое»; 19 - 25.12 open
# by В-380, `kb/task/TK-1125/site-sets.md`). Computes nothing: the assembly's engine and readers on December as one block 1 - 25, the
# gate (every lot of 1 - 18.12 equal to the stored one) before any new day is read, then the new December beside the stored October
# and November. usage: week.sh engine | merge | walk
#   systemd-run --unit=tk1125-site-week --collect -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash .../week.sh engine
set -euo pipefail
export LC_ALL=C
P=/data/tk1125/assembly; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store; W=/data/tk1125/week1225
N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm
ENGINE=$P/alpha-wickentry.touch; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a; Q=$P/alpha-wickentry-q; LOOK=$P/alpha-look-site
OLD=/dev/shm/tk1125-assembly/oct; S=/dev/shm/tk1125-assembly/oct25; D=$P/site/dec
BLOCKS=2026-12:2026-12-01:2026-12-25; CUT=1797638400000
GRIDS="0 500 250 750"
# engine cells beside 1504: id:offset:flight (the near limit), and its one-clock copy beside live's
SPEC="6101:-0.05:4"; COPIES="3404:1504:4:4 7101:6101:4:4"; KEPT="1504 3404 7101"
free_mb() { df --output=avail -BM /dev/shm | tail -1 | tr -dc 0-9; }
need() { [ "$(free_mb)" -ge 900 ] || { echo "STOP: $(free_mb) MB free on /dev/shm"; exit 1; }; }
mkdir -p $D $S
case ${1:?engine|merge} in
engine)
  [ "$(sha256sum $ENGINE | cut -c1-64)" = 2014f1025426da856b31629f4edfefb366a556d199e6c1faf3945002f6534dcd ] || { echo "not the assembly's engine"; exit 1; }
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  cd $D
  for p in $GRIDS; do
    need; G=$D/run/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(spec, c, " ");
      for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=$3; q=$4;
        a=sub(/;bb=/, ";bo=" x[2] ";bb=", k)+sub(/;bb=/, ";bo=" x[2] ";bb=", q); if(a!=2) exit 1
        $1=x[1]; $3=k; $4=q; $7="asm-o" x[2] "-" x[3] "ms"; print}}' $N/run/p$p/cells.in > $G/cells.in
    [ "$(wc -l < $G/cells.in)" -eq 3 ]
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $W/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; p42_lock_release; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    echo "grid $p engine $(( $(date +%s) - s )) s"
  done
  p42_lock_release
  cells=; for c in $COPIES; do cells="$cells --cell $c"; done
  rm -rf sn; $NEW book stop-news --run run/p0 run/p500 run/p250 run/p750 $cells --ticks $TICKS --out sn --threads 6 > stop-news.tsv
  du -sh run sn; echo ENGINE-DONE ;;
merge)
  cd $D
  # the gate: the lots and orders of 1 - 18.12 of the new block against the stored ones; only the seen days are read here. The
  # episode number (column 4 of the fills) is a count and not compared; the new run may only have MORE orders: those of the last
  # minutes of 18.12, whose windows the old end of data cut
  pick() { awk -F'\t' -v k="$KEPT" -v cut=$CUT -v t=$2 'BEGIN{n=split(k,x," "); for(i=1;i<=n;i++) keep[x[i]]=1} NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} ($h["cell"] in keep) && $h["job"]=="2026-12" && $h[t]<cut' $1; }
  bad=0
  for p in $GRIDS; do
    for f in fills rr-lots blow-orders; do
      t=t_in_ms; [ $f = blow-orders ] && t=t_blow_ms
      cols=1-; [ $f = fills ] && cols=1-3,5-
      pick $OLD/sn/p$p/$f.tsv $t | cut -f$cols | sort > g.a; pick sn/p$p/$f.tsv $t | cut -f$cols | sort > g.b
      gone=$(comm -23 g.a g.b | wc -l); new=$(comm -13 g.a g.b | wc -l)
      echo "gate grid $p $f: $(wc -l < g.a) stored, gone $gone, extra $new"
      [ $gone = 0 ] && { [ $new = 0 ] || [ $f = blow-orders ]; } || bad=1
      [ $new = 0 ] || comm -13 g.a g.b | awk -F'\t' '$11=="filled"{n++} END{if(n) {print "an extra order was filled"; exit 1}}' || bad=1
    done
  done
  rm -f g.a g.b
  [ $bad = 0 ] || { echo "gate: DIFFER"; exit 3; }
  # the stored October and November, then the new December, the cells the readers take
  for p in $GRIDS; do
    mkdir -p $S/sn/p$p; cp $OLD/sn/p$p/cells.tsv $S/sn/p$p/
    for f in fills fills-parts rr-lots blow-orders; do
      [ -f sn/p$p/$f.tsv ] || continue
      { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["job"]!="2026-12"' $OLD/sn/p$p/$f.tsv
        awk -F'\t' -v k="$KEPT" 'BEGIN{n=split(k,x," "); for(i=1;i<=n;i++) keep[x[i]]=1} NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $h["cell"] in keep' sn/p$p/$f.tsv; } > $S/sn/p$p/$f.tsv
    done
  done
  rm -rf run
  du -sh $S; echo MERGE-DONE ;;
walk)
  # the books of the exits and sends of the new days, then the walk of every lot of October - December 25 with what prices it
  # at any size; the gate: the walked rows of the lots of 1.10 - 18.12 against the assembly's walk
  cd $S; s=$(date +%s)
  [ -d store ] || { cp -as $OLD/store store; cp -asn $W/bstore/. store/ 2>/dev/null || true; }   # the assembly's books first
  $LOOK assembly --range $W 2026-10-01 2026-12-25 $S 0 0 0 --gaps --threads 6 --out $S/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  for f in exits sends; do $NEW book warm --list $f.tsv --store store --warm-min 90 --threads 6 > warm-$f.tsv 2> warm-$f.err || { tail -20 warm-$f.err; exit 1; }; cat warm-$f.tsv; done
  $Q book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only \
    --stop-at 4,108 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out walk.tsv --quotes $P/site/quotes-oct25.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
  pick() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} ($2==3404||$2==7101) && $h["t_in_ms"]<1797638400000{print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort; }
  pick $OLD/walk.tsv > g.a; pick walk.tsv > g.b
  echo "walk gate: $(wc -l < g.a) stored rows, gone $(comm -23 g.a g.b | wc -l), extra $(comm -13 g.a g.b | wc -l)"
  comm -23 g.a g.b | head -3; rm -f g.a g.b
  du -sh $S; echo "walk $(( $(date +%s) - s )) s" ;;
*) exit 2 ;;
esac
