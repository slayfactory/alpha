#!/bin/sh
# Glue: TK-1125 H-535 steps 1 - 4 and 6 on srv, under the engine lock. $1 = blind | full. Computes nothing.
# systemd-run --unit=tk1125-spot --collect -p MemoryMax=24G -p CPUQuota=300% sh /data/tk1125/spot/run.sh blind
set -eu
W=/data/tk1125/spot; BIN=${BIN:-$W/alpha-wickentry-spot}; L=/data/tk1125/lev2; mode=$1; flag=
[ "$mode" = blind ] && flag=--blind
cd $W
s=$(date +%s)
flock /data/p42-engine.lock $BIN new-highs spot --orders $L/x1/p0/blow-orders.tsv $L/x1/p500/blow-orders.tsv $L/x1/p250/blow-orders.tsv $L/x1/p750/blow-orders.tsv \
  --lots $W/lots/lots.tsv --fine-lots $L/out-site/f1/lots.tsv --mark /dev/shm/tk1125-mark --exinfo /data/tk1125/exinfo-20261222.json \
  --constituents /data/tk1125/wall/constituents.json --index-candles /dev/shm/tk1125-index-candles --last-day 20805 --out $W/$mode $flag > $mode.log 2> $mode.err || { tail -20 $mode.err; exit 1; }
echo "DONE $mode $(( $(date +%s) - s )) s"
