#!/bin/sh
# Glue: TK-1125 H-539 (quick-small-draft.md), the read step of run.sh's four grids. 1808's rows (live at 8 ms) are taken from H-536's
# runs (runs.tgz, the same binary, equal to delay/run). `book stop-news` at 4 ms writes 3404 = 1504, 3310 = 3300 and 3610 = 3600 (the
# one clock that is read); then hold/read.sh: the walk with the mended exits and `book hold` with the pair and `--quick` tables.
# Computes nothing.
# systemd-run --unit=tk1125-quick-read --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env \
#   sh /data/tk1125/quick/read.sh
set -eu
P=/data/tk1125/quick; R=${R:-/dev/shm/tk1125-quick-run}; BIN=$P/alpha-wickentry-qs; S=/dev/shm/tk1125-quick-sn; O=/dev/shm/tk1125-quick-old
cd $P
if [ ! -s read/walk.tsv ]; then
  rm -rf $S $O; mkdir -p $O
  tar -xzf /data/tk1125/reject/runs.tgz -C $O
  for p in 0 500 250 750; do
    for f in fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv; do
      a=$O/tk1125-reject-run/p$p/$f; b=$R/p$p/$f
      [ "$(head -1 $a)" = "$(head -1 $b)" ] || { echo "p$p $f: another head"; exit 1; }
      awk -F'\t' '$1==1808' $b | grep -q . || awk -F'\t' '$1==1808' $a >> $b
    done
  done
  rm -rf $O
  $BIN book stop-news --run $R/p0 $R/p500 $R/p250 $R/p750 --cell 3404:1504:4:4 --cell 3310:3300:4:4 --cell 3610:3600:4:4 \
    --ticks /data/p42-tk599/tick-store --out $S --threads 4 > stop-news.tsv
  cat stop-news.tsv
fi
WALKBIN=$BIN BIN=$BIN sh /data/tk1125/hold/read.sh $S $P/read \
  --cell hold:0:1504 --cell live:4:3404 --cell five:0:3300 --cell five4:4:3310 --cell main:0:3600 --cell main4:4:3610 \
  --cell net:8:1808 --cell main8:8:3601 \
  --pair 3610:3404 --pair 3610:3310 --pair 3601:1808 --pair 3310:3404 --pair 3600:1504 --quick 3610:3310
