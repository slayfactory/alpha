#!/bin/bash
# Glue: TK-1125 (PS-1524), only after the blind counts are pushed: the walk of every lot of 1504, 1951 and 1952 through the real books (an
# overlay of the book store in /dev/shm, removed at the end) and `book turn --walk`. Computes nothing.
# BIN=... systemd-run --unit=tk1125-quiet2-money --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env bash /data/tk1125/quiet2/money.sh
set -eu
P=/data/tk1125/quiet2; S=/dev/shm/tk1125-quiet2-store; W=$P/walk.tsv; BIN=${BIN:?the md5-named binary}
cd $P
mkdir -p tables
grep -q '^DONE' run.log || { echo "the engine turn did not finish"; exit 1; }
if grep -q "DIFFER" run.log; then echo "a gate DIFFERs"; exit 1; fi
[ -d $S ] || cp -as /data/tk1125/book-store $S
trap 'rm -rf $S' EXIT
fills=
for p in 0 500 250 750; do fills="$fills run/p$p/fills.tsv"; done
s=$(date +%s)
$BIN book walk --fills $fills --cells 1504,1951,1952 --store $S --threads 6 --out $W > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
echo "walk wall $(( $(date +%s) - s )) s rows $(wc -l < $W) overlay $(du -sh $S | cut -f1)"
s=$(date +%s)
$BIN book turn --run run/p0 run/p500 run/p250 run/p750 --days /data/tk1125/blow-elsewhere/days.tsv --walk $W --out tables
echo "read wall $(( $(date +%s) - s )) s"
gzip -f $W; du -sh $P; df -h / | tail -1
echo DONE
