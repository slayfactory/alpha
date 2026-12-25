#!/bin/sh
# Glue: runs on srv only (never on the owner's PC): builds the critic's own small reader there and runs it at three threads; computes nothing.
set -e
cd /data/tk1125/critic-small/wt25
awk -F'\t' 'NR>1 && $2==0 && $11==1 {d=int($4/86400000); print $3"\t"d}' /data/tk1125/mark-fade/out/lots.tsv | sort -u > fine.tsv
wc -l fine.tsv
export CARGO_TARGET_DIR=/dev/shm/tk1125-critic-wt
/root/.cargo/bin/cargo build --release > build.log 2>&1 || { grep -A6 '^error' build.log | head -30; exit 1; }
s=$(date +%s); systemd-run --quiet --wait --collect --pipe -p CPUQuota=300% -p WorkingDirectory=/data/tk1125/critic-small/wt25 /dev/shm/tk1125-critic-wt/release/spot
echo "wall $(( $(date +%s) - s )) s"; wc -l spot.tsv; head -4 spot.tsv
