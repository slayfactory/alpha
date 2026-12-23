#!/bin/sh
# Glue: TK-1125 PS-1508, the walk of every lot of the map through the real books (cells 1700 - 1729; 1730 is the gate's) through an overlay of
# the book store in /dev/shm (hours it lacks are fetched into the overlay, not onto `/`); computes nothing. The overlay is removed at the end.
# systemd-run --unit=tk1125-recheck-walk --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/recheck/walk.sh
set -eu
P=/data/tk1125/recheck; S=/dev/shm/tk1125-recheck-store; BIN=/data/tk1125/next-extreme/alpha-wickentry.8d332bbe
cd $P
while systemctl is-active --quiet tk1125-recheck; do sleep 10; done
grep -q '^DONE' run.log || { echo "the engine turn did not finish"; exit 1; }
if grep -qE "gate(1504|-dead-keys) DIFFER" run.log; then echo "a gate DIFFERs"; exit 1; fi
[ -d $S ] || cp -as /data/tk1125/book-store $S
fills=
for p in 0 500 250 750; do fills="$fills run/p$p/fills.tsv"; done
cells=$(seq -s, 1700 1729)
s=$(date +%s)
$BIN book walk --fills $fills --cells $cells --store $S --threads 6 --out walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
echo "walk wall $(( $(date +%s) - s )) s rows $(wc -l < walk.tsv) overlay $(du -sh $S | cut -f1) size $(du -sh walk.tsv | cut -f1)"
rm -rf $S
echo DONE
