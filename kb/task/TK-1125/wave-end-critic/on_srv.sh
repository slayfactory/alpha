#!/bin/sh
# Glue: runs on srv only (never on the owner's PC): builds the critic's own small reader there and runs it at three threads; computes nothing.
set -e
cd /data/tk1125/critic-small/we25
export CARGO_TARGET_DIR=/dev/shm/tk1125-critic-we
/root/.cargo/bin/cargo build --release > build.log 2>&1 || { grep -A6 '^error' build.log | head -30; exit 1; }
s=$(date +%s); systemd-run --quiet --wait --collect --pipe -p CPUQuota=200% -p WorkingDirectory=/data/tk1125/critic-small/we25 /dev/shm/tk1125-critic-we/release/end
echo "wall $(( $(date +%s) - s )) s"; wc -l end.tsv; head -3 end.tsv
