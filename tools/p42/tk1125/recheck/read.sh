#!/bin/sh
# Glue: TK-1125 PS-1508, the tables of the re-check map (`book recheck`); computes nothing. ages.json = the listing dates of one public request.
# systemd-run --unit=tk1125-recheck-read --wait --collect -p MemoryMax=16G -p CPUQuota=600% sh /data/tk1125/recheck/read.sh
set -eu
P=/data/tk1125/recheck; BIN=$P/alpha-wickentry
cd $P
grep -q '^DONE' walk.log || { echo "the walk did not finish"; exit 1; }
[ -s ages.json ] || cp /data/tk1125/critic-recheck/onboard.json ages.json
s=$(date +%s)
$BIN book recheck --run run/p0 run/p500 run/p250 run/p750 --walk walk.tsv --days /data/tk1125/blow-elsewhere/days.tsv --ages ages.json --list-walk /data/tk1125/line-wait/walk.tsv --out tables --threads 6 > read.summary 2> read.err || { tail -20 read.err; exit 1; }
echo "read wall $(( $(date +%s) - s )) s"
cat read.summary
