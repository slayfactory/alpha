#!/usr/bin/env bash
# TK-828 / PS-1139 T1: plant (once) + the unchanged TK-671 pipeline on three planted tables in parallel (2 threads each, <= 6 cores).
#   systemd-run --unit=tk828-t1 -p MemoryMax=40G bash /data/p42-tk828/code/run_t1.sh [tag=t1] [qa=0.8] [ks="0.5 1 2"]
set -uo pipefail
R=/data/p42-tk828; C=/data/p42-tk671/code/p; PY=/data/tk592/venv/bin/python; H=$R/code
mkdir -p $R/log
TAG=${1:-t1}; QA=${2:-0.8}; KS=${3:-0.5 1 2}
$PY $H/plant.py --out $R --tag $TAG --qa $QA --ks "${KS// /,}" > $R/log/plant-$TAG.log 2>&1 || { echo "PLANT-FAIL" > $R/$TAG-DONE; exit 1; }
one() {
  K=$1; D=$R/$TAG-k$K/data; O=$R/$TAG-k$K/fit; L=$R/log/$TAG-k$K.log
  mkdir -p $O; [ -e $O/long ] || ln -s /data/p42-tk671/fit/long $O/long
  $PY $C/tk671_fit.py --side short --data $D/short.parquet --out $O/short --threads 2 --step nstar >> $L 2>&1; echo "nstar rc=$?" >> $L
  $PY $C/tk671_fit.py --side short --data $D/short.parquet --out $O/short --threads 2 --step months >> $L 2>&1; echo "months rc=$?" >> $L
  $PY $C/tk671_report.py --data-dir $D --fit-dir $O --out $R/$TAG-k$K/report --sb-dir /data/p42-tk671/code/sb --threads 2 >> $L 2>&1; echo "report rc=$?" >> $L
}
for K in $KS; do one $K & done
wait
grep -h "rc=" $R/log/$TAG-k*.log | paste -sd' ' > $R/$TAG-DONE
