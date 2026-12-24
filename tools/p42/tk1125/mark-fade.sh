#!/bin/sh
# Glue: TK-1125 / H-548 against the mark's wave on srv. $1 = open | blind | read. Computes nothing: `alpha-look mark-fade`.
# The live lots of cell 3404 are unpacked into /dev/shm for the run. The reference lots of the open half: `mark-fade-ref.sh`.
# systemd-run --unit=tk1125-fade-$1 --collect --wait -p MemoryMax=24G -p CPUQuota=600% sh /data/tk1125/mark-fade/mark-fade.sh $1
set -eu
# OUT / BIN: another output folder and binary (the mended zero stands beside the first run)
D=/data/tk1125/mark-fade; W=/dev/shm/tk1125-fade-lots; O=$D/${OUT:-out}; B=$D/${BIN:-alpha-look}; mkdir -p $O
rm -rf $W; mkdir -p $W
tar xzf /data/tk1125/one-clock/runs.tgz -C $W x1
s=$(date +%s)
$B mark-fade --stage $1 --lots $W/x1 --out $O --threads 6 > $O/$1.err 2>&1 || { tail -20 $O/$1.err; exit 1; }
cat $O/$1.err
echo "wall $(( $(date +%s) - s )) s"
rm -rf $W
