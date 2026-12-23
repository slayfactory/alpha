#!/bin/bash
# Glue: TK-1125 H-497 (PS-1518), only after the blind counts are pushed: the walk of every lot of the 16 cells through the real books (an
# overlay of the book store in /dev/shm, removed at the end) and `book delay --walk` (the books, bands, the decision numbers, row 4).
# Computes nothing.
# BIN=... systemd-run --unit=tk1125-delay-money --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env bash /data/tk1125/delay/money.sh
set -eu
P=/data/tk1125/delay; S=/dev/shm/tk1125-delay-store; BIN=${BIN:?the md5-named binary}
CELLS=1504,1801,1802,1803,1805,1806,1808,1812,1820,1840,1902,1908,1920,2002,2008,2020
cd $P
grep -q '^DONE' run.log || { echo "the engine turn did not finish"; exit 1; }
if grep -q "gate1504 DIFFER" run.log; then echo "the gate DIFFERs"; exit 1; fi
[ -d $S ] || cp -as /data/tk1125/book-store $S
fills=
for p in 0 500 250 750; do fills="$fills run/p$p/fills.tsv"; done
s=$(date +%s)
$BIN book walk --fills $fills --cells $CELLS --store $S --threads 6 --out /dev/shm/tk1125-delay-walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
echo "walk wall $(( $(date +%s) - s )) s rows $(wc -l < /dev/shm/tk1125-delay-walk.tsv) overlay $(du -sh $S | cut -f1)"
s=$(date +%s)
$BIN book delay --run run/p0 run/p500 run/p250 run/p750 --days /data/tk1125/blow-elsewhere/days.tsv --walk /dev/shm/tk1125-delay-walk.tsv --out tables --threads 6
echo "read wall $(( $(date +%s) - s )) s"
du -sh $P; df -h / | tail -1
echo DONE
