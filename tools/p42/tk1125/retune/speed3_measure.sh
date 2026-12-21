#!/bin/bash
# TK-1125 engine speed-up 3: the measure under ONE hold of the engine lock (no pkill, nothing killed; flock waits).
#   usage on srv: bash speed3_measure.sh <baseline binary> <new binary>
# 1. the baseline binary (master = speed-up 2) and the new binary on the same 2 991 cells, 8 threads, perf on, one after the other (same lock hold, load sampled before each),
#    compared with run K's stored outputs (3 sum columns 1e-9 abs / 1e-12 rel, the rest byte-equal).
# 2. the same single-thread probe as speed_chain_final.sh (12 coins x 300 cells): baseline, new at 1 thread and at 8 threads, byte comparison of book / cells / coin3 (the per-change CPU).
set -u
BASE=${1:?baseline binary}; NEW=${2:?new binary}
W=/data/tk1125/engine-speed; K=/data/tk1125/retune-k/edge; CK=/data/tk1125/retune-k/cells-k.tsv
cd $W
exec 9>>/data/p42-engine.lock
flock 9
echo "lock taken $(date +%T)"
ONLY=$(cat /data/tk1125/retune-v3/ctx/one/2026-1*/windows.tsv | cut -f2 | grep USDT | sort -u | awk "NR%12==1" | paste -sd,)
for pair in "m5:$BASE" "n5:$NEW"; do
  L=${pair%%:*}; B=${pair#*:}
  echo "load before ${L}_full: $(cut -d' ' -f1-3 /proc/loadavg), cores $(nproc)"
  STAGE=edge PERF=1 bash speed_nl.sh ${L}_full $B $CK
  python3 speed_cmpcols.py $W/${L}_full/book.tsv $K/book.tsv
  for f in cells coin3; do cmp <(grep -v '^#' $W/${L}_full/$f.tsv) <(grep -v '^#' $K/$f.tsv) >/dev/null 2>&1 && echo "$f.tsv: equal to run K" || echo "$f.tsv: differs from run K"; done
done
export STAGE=probe
for pair in "m5_1t:$BASE:1" "n5_1t:$NEW:1" "n5_8t:$NEW:8"; do
  IFS=: read -r L B T <<< "$pair"
  echo "load before probe_$L: $(cut -d' ' -f1-3 /proc/loadavg)"
  THREADS=$T ONLY=$ONLY bash speed_nl.sh probe_$L $B s300.tsv
done
unset STAGE
for f in book cells coin3; do
  echo "$f: m5_1t vs n5_1t $(cmp $W/probe_m5_1t/$f.tsv $W/probe_n5_1t/$f.tsv >/dev/null 2>&1 && echo EQUAL || echo DIFF), n5_1t vs n5_8t $(cmp $W/probe_n5_1t/$f.tsv $W/probe_n5_8t/$f.tsv >/dev/null 2>&1 && echo EQUAL || echo DIFF)"
done
echo "measure done $(date +%T)"
