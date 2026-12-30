#!/bin/bash
# Glue: TK-1125 print by print, after the engine passes: the exit news, the books, the walk, the books at version 4's exits and
# the 4 ms lots table of one mode, the stages of `double-days/reader.sh` with the two cells 3504 / 3704. Computes nothing:
# `book` and the readers do.    usage: MODE=twin|p reader.sh <fj|oct|as|dec>...   (a unit with -p EnvironmentFile=/root/.chft.env)
set -euo pipefail
. "$(dirname "$0")/env.sh"
VARIANTS="8504:4:2 8704:4:2"
SIGNAL="mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42"
GRIDMO=0:125,250:187,500:0,750:62
column() { head -1 $1 | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'; }
news() {
  local s=$(date +%s) p x y n at yat K
  room; rm -rf "${V:?}"; mkdir -p $V; K=$(cat $S/last)
  (cd $V && $NEW book stop-news --run $S/pass$K/p0 $S/pass$K/p500 $S/pass$K/p250 $S/pass$K/p750 --cell 8504:3504:4:4 --cell 8704:3704:4:4 --ticks $TICKS --out sn --threads 6 > stop-news.tsv)
  for p in $GRIDS; do
    for x in $V/sn/p$p/*.tsv; do
      at=$(column $x); at=${at:-1}; n=${x##*/}
      awk -F'\t' -v c=$at 'NR==1 || substr($c,1,1)=="8"' $x > $x.part; mv $x.part $x
      # live's cell (1504) of the stored run: the pool of the charge of an exit without a book
      y=$CHARGE/p$p/$n
      [ "$(head -1 $x)" = "$(head -1 $y)" ] || { echo "header differs: $x $y"; exit 1; }
      yat=$(column $y); yat=${yat:-1}
      awk -F'\t' -v c=$yat -v since=$SINCE 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; t=("t_in_ms" in h) ? h["t_in_ms"] : ("t_blow_ms" in h) ? h["t_blow_ms"] : 0; next} $c=="1504" && (!t || $t+0>=since)' $y >> $x
    done
  done
  wall news
}
walk() {
  local s=$(date +%s) p x pids=
  room; cd $V
  [ -d $S/books ] || cp -as $BOOKS $S/books
  ln -sfn $S/books store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  ram; $NEW book warm --list exits.tsv --store $S/books --warm-min 90 --threads 6 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  $NEW book warm --list sends.tsv --store $S/books --warm-min 90 --threads 6 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  wall warm; s=$(date +%s); room
  $LOOK assembly --range $N $FROM $TO $V 0 0 0 --variants $VARIANTS --gaps --no-crossing-ok --tape $TICKS --out $V/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
  wall gaps; s=$(date +%s)
  for p in $GRIDS; do
    $WALK book walk --beyond-after --fills in/p$p/fills.tsv --store store --stored-only $TAPE \
      --stop-at 0,2,3,4,6,8,16,103,104,106,108,112,116,132 --ticks $TICKS --signal "$SIGNAL" \
      --grid-mo $GRIDMO --threads 2 --out walk-p$p.tsv > walk-p$p.summary 2> walk-p$p.err &
    pids="$pids $!"
    # PAR grids at a time: four of February - July were killed at a 24 GB limit
    [ $(echo $pids | wc -w) -lt ${PAR:-2} ] || { for x in $pids; do wait $x || { tail -n 5 walk-p*.err; exit 1; }; done; pids=; }
  done
  for x in $pids; do wait $x || { tail -n 5 walk-p*.err; exit 1; }; done
  head -1 walk-p0.tsv > walk.tsv
  for p in $GRIDS; do
    [ "$(head -1 walk-p$p.tsv)" = "$(head -1 walk.tsv)" ] || { echo "walk headers differ: p$p"; exit 1; }
    tail -n +2 walk-p$p.tsv >> walk.tsv; rm walk-p$p.tsv
  done
  wc -l walk.tsv; wall walk
}
quotes() {
  local s=$(date +%s) a b Q=$W/q
  mkdir -p $Q; cd $V
  $QWALK book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv \
    --cells 8504 --store store --stored-only $TAPE --stop-at $QSTOP --ticks $TICKS --signal "$SIGNAL" --grid-mo $GRIDMO --threads 3 \
    --out $Q/walk-$R.tsv --quotes $Q/quotes-$R.tsv > $Q/$R.summary 2> $Q/$R.err || { echo FAIL $R; tail -5 $Q/$R.err; exit 1; }
  pick() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2=="8504"{print $2,$3,$5,$8,$10,$h["real_px"],$h["own_px"]}' $1 | sort | md5sum | cut -c1-32; }
  a=$(pick $Q/walk-$R.tsv); b=$(pick walk.tsv)
  echo "$R quotes' walk $([ $a = $b ] && echo equal || echo DIFFER), $(wc -l < $Q/quotes-$R.tsv) quotes"
  [ $a = $b ] || exit 1
  wall quotes
}
# The reader holds a written $ of the present rule for February - July and 1 October - 18 December and stops when version 4
# makes another sum, which is what `p` is for: there the same reader rebuilt to print and go on (`build.sh`) dumps the table.
dump() {
  local s=$(date +%s) L=$W/dump-$R.log own=$OWN
  mkdir -p $W/tables
  if [ $MODE = p ] && { [ $R = fj ] || [ $R = oct ]; }; then
    own=/data/tk1125/print-by-print/bin/alpha-look.gate
    until [ -x $own ]; do sleep 10; done
  fi
  $own assembly --range $N $FROM $TO $V 0 0 0 --second-range $N $FROM $TO $V 0 0 0 --sticks double-dump --stick-cells 4:8504:8704 \
    --quotes $W/q/quotes-$R.tsv --tape $TICKS --threads 4 --out $W/tables > $L 2>&1 || { tail -20 $L; exit 1; }
  grep -E "^(gate|books|dump)" $L || true
  wall dump
}
for R in "$@"; do
  block $R
  for st in ${STAGES:-news walk quotes dump}; do $st; done
  echo "READER-DONE $MODE $R"
done
