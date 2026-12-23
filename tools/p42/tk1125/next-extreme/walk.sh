#!/bin/sh
# Glue: TK-1125 PS-1495, the real-book walk of the wx lots, source 5 % (cells 401 / 1401 / 2401) then 4 % (421 / 1421 / 2421); computes nothing.
# systemd-run --unit=tk1125-wx-walk --collect -p MemoryMax=16G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/next-extreme/walk.sh
set -eu
P=/data/tk1125/next-extreme; cd $P
md5sum alpha-wickentry
for src in 5:401,1401,2401 4:421,1421,2421; do
  n=${src%%:*}; ids=${src#*:}; s=$(date +%s); fills=
  for p in 0 500 250 750; do
    mkdir -p /dev/shm/tk1125-wx/$n/p$p
    awk -F'\t' -v ids=",$ids," 'NR==1||index(ids,","$1",")' run/p$p/fills.tsv > /dev/shm/tk1125-wx/$n/p$p/fills.tsv
    fills="$fills /dev/shm/tk1125-wx/$n/p$p/fills.tsv"
  done
  ./alpha-wickentry book walk --fills $fills --store /data/tk1125/book-store --discard --cap-own --threads 3 --out walk$n.tsv > walk$n.summary 2> walk$n.err || { tail -20 walk$n.err; exit 1; }
  echo "walk$n wall $(( $(date +%s) - s )) s rows $(wc -l < walk$n.tsv) $(du -sh . | cut -f1) free $(df --output=avail -BG / | tail -1)"
done
rm -r /dev/shm/tk1125-wx
