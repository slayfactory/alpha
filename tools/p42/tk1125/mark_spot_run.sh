#!/bin/sh
# Glue: TK-1125 F3, srv: the order of the stages of `alpha-look mark-spot` under systemd. Computes nothing.
# systemd-run --unit=tk1125-msp-<stage> --collect -p MemoryMax=16G -p CPUQuota=600% sh /data/tk1125/mark-spot/mark_spot_run.sh fetch|read
set -eu
W=/data/tk1125/mark-spot; T=/dev/shm/tk1125-spot-tape
cd $W
case "$1" in
  fetch)
    . /root/.chft.env; export CRYPTOHFTDATA_API_KEY
    s=$(date +%s)
    sh mark_spot_fetch.sh archives $W $T > archives.log 2>&1
    echo "archives $(( $(date +%s) - s )) s" > times.txt
    sh mark_spot_fetch.sh klines $W $T > klines.log 2>&1
    echo "klines done $(( $(date +%s) - s )) s" >> times.txt
    ./alpha-look mark-spot --stage fetch --work $W --tape $T --threads 4 > fetch.log 2>&1
    echo "DONE $(( $(date +%s) - s )) s" >> times.txt
    ;;
  read)
    s=$(date +%s)
    ./alpha-look mark-spot --stage read --work $W --tape $T --threads 6 > read.log 2>&1
    echo "DONE $(( $(date +%s) - s )) s" >> times.txt
    ;;
esac
