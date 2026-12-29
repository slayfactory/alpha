#!/bin/bash
# Glue: TK-1125 H-640 (`kb/task/TK-1125/double-gas.md`), on srv. `quotes` = `book walk --quotes` of version 4's cell and the
# sticks' over their stored books (no engine pass); `read <flight> <v4 cell> <s cell, 0 = none> <v4 dir fj> <v4 dir oct>` =
# `alpha-look assembly --brake-gas`. Computes nothing. Binary built from this branch in $W/tgt.
# usage: run.sh quotes | run.sh read <out name> <flight:v4:s> <v4 dir fj> <v4 dir oct> <quotes v4 fj> <quotes v4 oct>
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-gas; Q=$W/q; SS=/tmp/tk1125-ss; PO=/tmp/tk1125-po; TICKS=/data/p42-tk599/tick-store
NF=/data/tk1125/newdays/2026-02-01_2026-07-31; NO=/data/tk1125/newdays/2026-10-01_2026-12-18-warm
walk() { # <tag> <pass dir> <cell> <flight>
  cd $2
  nice -n 10 /tmp/tk1125-site/bin/alpha-wickentry book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv \
    --cells $3 --store store --stored-only --stop-at $4,$((100 + 2 * $4)) --ticks $TICKS \
    --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" --grid-mo 0:125,250:187,500:0,750:62 --threads 2 \
    --out $Q/walk-$1.tsv --quotes $Q/quotes-$1.tsv > $Q/$1.summary 2> $Q/$1.err || { echo FAIL $1; grep -m3 -iE 'error|panic' $Q/$1.err; exit 1; }
  pick() { awk -F'\t' -v c=$3 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2==c{print $2,$3,$5,$8,$10,$h["real_px"],$h["own_px"]}' $1 | sort | md5sum | cut -c1-32; }
  a=$(pick $Q/walk-$1.tsv _ $3); b=$(pick walk.tsv _ $3)
  echo "$1 walk $([ $a = $b ] && echo equal || echo DIFFER) quotes $(wc -l < $Q/quotes-$1.tsv)"
}
case $1 in
  quotes)
    mkdir -p $Q
    for R in fj oct; do walk v4-$R $PO/$R/new4 7101 4 & walk s-$R $SS/$R/v 8704 4 & wait; done ;;
  read)
    O=$W/$2; mkdir -p $O
    s=$(date +%s)
    nice -n 5 $W/tgt/release/alpha-look assembly --brake-gas --stick-cells $3 \
      --range $NF 2026-02-01 2026-07-31 $4 0 0 0 --range $NO 2026-10-01 2026-12-18 $5 0 0 0 \
      --second-range $NF 2026-02-01 2026-07-31 $SS/fj/v 0 0 0 --second-range $NO 2026-10-01 2026-12-18 $SS/oct/v 0 0 0 \
      --quotes $6 $7 $([ ${3##*:} = 0 ] || echo $Q/quotes-s-fj.tsv $Q/quotes-s-oct.tsv) \
      --tape $TICKS --threads ${THREADS:-6} --out $O > $O/run.log 2>&1 || { tail -20 $O/run.log; exit 1; }
    echo "wall read $2 $(( $(date +%s) - s )) s" ;;
esac
echo DONE
