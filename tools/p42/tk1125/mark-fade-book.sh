#!/bin/sh
# Glue: TK-1125 / H-549 step 1 on srv. $1 = plan | run. Computes nothing: `alpha-look mark-fade-book`.
# The vendor's key comes from the unit's environment file and is never printed.
# systemd-run --unit=tk1125-fbook-$1 --collect --wait -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/mark-fade/mark-fade-book.sh $1
set -eu
D=/data/tk1125/mark-fade; W=/dev/shm/tk1125-fbook-lots; O=$D/book; S=/dev/shm/tk1125-bkdraw
mkdir -p $O; rm -rf $W $S; mkdir -p $W $S
tar xzf /data/tk1125/one-clock/runs.tgz -C $W x1
F=""; [ "$1" = plan ] && F=--plan
s=$(date +%s)
$D/alpha-look-book mark-fade-book --stage open --lots $W/x1 --out $O --scratch $S --threads 6 $F > $O/$1.err 2>&1 || { tail -20 $O/$1.err; exit 1; }
cat $O/$1.err
echo "wall $(( $(date +%s) - s )) s"
rm -rf $W $S
