#!/bin/bash
# Glue: the two books that exist, exported again by the branch's exporter into a scratch page and compared with the served files
set -u
C=/data/tk1125/risk-set/site/code/tk1125; WK=/data/tk1125/week1225; S=/dev/shm/tk1125-rsv-page; py=/data/tk592/venv/bin/python; cd $C
one() { # layer book root
  P=$S/$1; mkdir -p $P/page/data/runs $P/page/data/book $P/stage
  $py wick_trades_export.py --page $P/page --layers $1 --retune-root $3 --stage $P/stage --procs 3 > $P/export.log 2>&1 || { tail -4 $P/export.log; return 1; }
  [ $1 = w5 ] && $py lev2/pairs.py index $P/page/data/runs/$2/trades/index.json $WK/out > /dev/null
  n=0; d=0; for f in $P/page/data/runs/$2/trades/*.json; do n=$((n+1)); cmp -s $f /data/pages/ml/data/runs/$2/trades/${f##*/} || { d=$((d+1)); [ $d -le 2 ] && echo "$1 differs ${f##*/}"; }; done
  b=0; e=0; for f in $P/page/data/book/*.json; do b=$((b+1)); cmp -s $f /data/pages/ml/data/book/${f##*/} || e=$((e+1)); done
  echo "$1 $2: trade files $n (served $(ls /data/pages/ml/data/runs/$2/trades | wc -l)), different $d; tick files $b, different $e"
}
one w5 wk-step $WK/site & one w4 wk-line4 $WK/site-whole & wait
