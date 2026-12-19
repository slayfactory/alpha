#!/bin/bash
# TK-1125 «flat with spikes», the registered run (PS-1431, SPEC v3): the gate of the 20 `--grid fs` cells on ONE part per month (A-r3-ph0, B-r3-ph0), then `alpha-wickfit fsrun`.
# Glue only: the computing code is Rust (В-339). Run on srv under `flock /data/p42-engine.lock systemd-run --unit=tk1125-fs ...` (one engine at a time).
# `main` = the registered reading (source-fail coins: price features unknown); `sens` = the same without the list (SPEC § 5.10: printed, labels nothing).
set -u
R=/data/tk1125/flat-spikes
BF=${BF:-$R/bin/alpha-wickfit}
K42=/data/bars/k42
SF=/data/tk1125/trend-filter-v6/source/source-fail.txt
OUT=$R/run
FA=/data/tk1125/wickwalk/in/fills-r3-ph0.tsv
FB=/data/tk1125/r7-month-b/run/entries/fills-r3-ph0.tsv
LA=/data/tk1125/equity/out/A-onepos/fills-ctrl-live-onepos.tsv
EA=/data/tk1125/equity/out/A-onepos/episodes-ctrl-live-onepos.tsv
LB=/data/tk1125/equity/out/B-onepos/fills-ctrl-live-onepos.tsv
EB=/data/tk1125/equity/out/B-onepos/episodes-ctrl-live-onepos.tsv
mkdir -p $OUT/logs
RT=$OUT/run.txt
{
  echo "# TK-1125 flat with spikes run (PS-1431, SPEC v3) $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "binary: $(md5sum $BF)"
  echo "g42 files: $(ls $K42/*.g42 | wc -l); listing md5 (name, size, mtime): $(ls -l --time-style=+%s $K42/*.g42 | awk '{print $5,$6,$7}' | md5sum | cut -d' ' -f1)"
  echo "k42 files: $(ls $K42/*.k42 | wc -l)"
  echo "base fills A: $(sha256sum $FA | cut -d' ' -f1)  $FA"
  echo "base fills B: $(sha256sum $FB | cut -d' ' -f1)  $FB"
  echo "source-fail list: $(wc -l < $SF) lines, md5 $(md5sum $SF | cut -d' ' -f1)"
} | tee $RT
rc_all=0
for V in main sens; do
  SFARG=""
  [ $V = main ] && SFARG="--price-unknown-syms $SF"
  for m in A B; do
    if [ $m = A ]; then P=A-r3-ph0; F=$FA; MON=2026-10-14:2026-11-13; else P=B-r3-ph0; F=$FB; MON=2026-09-14:2026-10-13; fi
    s=$(date +%s.%N)
    $BF regime --grid fs --part $P=$F --k42 $K42 --g42 $K42 --month $MON --e1 50 $SFARG --out $OUT/gate-$V-$m --threads 8 > $OUT/logs/gate-$V-$m.json 2> $OUT/logs/gate-$V-$m.err
    rc=$?; rc_all=$((rc_all+rc))
    echo "WALL gate $V $m rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $RT
  done
  s=$(date +%s.%N)
  $BF fsrun --month A:A-r3-ph0:$FA:$LA:$EA:$OUT/gate-$V-A --month B:B-r3-ph0:$FB:$LB:$EB:$OUT/gate-$V-B --out $OUT/fsrun-$V --source-fail $SF > $OUT/logs/fsrun-$V.out 2> $OUT/logs/fsrun-$V.err
  rc=$?; rc_all=$((rc_all+rc))
  echo "WALL fsrun $V rc=$rc $(awk -v a=$s -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}') s" | tee -a $RT
  cat $OUT/logs/fsrun-$V.out | tee -a $RT
  for m in A B; do echo "e1 $V $m: $(cat $OUT/gate-$V-$m/e1.txt 2>/dev/null)" | tee -a $RT; done
done
echo "rc_sum=$rc_all" | tee -a $RT
exit $rc_all
