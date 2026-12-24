#!/bin/sh
# Glue: TK-1125 / H-549 step 2 on srv. $1 = gate | run, $2 = the page's registration (run only). Computes nothing:
# `alpha-look mark-fade-trade`. The vendor's key comes from the unit's environment file and is never printed.
# The books fetched into memory are deleted at the end.
# systemd-run --unit=tk1125-ftrade-$1 --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/mark-fade/mark-fade-trade.sh $1 [PS-N]
set -eu
D=/data/tk1125/mark-fade; W=/dev/shm/tk1125-ftrade-lots; O=$D/trade; S=/dev/shm/tk1125-trbk
mkdir -p $O; rm -rf $W $S; mkdir -p $W $S
trap 'rm -rf $W $S' EXIT
tar xzf /data/tk1125/one-clock/runs.tgz -C $W x1
P=""; [ "$1" = run ] && P="--ps $2"
s=$(date +%s)
${BIN:-$D/alpha-look-trade} mark-fade-trade --stage open --lots $W/x1 --out $O --scratch $S --threads 6 --what $1 $P > $O/$1.err 2>&1 || { tail -20 $O/$1.err; exit 1; }
cat $O/$1.err
echo "wall $(( $(date +%s) - s )) s"
df -h / | tail -1
