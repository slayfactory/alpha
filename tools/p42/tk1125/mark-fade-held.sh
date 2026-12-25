#!/bin/sh
# Glue: TK-1125 / H-555 (PS-1569) on srv. Computes nothing: `alpha-look mark-fade-trade --what held`. Stored tables beside the run:
# the verifier's per-row prices (unpacked here), the critic's row signs and spot tapes. The vendor's key comes from the unit's
# environment file and is never printed. What is written to memory is deleted at the end.
# systemd-run --unit=tk1125-held --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/mark-fade/held/mark-fade-held.sh
set -eu
D=/data/tk1125/mark-fade; O=$D/held; W=/dev/shm/tk1125-held; S=/dev/shm/tk1125-held-bk
mkdir -p $O; rm -rf $W $S; mkdir -p $W $S
trap 'rm -rf $W $S' EXIT
tar xzf /data/tk1125/one-clock/runs.tgz -C $W x1
zcat $D/verify/raw.tsv.gz > $W/raw.tsv
s=$(date +%s)
$O/alpha-look mark-fade-trade --stage open --lots $W/x1 --out $O --scratch $S --threads 6 --what held --ps PS-1569 --their-rows $W/raw.tsv > $O/run.err 2>&1 || { tail -20 $O/run.err; exit 1; }
cat $O/run.err
echo "wall $(( $(date +%s) - s )) s"
df -h / | tail -1
