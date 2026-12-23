#!/bin/sh
# Glue: TK-1125 H-491, PS-1526, `book noliq` over the stored pair 1700 / 1715 of the re-check map; computes nothing.
# systemd-run --unit=tk1125-noliq --wait --collect -p MemoryMax=16G -p CPUQuota=400% sh /data/tk1125/noliq/run.sh blind|money
set -eu
P=/data/tk1125/noliq; R=/data/tk1125/recheck; BIN=$P/alpha-wickentry
cd $P
s=$(date +%s)
[ "${1:-blind}" = money ] && flag=--money || flag=
$BIN book noliq --run $R/run/p0 $R/run/p500 $R/run/p250 $R/run/p750 --walk $R/walk.tsv --days /data/tk1125/blow-elsewhere/days.tsv \
  --site /data/tk1125/new-highs/site.tsv --liq /data/liq-vendor/all --out ${1:-blind} --threads 4 $flag > ${1:-blind}.log 2>&1 || { tail -20 ${1:-blind}.log; exit 1; }
echo "wall $(( $(date +%s) - s )) s"
for f in ${1:-blind}/*.tsv; do echo "== $f"; done
