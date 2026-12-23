#!/bin/sh
# Glue: TK-1125, H-529 (PS-1535) - runs `alpha book flying` over the stored run of the re-check map. Computes nothing itself.
# systemd-run --unit=tk1125-flying --collect -p MemoryMax=12G -p CPUQuota=300% -p Nice=10 sh /data/tk1125/flying/flying.sh
set -eu
D=/data/tk1125; P=$D/flying; R=$D/recheck/run
s=$(date +%s)
"$P/alpha-wickentry" book flying \
  --run $R/p0 $R/p500 $R/p250 $R/p750 \
  --walk ${WALK:-$D/passport/walk-beyond.tsv} \
  --days $D/blow-elsewhere/days.tsv \
  --out $P/out --threads 3
echo "wall $(($(date +%s) - s)) s"
