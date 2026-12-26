#!/bin/bash
# Glue: TK-1125 H-601, the two books with December to the 25th (items 4 and 5 of the task). The base is the stored week book
# (`week-dec25/books.sh`, cell 3404 = x1). The 1 s life is one engine turn over the same ctx-db with the same binary: cell 1504 with
# `bl=1000` (cell 9430, as `new-days/srv.sh`), four grids at 1x and at `rd=1000` (the site's two 2x countings). Gate: its lots entered
# before 19.12 equal the stored new-days run. Then `book stop-news` 4 / 4 (cell 3405), walk and `book flight --lots` as `data.sh`.
# Computes nothing.
# systemd-run --unit=tk1125-risk-set-week --collect -p MemoryMax=40G -p EnvironmentFile=/root/.chft.env bash week.sh
set -eu
P=/data/tk1125/risk-set; W=$P/week; S=/dev/shm/tk1125-risk-set
WK=/data/tk1125/week1225; A=/data/tk1125/all-coins; T=/data/tk1125/thin-window; BIN=/data/tk1125/reject/alpha-wickentry-nr
SITE=/data/tk1125/lev2/bin/alpha-wickentry-site; NEW=/data/tk1125/newdays/2026-10-01_2026-12-18-warm/run
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-25
GRIDS="0 500 250 750"; CUT=1797638400000; TICKS=/data/p42-tk599/tick-store
ticks="$WK/list/ctx/2026-10/ticks.tsv $WK/list/ctx/2026-11/ticks.tsv $WK/list/ctx/2026-12/ticks.tsv"
mkdir -p $W $S; cd $W
s=$(date +%s)
wall() { echo "wall $1 $(( $(date +%s) - s )) s"; s=$(date +%s); }
keep() { find $1 -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name fills-cap.tsv ! -name macd-shape.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete; }
runs() { for p in $GRIDS; do printf '%s ' "$1/p$p"; done; }
if [ ! -s engine.done ]; then
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  for lev in 1 2; do
    for p in $GRIDS; do
      O=$W/e$lev/p$p; mkdir -p $O
      awk -F'\t' -v lev=$lev 'BEGIN{OFS="\t"} NR==1{print; next} $1==1504{k=$3; q=$4; a=sub(/;bl=w;/, ";bl=1000;", k)+sub(/;bl=w;/, ";bl=1000;", q); if(a!=2) exit 1
        if(lev==2){k=k";rd=1000"; q=q";rd=1000"} $1=9430; $3=k; $4=q; $7="life-1s"; print}' $A/run/p$p/cells.in > $O/cells.in
      [ "$(wc -l < $O/cells.in)" -eq 2 ]
      $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $WK/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
      keep $O; wall "engine x$lev grid $p"
    done
  done
  p42_lock_release
  echo 1 > engine.done
fi
# the gate: the seen days of the 1x turn are the stored life lots
for p in $GRIDS; do
  old() { awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $h["cell"]==9430 && $h["t_in_ms"]<cut' $1 | cut -f1-20 | sort; }
  old $NEW/p$p/fills.tsv > g.a; old $W/e1/p$p/fills.tsv > g.b
  if cmp -s g.a g.b; then echo "gate life grid $p: $(wc -l < g.a) lots equal"
  else echo "gate life grid $p: DIFFER stored $(wc -l < g.a) new $(wc -l < g.b) lines $(diff g.a g.b | grep -c '^[<>]')"; diff g.a g.b | head -4 | cut -c1-300; exit 1; fi
done
rm -f g.a g.b
# one clock: cell 3405
for lev in 1 2; do
  rm -rf sn$lev
  $BIN book stop-news --run $(runs $W/e$lev) --cell 3405:9430:4:4 --ticks $TICKS --out $W/sn$lev --threads 6 > sn$lev.log
  cat sn$lev.log
  for p in $GRIDS; do
    O=$W/y$lev/p$p; mkdir -p $O
    for f in fills.tsv blow-orders.tsv cells.tsv; do awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; if(!c) c=1; print; next} $c==3405' sn$lev/p$p/$f > $O/$f; done
    for f in rr-lots.tsv fills-cap.tsv macd-shape.tsv; do awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print; next} $1==9430{$1=3405; print}' e$lev/p$p/$f > $O/$f; done
    cp sn$lev/p$p/fills-parts.tsv $O/
  done
done
wall stop-news
awk -F'\t' 'BEGIN{OFS="\t"} {print} $1==1504{$1=3405; print}' $WK/names-step.tsv > names.tsv
[ -d $S/store ] || cp -as $WK/bstore $S/store
base=""; for p in $GRIDS; do base="$base $WK/line-wait/run/p$p"; done
flight() { # <out dir> <cell> <run root>
  D=$W/$1; mkdir -p $D
  dirs=$(runs $3); fills=""; for r in $dirs; do fills="$fills $r/fills.tsv"; done
  if [ ! -s $D/walk.done ]; then
    $SITE book walk --beyond-after --fills $fills --store $S/store --threads 6 --out $S/walk-$1.tsv > $D/walk.summary 2> $D/walk.err || { tail -20 $D/walk.err; exit 1; }
    echo 1 > $D/walk.done
  fi
  $SITE book flight --run $dirs --walk $S/walk-$1.tsv --base-run $base --base-walk $WK/line-wait/walk.tsv --names $W/names.tsv --store $S/store --threads 3 --out $D/flight \
    --lots-cell $2 --lots $D --beyond-after --lots-own --lots-ticks $ticks --lots-step-under 1 --buying-power 1000000000 > $D/flight.log 2> $D/flight.err || { tail -5 $D/flight.err; exit 1; }
  echo "$1 lots $(( $(wc -l < $D/lots.tsv) - 1 ))"
  i=0; for r in $dirs; do mkdir -p $D/runs/p$i; cp $r/blow-orders.tsv $r/rr-lots.tsv $r/fills-cap.tsv $D/runs/p$i/; i=$((i + 1)); done
  wall "walk + flight $1"
}
flight c3404 3404 $WK/x1
flight c3405 3405 $W/y1
flight c3405x2 3405 $W/y2
du -sh $W $S; df -h / /dev/shm | tail -2
echo DONE
