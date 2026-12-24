#!/bin/sh
# Glue: TK-1125, H-540 (PS-1550) - runs `alpha-look behind` over the stored run of the re-check map. Computes nothing itself.
# systemd-run --unit=tk1125-behind --collect -p MemoryMax=8G -p CPUQuota=300% -p CPUWeight=10 -p EnvironmentFile=/root/.chft.env \
#   sh /data/tk1125/behind/behind.sh
set -eu
D=/data/tk1125; P=$D/behind; R=$D/recheck/run
s=$(date +%s)
"$P/alpha-look" behind \
  --run $R/p0 $R/p500 $R/p250 $R/p750 \
  --walk $D/recheck/walk.tsv --mended $P/walk-mended.tsv \
  --days $D/blow-elsewhere/days.tsv \
  --wide $D/new-highs/run/wide.tsv \
  --ages $D/recheck/ages.json \
  --out $P/out --threads 3
echo "wall $(($(date +%s) - s)) s"
