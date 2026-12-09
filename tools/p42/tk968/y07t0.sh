#!/bin/bash
# TK-968 amendment 2 (В-266): y07 c5n with the warm-up moved to 28.06.2025 (no pre-28.06 data) vs the tk951 reference (warm-up 11.06.2025).
set -uo pipefail
. /data/tk936/code/windows.sh
BIN=/data/tk954/bin/alpha-m
o=/data/tk968/y07t0/y07; mkdir -p /data/tk968/y07t0; rm -rf $o
exec 9>>/data/p42-engine.lock; flock -w 1800 9 || { echo "lock busy"; exit 1; }
P42_T0=2025-06-28 P42_SIDES=short $BIN breakout tick --cache ${P42_CACHE[y07]} --trades ${P42_TRADES[y07]} --variants /data/tk968/gate/cells.txt --out $o \
  --symbols "$(cat ${P42_SYMS[y07]})" --threads 4 --cap-gb 17 --tick-store $P42_TICKS25 --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $P42_GRAPH --ftab @hot > $o.log 2>&1 || { echo "engine FAIL"; exit 1; }
echo "trades $(($(wc -l < $o/c5n/short-trades.csv)-1)) vs ref $(($(wc -l < /data/tk951/y25/y07/c5n/short-trades.csv)-1))"
cmp -s $o/c5n/short-trades.csv /data/tk951/y25/y07/c5n/short-trades.csv && echo "byte-equal" || echo "differs"
