#!/bin/sh
# Glue: TK-1125 H-535, the lots of cell 1504 on EVERY contract with the mended exits (the fine step's are lev2/out-site/f1): lev2/site.sh's f1 reader without the price-step filter, over the same
# walk. Computes nothing.
# systemd-run --unit=tk1125-spot-lots --collect -p MemoryMax=24G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/spot/lots.sh
set -eu
P=/data/tk1125/lev2; BIN=${BIN:-$P/bin/alpha-wickentry-site}; S=/dev/shm/tk1125-spot-store; O=/data/tk1125/spot/lots
T=/data/tk1125/thin-window; L=/data/tk1125/line-wait
cd $P
rm -rf $S
mkdir -p $O
cp -as /data/tk1125/book-store $S
printf 'AKEUSDT\t1793897997398\n' > /data/tk1125/spot/arrival.tsv
$BIN book store --list /data/tk1125/spot/arrival.tsv --store $S --threads 2 --streams 1
s=$(date +%s)
$BIN book flight --run x1/p0 x1/p500 x1/p250 x1/p750 --walk out-site/f1/walk.tsv --base-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 \
  --base-walk $L/walk.tsv --names $T/names.tsv --store $S --threads 3 --out $O/flight --lots-cell 1504 --lots $O --beyond-after --lots-own \
  --buying-power 500 > $O/flight.log 2> $O/flight.err || { tail -5 $O/flight.err; exit 1; }
rm -rf $S
echo "wall $(( $(date +%s) - s )) s"
wc -l $O/lots.tsv
echo DONE lots
