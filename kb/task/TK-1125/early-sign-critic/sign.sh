#!/bin/bash
# on srv: the page's reader with critic-dump.patch, the signs of every fine lot, no books, 2 threads; both ranges one after another
set -euo pipefail
B=/data/tk1125/early-sign-critic/alpha-look; S=/dev/shm/tk1125-esign; P=/data/tk1125/newdays; mkdir -p $S
for q in od fj; do
  if [ $q = fj ]; then N=$P/2026-02-01_2026-07-31; a=(--from 2026-02-01 --to 2026-07-31 --opened $P/open.ok); else N=$P/2026-10-01_2026-12-18-warm; a=(--from 2026-10-01 --to 2026-12-18); fi
  mkdir -p $S/o-$q; s=$(date +%s)
  SIGN_DUMP=$S/sign-$q.tsv $B risk-set --stage early --base-cell 3404 --runs $N/sn/p0 $N/sn/p500 $N/sn/p250 $N/sn/p750 --walk $N/walk-news.tsv "${a[@]}" --days $N/list/days.tsv --ticks $N/list/ctx/*/ticks.tsv --tape /data/p42-tk599/tick-store --threads 2 --out $S/o-$q
  wc $S/sign-$q.tsv; echo "wall_s $(($(date +%s) - s))"
done
