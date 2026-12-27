#!/bin/bash
# on srv: the page's own reader with critic-dump.patch over the live lots, one range (fj | od), 2 threads
set -euo pipefail
D=/data/tk1125/exit-split; B=/data/tk1125/exit-split-critic/alpha-look; S=/dev/shm/tk1125-escrit; mkdir -p $S/o-$1; P=/data/tk1125/newdays
if [ "$1" = fj ]; then N=$P/2026-02-01_2026-07-31; a=(--runs $N/sn/p0 $N/sn/p500 $N/sn/p250 $N/sn/p750 --walk $N/walk-news.tsv --store /data/tk1125/risk-late-feb-jul/store --from 2026-02-01 --to 2026-07-31 --opened $P/open.ok)
else N=$P/2026-10-01_2026-12-18-warm; a=(--runs $N/sn/p0 $N/sn/p500 $N/sn/p250 $N/sn/p750 --walk $N/walk-news.tsv --store $D/store-seen --from 2026-10-01 --to 2026-12-18); fi
SPLIT_DUMP=$S/$1.tsv $B risk-set --stage split --base-cell 3404 --life-cell 4404 "${a[@]}" --days "$N/list/days.tsv" --ticks "$N"/list/ctx/*/ticks.tsv --tape /data/p42-tk599/tick-store --stored-only --threads 2 --out $S/o-$1
wc $S/$1.tsv
