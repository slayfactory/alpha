#!/bin/sh
# Glue: TK-1125 the anatomy of the wave on srv. $1 = fetch | counts | paths. Computes nothing: the hours list is `alpha-look mark-hours`,
# the fetch is H-537's `new-highs wall-fetch`, the tables are `alpha-look mark-anatomy`.
# systemd-run --unit=tk1125-mev-$1 --collect --wait -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/mark-event/mark-anatomy.sh $1
set -eu
D=/data/tk1125/mark-event; M=/dev/shm/tk1125-mev-mark; mkdir -p $D/out
s=$(date +%s)
case $1 in
  fetch)
    $D/alpha-look mark-hours > $D/out/hours.tsv
    wc -l < $D/out/hours.tsv
    free=$(df --output=avail -BG /dev/shm | tail -1 | tr -dc 0-9); [ "$free" -ge 6 ] || { echo "only $free GB free in /dev/shm"; exit 1; }
    mkdir -p $M
    /data/tk1125/beforewall/alpha-wickentry-bw new-highs wall-fetch --list $D/out/hours.tsv --out $M > $D/out/fetch.tsv 2> $D/out/fetch.err || { tail -5 $D/out/fetch.err; exit 1; }
    tail -8 $D/out/fetch.tsv; du -sm $M | cut -f1 ;;
  counts) $D/alpha-look mark-anatomy --more $M --out $D/out --threads 6 2> $D/out/counts.err || { tail -5 $D/out/counts.err; exit 1; }; cat $D/out/counts.err ;;
  paths) $D/alpha-look mark-anatomy --more $M --out $D/out --paths --threads 6 2> $D/out/paths.err || { tail -5 $D/out/paths.err; exit 1; }; cat $D/out/paths.err ;;
esac
echo "wall $(( $(date +%s) - s )) s"
