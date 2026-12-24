#!/bin/sh
# Glue: TK-1125 / H-544, H-545 part A on srv: unpack the stored lots of cell 3404 into /dev/shm and run `alpha-look markevent` over them.
# Computes nothing. `--results` is not passed: blind counts only.
# systemd-run --unit=tk1125-mev-look --collect --wait -p MemoryMax=24G -p CPUQuota=600% sh /data/tk1125/mark-event/markevent.sh
set -eu
D=/data/tk1125/mark-event; W=/dev/shm/tk1125-mev-lots
rm -rf $W; mkdir -p $W $D/out
tar xzf /data/tk1125/one-clock/runs.tgz -C $W x1
s=$(date +%s)
$D/alpha-look markevent --lots $W/x1 --fine /data/tk1125/one-clock/out/f1/lots.tsv --out $D/out --table $D/table --threads 6 > $D/out/stdout.txt 2> $D/out/stderr.txt || { tail -5 $D/out/stderr.txt; exit 1; }
echo "wall $(( $(date +%s) - s )) s"
rm -rf $W
du -sh $D/table; df -h / | tail -1
