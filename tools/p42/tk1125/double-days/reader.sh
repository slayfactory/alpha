#!/bin/bash
# Glue: TK-1125 В-402, after the engine passes (`engine.sh`): the exit news, the books, the walk and the books at the exits of
# version 4's lots for each block, then the tables. Computes nothing: `book` and the reader do.
# `months` = the month rows and the whole ranges at 4 ms alone, first; `read` = everything (3 ms, bad case, stress, worst).
# The tables of `alpha-rows` (`fast-rows.md`): `rewarm` = the books again (the scratch is gone, `v/` came back from the box),
# `dump` = the tables of the flights in CLOCKS into TABLES. The 6 / 8 ms flights: the same stages with the env of `engine.sh`'s
# second pass: W=/tmp/tk1125-dd/f68 NEWCELLS="3506 3508 3706 3708" VARIANTS="8506:6:2 8508:8:2 8706:6:2 8708:8:2"
# QCELLS=8506,8508 QSTOP=6,8 CLOCKS="6:8506:8706 8:8508:8708"
# usage: [RANGES=dec|as] reader.sh <news|walk|quotes|months|read>...   (a systemd-run unit with -p EnvironmentFile=/root/.chft.env)
set -euo pipefail
export LC_ALL=C
W=${W:-/tmp/tk1125-dd}; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a; DAY=${DAY:-/dev/shm/tk1125-day29}; AS=/data/tk1125/augsep
LAST=${LAST:-2026-12-29}; BUILD=${BUILD:-/dev/shm/tk1125-dec29}
OWN=${OWN:-/dev/shm/tk1125-dd/bin/alpha-look}
GRIDS="0 500 250 750"
NEWCELLS=${NEWCELLS:-"3503 3504 3703 3704"}
VARIANTS=${VARIANTS:-"8503:3:2 8504:4:2 8703:3:2 8704:4:2"}
QCELLS=${QCELLS:-8503,8504}; QSTOP=${QSTOP:-3,4}
CLOCKS=${CLOCKS:-"3:8503:8703 4:8504:8704"}
TABLES=${TABLES:-/tmp/tk1125-dd/tables}
SIGNAL="mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42"
GRIDMO=0:125,250:187,500:0,750:62
block() {
  R=$1
  case $R in
    dec) N=$DAY/range; TICKS=$DAY/store; FROM=${DD_FROM:-2026-12-19}; TO=$LAST; SINCE=1797638400000; LOOK=$BUILD/bin/alpha-look
      # the walkers of the 29.12 day run: they may open the tape of that day
      WALK=$BUILD/bin/alpha-wickentry; QWALK=$WALK; TAPE="--tape $DAY/store"; CHARGE=$DAY/pass/new/sn ;;
    as) N=$AS; TICKS=/data/p42-tk599/tick-store; FROM=2026-08-01; TO=2026-09-30; SINCE=0; LOOK=$OWN
      WALK=$NEW; QWALK=/tmp/tk1125-site/bin/alpha-wickentry; TAPE=; CHARGE=$AS/sealed-final/sn ;;
  esac
  S=$W/$R; V=$S/v
}
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s"; }
room() { [ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 2000 ] || { echo "STOP: under 2000 MB on /tmp"; exit 1; }; }
column() { head -1 $1 | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'; }

news() {
  local s=$(date +%s) p x y n at yat c f copies=
  room; rm -rf "${V:?}"; mkdir -p $V
  for c in $NEWCELLS; do f=$((10#${c:2:2})); copies="$copies --cell 8${c:1}:$c:$f:$f"; done
  local K=$(cat $S/last)
  (cd $V && $NEW book stop-news --run $S/pass$K/p0 $S/pass$K/p500 $S/pass$K/p250 $S/pass$K/p750 $copies --ticks $TICKS --out sn --threads ${THREADS:-6} > stop-news.tsv)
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
  ln -sfn $S/books store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  $NEW book warm --list exits.tsv --store $S/books --warm-min 90 --threads ${THREADS:-6} > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  $NEW book warm --list sends.tsv --store $S/books --warm-min 90 --threads ${THREADS:-6} > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  wall warm; s=$(date +%s); room
  $LOOK assembly --range $N $FROM $TO $V 0 0 0 --variants $VARIANTS --gaps --no-crossing-ok --tape $TICKS --out $V/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
  wall gaps; s=$(date +%s)
  # PAR grids at a time: four at once were killed at an 8 GB limit, so four need a unit of 16 GB
  for p in $GRIDS; do
    $WALK book walk --beyond-after --fills in/p$p/fills.tsv --store store --stored-only $TAPE \
      --stop-at 0,2,3,4,6,8,16,103,104,106,108,112,116,132 --ticks $TICKS --signal "$SIGNAL" \
      --grid-mo $GRIDMO --threads ${WALK_THREADS:-3} --out walk-p$p.tsv > walk-p$p.summary 2> walk-p$p.err &
    pids="$pids $!"
    [ $(echo $pids | wc -w) -lt ${PAR:-4} ] || { for x in $pids; do wait $x || { tail -n 5 walk-p*.err; exit 1; }; done; pids=; }
  done
  for x in $pids; do wait $x || { tail -n 5 walk-p*.err; exit 1; }; done
  head -1 walk-p0.tsv > walk.tsv
  for p in $GRIDS; do
    [ "$(head -1 walk-p$p.tsv)" = "$(head -1 walk.tsv)" ] || { echo "walk headers differ: p$p"; exit 1; }
    tail -n +2 walk-p$p.tsv >> walk.tsv; rm walk-p$p.tsv
  done
  wc -l walk.tsv; wall walk
}
# the books at the exits of version 4's lots (f's larger order is walked on them); their prices are checked against the walk's
quotes() {
  local s=$(date +%s) a b Q=$W/q
  mkdir -p $Q; cd $V
  $QWALK book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv \
    --cells $QCELLS --store store --stored-only $TAPE --stop-at $QSTOP --ticks $TICKS --signal "$SIGNAL" --grid-mo $GRIDMO --threads ${WALK_THREADS:-3} \
    --out $Q/walk-$R.tsv --quotes $Q/quotes-$R.tsv > $Q/$R.summary 2> $Q/$R.err || { echo FAIL $R; tail -5 $Q/$R.err; exit 1; }
  pick() { awk -F'\t' -v want="^(${QCELLS/,/|})\$" 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2~want{print $2,$3,$5,$8,$10,$h["real_px"],$h["own_px"]}' $1 | sort | md5sum | cut -c1-32; }
  a=$(pick $Q/walk-$R.tsv); b=$(pick walk.tsv)
  echo "$R quotes' walk $([ $a = $b ] && echo equal || echo DIFFER), $(wc -l < $Q/quotes-$R.tsv) quotes"
  [ $a = $b ] || exit 1
  wall quotes
}
# the book store of a range again: links to the stored ones, then what the exits and the sends of `v/` still miss
rewarm() {
  local s=$(date +%s) from
  mkdir -p $S/books
  case $R in
    dec) from="$DAY/pass/all/store" ;;
    as) from="/tmp/tk1125-exam2/B/new/store /tmp/tk1125-exam/B/new/store" ;;
  esac
  for x in $from; do cp -asn $x/. $S/books/ 2>/dev/null || true; done
  room; cd $V
  ln -sfn $S/books store
  $NEW book warm --list exits.tsv --store $S/books --warm-min 90 --threads 4 > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  $NEW book warm --list sends.tsv --store $S/books --warm-min 90 --threads 4 > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  wall rewarm
}
dump() {
  local s=$(date +%s) L=$W/dump-$R.log
  mkdir -p $TABLES
  $OWN assembly --range $N $FROM $TO $V 0 0 0 --second-range $N $FROM $TO $V 0 0 0 --sticks double-dump --stick-cells $CLOCKS \
    --quotes $W/q/quotes-$R.tsv --tape $TICKS --threads 4 --out $TABLES > $L 2>&1 || { tail -20 $L; exit 1; }
  grep -E "^(gate|books|dump)" $L || true
  wall dump
}
# <months|read>: the ranges asked (both by default, the earlier first)
read_tables() {
  local s=$(date +%s) A= B= Q= r stage=double-days cells="3:8503:8703 4:8504:8704" O=$W/out
  [ $1 != months ] || { stage=double-days-months; cells=4:8504:8704; O=$W/out-months-$(echo ${RANGES:-as dec} | tr ' ' '-'); }
  for r in ${RANGES:-as dec}; do
    block $r
    A="$A --range $N $FROM $TO $V 0 0 0"; B="$B --second-range $N $FROM $TO $V 0 0 0"; Q="$Q $W/q/quotes-$r.tsv"
  done
  mkdir -p $O; R=$(echo ${RANGES:-as dec} | tr ' ' '-')
  $OWN assembly $A $B --sticks $stage --stick-cells $cells --quotes $Q --tape $DAY/store --threads ${THREADS:-8} --out $O > $O/run.log 2>&1 || { tail -20 $O/run.log; exit 1; }
  wall $1
}

for STAGE in "$@"; do
  if [ $STAGE = read ] || [ $STAGE = months ]; then read_tables $STAGE; continue; fi
  for R in ${RANGES:-dec as}; do
    block $R
    $STAGE $R
  done
done
echo DONE
