#!/bin/sh
# Glue: TK-1125, PS-1529 blind step - runs `alpha book passport` over the stored run of the re-check map. Computes nothing itself and
# prints no R and no $. The daily files come from passport_fetch.sh.
# The book hours the store lacks are fetched into memory and not written; the vendor's key comes from the unit's environment file.
# systemd-run --unit=tk1125-passport --collect -p MemoryMax=12G -p CPUQuota=400% -p Nice=10 -p EnvironmentFile=/root/.chft.env \
#   sh /data/tk1125/passport/passport.sh
set -eu
D=/data/tk1125; P=$D/passport; R=$D/recheck/run
s=$(date +%s)
"$P/alpha-wickentry" book passport \
  --run $R/p0 $R/p500 $R/p250 $R/p750 \
  --walk $D/recheck/walk.tsv \
  --days $D/blow-elsewhere/days.tsv \
  --metrics $P/metrics $D/micro/metrics $D/open-interest/metrics \
  --mark-price $P/marks $D/open-interest/marks \
  --blows $D/new-highs/run/wide.tsv \
  --slow-blows $D/blow-elsewhere/blows.tsv \
  --who $D/who-blow/marks25.tsv \
  --ages $D/recheck/ages.json \
  --out $P/out --threads 4
echo "wall $(($(date +%s) - s)) s"
