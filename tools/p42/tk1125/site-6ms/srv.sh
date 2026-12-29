#!/bin/bash
# Glue: TK-1125, the site's lots at the 6 ms road (`kb/task/TK-1125/site-sets.md`), on srv. Computes nothing: the engine and the
# readers do. Grid 0 alone (the page shows it); the grids 250, 500, 750 stand as header-only tables for the readers that ask four.
# Cells of one pass: 1504 (stored rule, gate against the range's own run), 2504 / 9104 = live's limit and the one 0.05 % short at
# 4 ms (gate against the site's live lots), 2506 / 9106 = the same at 6 ms; post-only by the crossed list (H-621, `bx=4`).
# usage: srv.sh engine <range> | news <range> | merge | walk <fj|augsep|oct>      range: fj augsep oct dec
set -euo pipefail
export LC_ALL=C
W=${W:-/tmp/tk1125-6ms}; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
ENGINE=/tmp/tk1125-br/bin-engine/alpha-wickentry; LOOK=${LOOK:-$W/tgt/release/alpha-look}; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
QW=/data/tk1125/assembly/alpha-wickentry-q; ES=/tmp/tk1125-es; PO=/tmp/tk1125-po; EX=/tmp/tk1125-exam2; OCTN=/data/tk1125/newdays/2026-10-01_2026-12-18-warm
STAGE=$1; R=${2:-}
range() {
  CELLSDIR=; OLD4=; OLD6=; J=
  case $1 in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31
      BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31
      OLD4=$PO/fj/list3-4.h.tsv; OLD6=$ES/fj-L1.tsv; LIVE=$PO/fj/new4; BOOKS=$PO/fj/new4/store ;;
    oct) N=$OCTN; FROM=2026-10-01; TO=2026-12-18
      BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
      OLD4=$PO/oct/list1-4.h.tsv; OLD6=$ES/oct-L1.tsv; LIVE=$EX/A/all; J=not-dec; BOOKS=$EX/A/all/store ;;
    augsep) N=/data/tk1125/augsep; FROM=2026-08-01; TO=2026-09-30
      BLOCKS=2026-08:2026-08-01:2026-08-31,2026-09:2026-09-01:2026-09-30
      OLD4=$EX/B/list3.h.tsv; LIVE=$EX/B/new; BOOKS=$EX/B/new/store ;;
    dec) N=/data/tk1125/week1225; FROM=2026-12-01; TO=2026-12-25; CELLSDIR=$OCTN/run
      BLOCKS=2026-12:2026-12-01:2026-12-25
      OLD4=$EX/A/list1.h.tsv; LIVE=$EX/A/all; J=dec; BOOKS=$EX/A/all/store ;;
    *) echo "range: fj augsep oct dec"; exit 2 ;;
  esac
  [ -n "$CELLSDIR" ] || CELLSDIR=$N/run
  S=$W/$1
}
room() { [ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 2000 ] || { echo "STOP: under 2000 MB on /tmp"; exit 1; }; }
ram() { while [ "$(free -g | awk '/^Mem/{print $7}')" -lt 8 ]; do sleep 30; done; }
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s"; }
# `list <file> <flights> <entries file ...>`: a header line a flight, then the union of the entries
list() {
  local out=$1 flights=$2 f; shift 2
  { for f in $flights; do printf '#\t%s\t%s\t%s\n' $FROM $TO $f; done; cat "$@" | grep -v '^#' | sort -u; } > $out
}
run() { # <pass> <list> [--crossed-first-pass]
  local G=$S/pass$1/p0; room; ram; mkdir -p $G; s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"}
    function cell(id,   near, f, k, q) { $0=row; k=$3; q=$4; near=substr(id,1,1)=="9"; f=substr(id,4,1)+0
      if (near && sub(/;bb=2;/, ";bo=-0.05;bb=2;", k)+sub(/;bb=2;/, ";bo=-0.05;bb=2;", q)!=2) exit 1
      if (f!=4 && sub(/;bf=4;/, ";bf=" f ";", k)+sub(/;ml=4;/, ";ml=" f ";", k)+sub(/;bf=4;/, ";bf=" f ";", q)+sub(/;ml=4;/, ";ml=" f ";", q)!=4) exit 1
      if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
      $1=id; $3=k; $4=q; $7="r6-" id; print }
    NR==1{print} $1==1504{row=$0; print; cell(2504); cell(9104); cell(2506); cell(9106)}' $CELLSDIR/p0/cells.in > $G/cells.in
  [ $(wc -l < $G/cells.in) = 6 ] || { echo "cells.in: $(wc -l < $G/cells.in) lines"; exit 1; }
  $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases 0 --threads 8 --d0 10000 --marks --dump-fills --no-overlays --crossed-file $2 ${3:-} --timeout-s 3600 --out $G > $G/stdout.json 2> $G/stderr.log ||
    { tail -5 $G/stderr.log; exit 1; }
  find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  wall pass$1
  echo "lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
}
judge() { # <pass>: the sends of the two 6 ms cells of this pass the best quote crosses
  local pass=$1 O=$S/judge$1; mkdir -p $O; s=$(date +%s)
  [ -d $S/books ] || cp -a $BOOKS $S/books
  look() { $LOOK bounce-grid --stage crossed --dir $N --from $FROM --to $TO --runs $S/pass$pass/p0 --cell 2506:2:0 9106:2:-0.05 --tape $TICKS --out $O "$@"; }
  look > $O/look1.log 2>&1 || { tail -5 $O/look1.log; exit 1; }
  $NEW book warm --list $O/moments.tsv --store $S/books --warm-min 90 --threads 6 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
  look --books $S/books > $O/look2.log 2>&1 || { tail -5 $O/look2.log; exit 1; }
  wall judge$1
}
new_sends() { comm -23 <(grep -v '^#' $S/judge$1/crossed.tsv | sort -u) <(grep -v '^#' $2 | sort -u) | wc -l; }
# the rows of a cell of a fills table without the cell and the episode's number (columns 1 and 4)
body() { awk -F'\t' -v c=$2 -v j="$3" 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $h["cell"]==c && (j=="" || (j=="dec")==($h["job"]=="2026-12"))' $1 | cut -f2,3,5- | sort; }
gate() { # <label> <file a> <cell a> <file b> <cell b> [months of b] [months of a]
  local d; d=$(diff <(body $2 $3 "${7:-}") <(body $4 $5 "${6:-}") | grep -c '^[<>]' || true)
  echo "gate $R $1: $(body $2 $3 "${7:-}" | wc -l) / $(body $4 $5 "${6:-}" | wc -l) rows, $d different"
}
engine() {
  range $R; mkdir -p $S
  . $A/engine-lock.sh
  local first=--crossed-first-pass extra=
  [ -z "$OLD6" ] || { first=; extra=$OLD6; }
  list $S/list1.tsv "$([ -n "$OLD6" ] && echo 4 6 || echo 4)" $OLD4 $extra
  locked() { PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1; echo "lock taken $(date -u +%T)"; "$@"; p42_lock_release; exec 9>&-; echo "lock released $(date -u +%T)"; }
  locked run 1 $S/list1.tsv $first
  [ -z "$OLD6" ] || gate "6 ms v4 (pass 1, the stored pass's list) = stored 3506" $S/pass1/p0/fills.tsv 9106 $ES/$R/pass2/p0/fills.tsv 3506
  judge 1
  local n new last=2
  n=$(grep -vc '^#' $S/judge1/crossed.tsv); new=$(new_sends 1 $S/list1.tsv)
  list $S/list2.tsv "4 6" $S/list1.tsv $S/judge1/crossed.tsv
  echo "NEW-SENDS $R: judged $n, not in list 1: $new"
  locked run 2 $S/list2.tsv
  judge 2
  new=$(new_sends 2 $S/list2.tsv)
  echo "NEW-SENDS $R: second pass new $new of $n"
  if [ $((new * 10)) -gt $n ]; then
    list $S/list3.tsv "4 6" $S/list2.tsv $S/judge2/crossed.tsv
    locked run 3 $S/list3.tsv; judge 3; last=3
    echo "NEW-SENDS $R: third pass new $(new_sends 3 $S/list3.tsv)"
  fi
  echo $last > $S/last
  echo ENGINE-DONE
}
# `news <range>`: the 4 and 6 ms cells under the site's own names, the stop news (live's one-clock copies)
news() {
  range $R
  local last f p k off near at
  last=$(cat $S/last); s=$(date +%s)
  for k in 4 6; do
    off=250$k; near=910$k; rm -rf $S/new$k; mkdir -p $S/new$k/run/p0
    for f in $S/pass$last/p0/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at -v a=$off -v b=$near 'BEGIN{OFS="\t"} NR==1{print; next} $c==a{$c=1504; print} $c==b{$c=6101; print}' $f > $S/new$k/run/p0/${f##*/}
    done
    (cd $S/new$k && $NEW book stop-news --run run/p0 --cell 340$k:1504:$k:$k --cell $([ $k = 4 ] && echo 7101 || echo 7106):6101:$k:$k --ticks $TICKS --out sn --threads 6 > stop-news.tsv)
    for f in $S/new$k/sn/p0/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at -v a=340$k -v b=$([ $k = 4 ] && echo 7101 || echo 7106) 'NR==1 || $c==1504 || $c==a || $c==b' $f > $f.part; mv $f.part $f
    done
  done
  gate "4 ms live order = site's lots" $S/new4/sn/p0/fills.tsv 3404 $LIVE/sn/p0/fills.tsv 3404 "$J" "$J"
  gate "4 ms near limit = site's lots" $S/new4/sn/p0/fills.tsv 7101 $LIVE/sn/p0/fills.tsv 7101 "$J" "$J"
  wall news
}
# header-only tables for the grids not run
empty_grids() { local d=$1 p f; for p in 250 500 750; do mkdir -p $d/sn/p$p; for f in $d/sn/p0/*.tsv; do case ${f##*/} in cells.tsv) cp $f $d/sn/p$p/ ;; *) head -1 $f > $d/sn/p$p/${f##*/} ;; esac; done; done; }
# October - December 18 of the oct pass and December 1 - 25 of the dec pass, as the site's live October - December 25
merge() {
  local k f
  for k in 4 6; do
    mkdir -p $W/octdec$k/sn/p0; cp $W/oct/new$k/sn/p0/cells.tsv $W/octdec$k/sn/p0/
    for f in fills fills-parts rr-lots blow-orders; do
      { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["job"]!="2026-12"' $W/oct/new$k/sn/p0/$f.tsv
        awk 'NR>1' $W/dec/new$k/sn/p0/$f.tsv; } > $W/octdec$k/sn/p0/$f.tsv
    done
  done
}
# `walk <fj|augsep|oct>` with K = the road (6): books warmed for the exits and sends, the lots' stops priced, the walk
walk() {
  local K=${K:-6} D books N0
  range $R; books=$BOOKS; D=$W/$R/new$K
  [ $R = oct ] && { D=$W/octdec$K; N=/data/tk1125/week1225; TO=2026-12-25; books=$EX/A/all/store; }
  empty_grids $D; cd $D; room; s=$(date +%s)
  [ -d store ] || cp -a $books store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p0/fills.tsv > exits.tsv
  ram; $NEW book warm --list exits.tsv --store store --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p0/blow-orders.tsv > sends.tsv
  $NEW book warm --list sends.tsv --store store --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  $LOOK assembly --range $N $FROM $TO $D 0 0 0 --gaps --site-flight $K --tape $TICKS --out $D/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
  $NEW book walk --beyond-after --fills in/p0/fills.tsv --store store --stored-only \
    --stop-at 0,$K,$((2 * K)),$((100 + 2 * K)) --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
  # the quotes that price an exit at any size come from the build with `--quotes`
  $QW book walk --beyond-after --fills in/p0/fills.tsv --cells 340$K,$([ $K = 4 ] && echo 7101 || echo 7106) --store store --stored-only \
    --stop-at $K,$((100 + 2 * K)) --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out walk-site.tsv --quotes quotes.tsv > walk-site.summary 2> walk-site.err || { tail -20 walk-site.err; exit 1; }
  # The reader's broken lot (`fastturn/load.rs`, BABYUSDT of 5 June, a stored book pricing the exit 68 times the fill) is out of
  # every row, but the charge pool (cell 1504) knows it by its exact fill ms only and at 6 ms it fills 2 ms later: out by the second.
  awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} !($h["cell"]==1504 && $h["coin"]=="BABYUSDT" && $h["t_in_ms"]>=1780651800000 && $h["t_in_ms"]<1780651802000)' walk.tsv > walk.part
  echo "walk $R: the broken lot out of the charge pool, $(( $(wc -l < walk.tsv) - $(wc -l < walk.part) )) rows"
  mv walk.part walk.tsv
  # the two cells' walk for the quotes against the pass's walk, as `site-sets/srv.sh walk`
  pick() { awk -F'\t' -v a=340$K -v b=$([ $K = 4 ] && echo 7101 || echo 7106) 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2==a||$2==b{print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort | md5sum | cut -c1-32; }
  echo "walk $R: the quotes' walk $([ $(pick walk-site.tsv) = $(pick walk.tsv) ] && echo equal || echo DIFFER) to the pass's walk"
  wall walk
}
# a range with the file `<range>.other` belongs to the second unit (OTHER=1): the first one passes it by
if [ -n "$R" ] && [ -e $W/$R.other ] && [ -z "${OTHER:-}" ]; then echo "$R: the second unit's"; exit 0; fi
case $STAGE in
  engine) engine ;;
  news) news ;;
  merge) merge ;;
  walk) walk ;;
  *) echo "stage: engine | news | merge | walk"; exit 2 ;;
esac
