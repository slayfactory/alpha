#!/bin/bash
# Glue: TK-1125 26 - 28.12 (card В-399), December as one block 1 - 28 at a 4 ms road, four grids, on the chain of the site's December
# 1 - 25 (`/tmp/tk1125-exam2/srv.sh`: `bx=4` cells 2504 / 9101, crossed list, stop news) over the link store of `data.sh`. The gate
# (every lot of 1 - 25.12 equal to the stored one) stands before the new days are read. Computes nothing: the engine and readers do.
# usage: run.sh list | engine | gate | merge | walk
# systemd-run --unit=tk1125-d28-run --collect -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash run.sh <stage>
set -euo pipefail
export LC_ALL=C
W=/dev/shm/tk1125-dec28; R=$W/range; S=$W/pass; STORE=$W/store
A=/data/tk1125/all-coins; OCTX=/data/tk1125/retune-v3/ctx/one; U=/data/p42-tk621/universe
ENGINE=/tmp/tk1125-br/bin-engine/alpha-wickentry; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a; LOOK=$W/bin/alpha-look
CELLS=/data/tk1125/newdays/2026-10-01_2026-12-18-warm/run; OLD=/tmp/tk1125-exam2/A
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-28
DEC=2026-12:2026-12-01:2026-12-28; GRIDS="0 500 250 750"
# 26.12 00:00 UTC: the gate reads the lots before it
CUT=1798243200000
ram() { while [ "$(free -g | awk '/^Mem/{print $7}')" -lt 8 ]; do echo "waiting for RAM"; sleep 30; done; }
lock() { . $A/engine-lock.sh; PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1; echo "lock taken $(date -u +%T)"; }
unlock() { p42_lock_release; exec 9>&-; echo "lock released $(date -u +%T)"; }
wall() { echo "wall $1 $(( $(date +%s) - s )) s"; }
mkdir -p $R/list $S; cd $W

list() {
  s=$(date +%s); ram; lock
  $ENGINE blow-list --root $STORE --symbols $U/symbols-crypto.txt --blocks $BLOCKS --ids-ctx $OCTX --contracts $U/contracts.csv --out $R/list --threads 8 > list.log 2>&1 || { tail -5 list.log; exit 1; }
  unlock
  python3 -I /data/tk1125/thin-window/ctx_db.py $R/list/ctx $R/ctx-db > ctx-db.log
  tail -4 list.log; wall list
}

engine_pass() { # <name> <crossed list | -->
  local p G s mode
  if [ "$2" = - ]; then mode=--crossed-first-pass; else mode="--crossed-file $2"; fi
  lock
  for p in $GRIDS; do
    ram; G=$S/$1/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' 'BEGIN{OFS="\t"}
      function cell(id, off,   k, q) { $0=row; k=$3; q=$4
        if (off) { if (sub(/;bb=/, ";bo=-0.05;bb=", k)+sub(/;bb=/, ";bo=-0.05;bb=", q)!=2) exit 1 }
        if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
        $1=id; $3=k; $4=q; $7="po-" id; print }
      NR==1{print} $1==1504{row=$0; cell(2504,0); cell(9101,1)}' $CELLS/p$p/cells.in > $G/cells.in
    [ "$(wc -l < $G/cells.in)" -eq 3 ]
    $ENGINE retune run --root $STORE --stage dump-site --cells $G/cells.in --ctx-root $R/ctx-db --blocks $DEC --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays $mode --timeout-s 1800 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall $1-p$p
  done
  unlock
}

judge() { # <pass> <out>: the sends of the pass the best quote crosses
  while [ ! -x $LOOK ]; do ! grep -q BUILD-RC build.log || { echo "no reader"; exit 1; }; sleep 10; done
  local s D=$S/$1 O=$S/$2; s=$(date +%s); mkdir -p $O
  [ -d $S/store ] || cp -as $OLD/all/store $S/store
  look() { $LOOK bounce-grid --stage crossed --dir $R --from 2026-12-01 --to 2026-12-28 --runs $D/p0 $D/p500 $D/p250 $D/p750 --cell 2504:2:0 9101:2:-0.05 --tape $STORE --out $O "$@"; }
  look > $O/look1.log 2>&1 || { tail -5 $O/look1.log; exit 1; }
  ram; $NEW book warm --list $O/moments.tsv --store $S/store --warm-min 90 --threads 6 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
  look --books $S/store > $O/look2.log 2>&1 || { tail -5 $O/look2.log; exit 1; }
  wall $2
}

engine() {
  engine_pass run1 -; judge run1 crossed1
  cp $S/crossed1/crossed.tsv $S/list1.tsv
  engine_pass run2 $S/list1.tsv; judge run2 crossed2
  local n new last=run2
  n=$(grep -vc '^#' $S/list1.tsv || true); new=$(comm -13 <(grep -v '^#' $S/list1.tsv | sort -u) <(grep -v '^#' $S/crossed2/crossed.tsv | sort -u) | wc -l)
  echo "NEW-SENDS: list $n, second pass new $new"
  if [ $((new * 10)) -gt $n ]; then
    { grep '^#' $S/list1.tsv; cat $S/list1.tsv $S/crossed2/crossed.tsv | grep -v '^#' | sort -u; } > $S/list3.tsv
    engine_pass run3 $S/list3.tsv; judge run3 crossed3; last=run3
  fi
  echo $last > $S/last; news
}

news() { # the rows 2504 as 1504 and 9101 as 6101, then the stop news with live's one-clock copies
  local p f at s last; last=$(cat $S/last); s=$(date +%s); rm -rf $S/new; mkdir -p $S/new
  for p in $GRIDS; do
    mkdir -p $S/new/run/p$p
    for f in $S/$last/p$p/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at 'BEGIN{OFS="\t"; as["2504"]=1504; as["9101"]=6101} NR==1{print; next} ($c in as){$c=as[$c]; print}' $f > $S/new/run/p$p/${f##*/}
    done
  done
  (cd $S/new && $NEW book stop-news --run run/p0 run/p500 run/p250 run/p750 --cell 3404:1504:4:4 --cell 7101:6101:4:4 --ticks $STORE --out sn --threads 6 > stop-news.tsv)
  for f in $S/new/sn/p*/*.tsv; do
    at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
    awk -F'\t' -v c=$at 'NR==1 || $c==1504 || $c==3404 || $c==7101' $f > $f.part; mv $f.part $f
  done
  wall news
}

# the new December against the stored one (the site's, 1 - 25.12): every row entered before 26.12 UTC; the episode's number (column 4
# of the fills) is a count and not compared
gate() {
  local p f t cols gone new bad=0
  for p in $GRIDS; do
    for f in fills rr-lots blow-orders; do
      t=t_in_ms; [ $f = blow-orders ] && t=t_blow_ms
      cols=1-; [ $f = fills ] && cols=1-3,5-
      pick() { awk -F'\t' -v cut=$CUT -v t=$t 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!(t in h)) exit 1; next} ($h["cell"]==1504 || $h["cell"]==3404 || $h["cell"]==7101) && $h["job"]=="2026-12" && $h[t]<cut' $1; }
      pick $OLD/new/sn/p$p/$f.tsv | cut -f$cols | sort > g.a; pick $S/new/sn/p$p/$f.tsv | cut -f$cols | sort > g.b
      gone=$(comm -23 g.a g.b | wc -l); new=$(comm -13 g.a g.b | wc -l)
      echo "gate grid $p $f: $(wc -l < g.a) stored, gone $gone, extra $new"
      # an extra ORDER that did not fill is taken: the stored run could not read a blow of 25.12's last minutes (no tape of 26.12)
      [ $gone = 0 ] && { [ $new = 0 ] || [ $f = blow-orders ]; } || bad=1
      [ $new = 0 ] || comm -13 g.a g.b | awk -F'\t' '$11=="filled"{n++} {print $1, $2, $4, $6, $11} END{exit n>0}' || { echo "an extra order was filled"; bad=1; }
    done
  done
  [ $bad = 0 ] || { echo "gate: DIFFER"; return 3; }
  echo "gate: EQUAL"
}

merge() { # October - November of the stored pass beside the new December
  local p f
  for p in $GRIDS; do
    mkdir -p $S/all/sn/p$p; cp $OLD/all/sn/p$p/cells.tsv $S/all/sn/p$p/
    for f in fills fills-parts rr-lots blow-orders; do
      { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["job"]!="2026-12"' $OLD/all/sn/p$p/$f.tsv
        awk 'NR>1' $S/new/sn/p$p/$f.tsv; } > $S/all/sn/p$p/$f.tsv
    done
  done
}

walk() { # exits and sends warmed, the walk of the pass (exam2's call), the quotes of the two orders (`site-sets/srv.sh walk`)
  local s D=$S/all WALK=$W/bin/alpha-wickentry Q=$W/bin/alpha-wickentry   # the branch build: walk days to 28.12 (В-399)
  cd $D; s=$(date +%s)
  [ -d store ] || mv $S/store store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  ram; $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  $NEW book warm --list sends.tsv --store store --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  wall warm; s=$(date +%s)
  $LOOK assembly --range $R 2026-10-01 2026-12-28 $D 0 0 0 --gaps --tape $STORE --out $D/gaps > gaps.log 2>&1 || { tail -8 gaps.log; exit 1; }
  ram; $WALK book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only --tape $STORE \
    --stop-at 0,4,8,16,108,116,132 --ticks $STORE --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 6 --out walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
  wall walk; s=$(date +%s)
  ram; $Q book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --cells 3404,7101 --store store --stored-only --tape $STORE \
    --stop-at 4,108 --ticks $STORE --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 6 --out walk-site.tsv --quotes quotes-oct.tsv > walk-site.summary 2> walk-site.err || { tail -20 walk-site.err; exit 1; }
  pick() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2==3404||$2==7101{print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort | md5sum | cut -c1-32; }
  echo "the quotes' walk $([ $(pick walk-site.tsv) = $(pick walk.tsv) ] && echo equal || echo DIFFER) to the pass's walk"
  # the walked rows of the lots before 26.12 against the stored pass's walk
  old() { awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} ($2==3404||$2==7101) && $h["t_in_ms"]<cut{print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort; }
  old $OLD/all/walk.tsv > g.a; old walk.tsv > g.b
  echo "walk gate: $(wc -l < g.a) stored rows, gone $(comm -23 g.a g.b | wc -l), extra $(comm -13 g.a g.b | wc -l)"; comm -3 g.a g.b | head -4; rm -f g.a g.b
  wall quotes
}

case ${1:?list|engine|news|gate|merge|walk} in
  list) list ;; engine) engine ;; news) news ;; gate) gate ;; merge) merge ;; walk) walk ;;
  *) echo "stage?"; exit 2 ;;
esac
