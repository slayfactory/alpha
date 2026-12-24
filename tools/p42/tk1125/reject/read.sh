#!/bin/sh
# Glue: TK-1125 H-536 (reject-news-draft.md), the read step of run.sh's four grids: `book stop-news` (no stop sent before the news of
# the fill: 3401 1 ms, 3402 2 ms, 3404 = the stored cell 1504 at 4 ms), then hold/read.sh (the walk with the mended exits and `book
# hold` with the pair tables). 3400, 9800 (news 0) and 1504, 1808 (stored) stay as run. Computes nothing.
# systemd-run --unit=tk1125-reject-read --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env \
#   sh /data/tk1125/reject/read.sh
set -eu
P=/data/tk1125/reject; R=${R:-/dev/shm/tk1125-reject-run}; BIN=$P/alpha-wickentry-nr; S=/dev/shm/tk1125-reject-sn
cd $P
if [ ! -s read/walk.tsv ]; then
  rm -rf $S
  $BIN book stop-news --run $R/p0 $R/p500 $R/p250 $R/p750 --cell 3401:3401:1:4 --cell 3402:3402:2:4 --cell 3404:1504:4:4 \
    --ticks /data/p42-tk599/tick-store --out $S --threads 4 > stop-news.tsv
  cat stop-news.tsv
fi
WALKBIN=$BIN BIN=$BIN sh /data/tk1125/hold/read.sh $S $P/read \
  --cell hold:0:1504 --cell news:0:3400 --cell news:1:3401 --cell news:2:3402 --cell news:4:3404 --cell net:8:1808 --cell net0:8:9800 \
  --pair 3400:1504 --pair 3401:1504 --pair 3402:1504 --pair 3404:1504 --pair 9800:1808 --pair 1808:1504 --pair 9800:1504
