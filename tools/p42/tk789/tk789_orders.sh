#!/bin/bash
# TK-789: журнал заявок и сетапа (--keep-orders) R2 на живом движке (TK-800, 82b36f288) по окнам 01.01–24.09;
# сделки сверяются cmp с /data/p42-tk800/out-fix1/<окно>/r2/short-trades.csv. Только srv:  bash tk789_orders.sh [<бинарь>]
set -u
cd /data/p42-tk789
B=${1:-/data/p42-live/bin/alpha-master.82b36f288}
R2="tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240"
echo "r2 $R2" > variants-orders.txt
T=/data/p42-tk621
run() { # w t0 syms
  P42_T0=$2 P42_SIDES=short $B breakout tick --cache $T/$1/cache --trades $T/$1/aggtrades --variants variants-orders.txt --out orders/$1 --symbols "$(cat $3)" \
    --threads 6 --cap-gb 20 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 \
    --graph /data/p42-review/fx300rk-jw33-0221/graph.json --keep-orders > orders/$1.log 2>&1
  rc=$?
  cmp -s orders/$1/r2/short-trades.csv /data/p42-tk800/out-fix1/$1/r2/short-trades.csv && s=SAME || s=DIFF
  echo "$1 rc=$rc trades $s" >> orders/run.txt
}
mkdir -p orders; : > orders/run.txt
U=/data/p42-tk700/universe
run m01 2025-12-12 $U/m01.txt; run m02 2026-01-12 $U/m02.txt; run m03 2026-02-09 $U/m03.txt; run m04 2026-03-12 $U/m04.txt
run m05 2026-04-11 $U/m05.txt; run m06 2026-05-12 $U/m06.txt; run wa 2026-06-17 $T/wa/symbols-crypto.txt; run wb 2026-07-25 $T/wb/symbols-crypto.txt
touch orders/DONE
