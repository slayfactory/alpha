#!/bin/bash
# Glue: TK-1125 new-day chain: October, November and December 1 - `last` as blocks at a 4 ms road, four grids, on the chain of
# `week-dec28/run.sh` (`bx=4` cells 2504 / 9101, crossed list, stop news) over the link store of `data.sh`. The gate (every lot of
# the run before is here) stands before anything is read. Computes nothing: the engine and readers do.
# usage (srv): run.sh <first> <last> list|engine|gate|merge|walk
set -euo pipefail
. "$(dirname "$0")/env.sh"
base_links
stage=${3:?list|engine|gate|merge|walk}
OCTX=/data/tk1125/retune-v3/ctx/one; U=/data/p42-tk621/universe
ENGINE=/tmp/tk1125-br/bin-engine/alpha-wickentry; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a; LOOK=$BIN/alpha-look
CELLS=/data/tk1125/newdays/2026-10-01_2026-12-18-warm/run; OLD=/tmp/tk1125-exam2/A
# DEC = the blocks this run makes anew: December, and every month after it up to `last`
BLOCKS=$(month_blocks 2026-10-01 $L)
DEC=$(month_blocks 2026-12-01 $L); GRIDS="0 500 250 750"
# grids of one pass side by side under the one lock (8 cores, 8 - 10 GB a run)
AT_ONCE=${AT_ONCE:-2}
mkdir -p $R/list $S; cd $W

list() {
  s=$(date +%s); ram; ids_root $OCTX $W/ids-ctx $BLOCKS; lock
  $ENGINE blow-list --root $STORE --symbols $U/symbols-crypto.txt --blocks $BLOCKS --ids-ctx $W/ids-ctx --contracts $U/contracts.csv --out $R/list --threads 8 > list.log 2>&1 || { tail -5 list.log; exit 1; }
  unlock
  python3 -I $GLUE/ctx_db.py $R/list/ctx $R/ctx-db > ctx-db.log
  tail -4 list.log; wall list
}

grid_run() { # <name> <mode words> <grid>
  local p=$3 G s; G=$S/$1/p$p; mkdir -p $G; s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"}
    function cell(id, off,   k, q) { $0=row; k=$3; q=$4
      if (off) { if (sub(/;bb=/, ";bo=-0.05;bb=", k)+sub(/;bb=/, ";bo=-0.05;bb=", q)!=2) exit 1 }
      if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
      $1=id; $3=k; $4=q; $7="po-" id; print }
    NR==1{print} $1==1504{row=$0; cell(2504,0); cell(9101,1)}' $CELLS/p$p/cells.in > $G/cells.in
  [ "$(wc -l < $G/cells.in)" -eq 3 ]
  $ENGINE retune run --root $STORE --stage dump-site --cells $G/cells.in --ctx-root $R/ctx-db --blocks $DEC --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays $2 --timeout-s 1800 --out $G > $G/stdout.json 2> $G/stderr.log ||
    { tail -5 $G/stderr.log; return 1; }
  find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  wall $1-p$p
}

engine_pass() { # <name> <crossed list | ->
  local p mode pid bad=0 pids=()
  if [ "$2" = - ]; then mode=--crossed-first-pass; else mode="--crossed-file $2"; fi
  lock
  for p in $GRIDS; do
    ram; grid_run $1 "$mode" $p & pids+=($!)
    if [ ${#pids[@]} -ge $AT_ONCE ]; then for pid in "${pids[@]}"; do wait $pid || bad=1; done; pids=(); fi
  done
  for pid in "${pids[@]}"; do wait $pid || bad=1; done
  [ $bad = 0 ] || { echo "STOP: an engine run failed"; exit 1; }
  unlock
}

judge() { # <pass> <out>: the sends of the pass the best quote crosses
  local s D=$S/$1 O=$S/$2; s=$(date +%s); mkdir -p $O
  # the best quotes fetched by the run before
  [ -d $S/store ] || cp -as $PREV/pass/all/store $S/store
  look() { $LOOK bounce-grid --stage crossed --dir $R --from 2026-12-01 --to $L --runs $D/p0 $D/p500 $D/p250 $D/p750 --cell 2504:2:0 9101:2:-0.05 --tape $STORE --out $O "$@"; }
  look > $O/look1.log 2>&1 || { tail -5 $O/look1.log; exit 1; }
  ram; $NEW book warm --list $O/moments.tsv --store $S/store --warm-min 90 --threads 16 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
  look --books $S/store > $O/look2.log 2>&1 || { tail -5 $O/look2.log; exit 1; }
  wall $2
}

engine() {
  rm -rf "${S:?}"/run1 "${S:?}"/run2 "${S:?}"/run3 "${S:?}"/crossed1 "${S:?}"/crossed2 "${S:?}"/crossed3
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
  quotes_check $S/store $S/new/sn
}

news() { # the rows 2504 as 1504 and 9101 as 6101, then the stop news with live's one-clock copies
  local p f at s last; last=$(cat $S/last); s=$(date +%s); rm -rf "${S:?}/new"; mkdir -p $S/new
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

# the new December against the run before: every one of its rows must be here. A new row before the cut may only be an order that did
# not fill, or come from a window the run before dropped at the end of its range: its own window list names them (coin, start). Those
# rows are printed. The episode's number (column 4 of the fills) is a count and not compared
gate() {
  local p f t drop m bad=0 gone early late list=$W/g.windows
  : > $list
  # the window lists of December and the months after it, under one head
  for m in $PREV/range/ctx-db/2026-12 $PREV/range/ctx-db/202[7-9]-??; do
    [ ! -s $m/windows.tsv ] || awk -v all=$([ -s $list ] && echo 0 || echo 1) 'NR>1 || all' $m/windows.tsv >> $list
  done
  [ -s $list ] || { echo "STOP: no window list of the run before: $list"; return 3; }
  awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("sym" in h) || !("D" in h) || !("wend" in h)) exit 1; next} $h["wend"]>cut{print $h["sym"] "\t" $h["D"]}' $list > g.dropped
  echo "windows of the run before past the cut: $(wc -l < g.dropped)"
  : > g.allowed
  for p in $GRIDS; do
    for f in fills rr-lots blow-orders; do
      t=t_in_ms; [ $f = blow-orders ] && t=t_blow_ms
      drop=0; [ $f = fills ] && drop=4
      # a row of the three cells, its coin and time put last
      pick() { awk -F'\t' -v t=$t -v drop=$drop 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!(t in h) || !("coin" in h)) exit 1; next} ($h["cell"]==1504 || $h["cell"]==3404 || $h["cell"]==7101) && $h["job"]>="2026-12"{r=""; for(i=1;i<=NF;i++) if(i!=drop) r=r $i "\t"; print r $h["coin"] "\t" $h[t]}' $1 | sort; }
      pick $PREV/pass/new/sn/p$p/$f.tsv > g.a; pick $S/new/sn/p$p/$f.tsv > g.b
      comm -13 g.a g.b > g.new
      # the new rows under the cut: from a dropped window of their coin, or not
      awk -F'\t' -v cut=$CUT 'FILENAME==ARGV[1]{if(!($1 in d) || $2+0<d[$1]) d[$1]=$2+0; next} $NF+0<cut{c=$(NF-1); if((c in d) && $NF+0>=d[c]) print "window\t" c "\t" $NF; else print "other\t" $0}' g.dropped g.new > g.early
      gone=$(comm -23 g.a g.b | wc -l); early=$(wc -l < g.early); late=$(( $(wc -l < g.new) - early ))
      awk -F'\t' '$1=="window"{print $2 "\t" $3}' g.early >> g.allowed
      echo "gate grid $p $f: $(wc -l < g.a) before, gone $gone, extra under the cut $early (of dropped windows $(grep -c '^window' g.early || true)), after it $late"
      [ $gone = 0 ] || bad=1
      grep '^other' g.early > g.other || true
      if [ $f = blow-orders ]; then ! grep -q $'\tfilled\t' g.other || bad=1; else [ ! -s g.other ] || bad=1; fi
      cut -f2- g.other | head -5 | cut -c1-200
    done
  done
  local c ms names=
  while IFS=$'\t' read -r c ms; do names="$names $c $(date -u -d @$((ms / 1000)) '+%d.%m %T');"; done < <(sort -u g.allowed)
  rm -f g.a g.b g.new g.early g.other g.dropped g.allowed g.windows
  [ $bad = 0 ] || { echo "gate: DIFFER"; return 3; }
  # `blow-list`'s own count: a closed month's last 11 min get no window (`--tail-s` 660), and no later day brings them back
  local lost
  lost=$(sed -n 's/^windows \([0-9-]*\): .* blows outside them \([0-9]*\) of [0-9]*$/\1 \2/p' $W/list.log 2>/dev/null | paste -sd, | sed 's/,/, /g') || true
  echo "gate: EQUAL; new rows of windows the old end cut (UTC):${names:- none}; blows without a window (month count): ${lost:-not counted}" | tee -a $W/day.log
}

merge() { # October - November of the stored pass beside the new December
  local p f
  for p in $GRIDS; do
    mkdir -p $S/all/sn/p$p; cp $OLD/all/sn/p$p/cells.tsv $S/all/sn/p$p/
    for f in fills fills-parts rr-lots blow-orders; do
      { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["job"]<"2026-12"' $OLD/all/sn/p$p/$f.tsv
        awk 'NR>1' $S/new/sn/p$p/$f.tsv; } > $S/all/sn/p$p/$f.tsv
    done
  done
}

walk() { # exits and sends warmed, the walk of the pass, beside it the quotes of the two orders (`site-sets/srv.sh walk`)
  local s D=$S/all WALK=$BIN/alpha-wickentry a b
  cd $D; s=$(date +%s)
  [ -d store ] || mv $S/store store
  # the gaps first (four grids side by side), then only the lots the run before did not walk (`walk_splice.py`): a lot that left a
  # day before the first new one reads nothing the new days add
  $BIN/alpha-look assembly --range $R 2026-10-01 $L $D 0 0 0 --gaps --tape $STORE --out $D/gaps > gaps.log 2>&1 || { tail -8 gaps.log; exit 1; }
  wall gaps; s=$(date +%s)
  export BEFORE=$(( (FD - 1) * 86400000 ))
  rm -rf new; python3 -I $GLUE/walk_splice.py split $D $PREV/pass/all $BEFORE
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' new/p*/fills.tsv > exits.tsv
  ram; $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 16 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  $NEW book warm --list sends.tsv --store store --warm-min 90 --threads 16 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  wall warm; s=$(date +%s)
  ram 12
  $WALK book walk --beyond-after --fills new/p0/fills.tsv new/p500/fills.tsv new/p250/fills.tsv new/p750/fills.tsv --store store --stored-only --tape $STORE \
    --stop-at 0,4,8,16,108,116,132 --ticks $STORE --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 5 --out new/walk.tsv > walk.summary 2> walk.err & a=$!
  $WALK book walk --beyond-after --fills new/p0/fills.tsv new/p500/fills.tsv new/p250/fills.tsv new/p750/fills.tsv --cells 3404,7101 --store store --stored-only --tape $STORE \
    --stop-at 4,108 --ticks $STORE --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 3 --out new/walk-site.tsv --quotes new/quotes-oct.tsv > walk-site.summary 2> walk-site.err & b=$!
  wait $a || { tail -20 walk.err; exit 1; }
  wait $b || { tail -20 walk-site.err; exit 1; }
  python3 -I $GLUE/walk_splice.py merge $D $PREV/pass/all walk.tsv
  python3 -I $GLUE/walk_splice.py merge $D $PREV/pass/all walk-site.tsv 3404,7101
  python3 -I $GLUE/walk_splice.py merge $D $PREV/pass/all quotes-oct.tsv 3404,7101
  pick() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2==3404||$2==7101{print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort | md5sum | cut -c1-32; }
  [ $(pick walk-site.tsv) = $(pick walk.tsv) ] || { echo "STOP: the quotes' walk DIFFERS from the pass's walk"; exit 1; }
  echo "the quotes' walk equal to the pass's walk"
  quotes_check $D/store $D/sn
  # the walked rows of the run before against the same rows here
  old() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} ($2==3404||$2==7101){print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort; }
  old $PREV/pass/all/walk.tsv > g.a; old walk.tsv > g.b
  echo "walk gate: $(wc -l < g.a) rows before, gone $(comm -23 g.a g.b | wc -l), new $(comm -13 g.a g.b | wc -l)"; comm -23 g.a g.b | head -4; rm -f g.a g.b
  wall walk
}

case $stage in
  list) list ;; engine) engine ;; gate) gate ;; merge) merge ;; walk) walk ;;
  *) echo "stage?"; exit 2 ;;
esac
