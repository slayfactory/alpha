#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/live-door.md`, srv. Asks the exchange for the aggregate prints before each live signal (public,
# no key) and runs `xlive read` (looks/src/bin/xlive.rs) on the read-only copy of the bot's records. Computes nothing.
# usage: live-door.sh [RUN] [OUT]
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-door
RUN=${1:-/root/bot-page/run}; OUT=${2:-$W/out}
mkdir -p $OUT/agg
$W/xlive need $RUN > $OUT/need.tsv
while read -r coin t; do
  f=$OUT/agg/$coin-$t.json
  [ -s $f ] && continue
  curl -sf -G https://fapi.binance.com/fapi/v1/aggTrades --data-urlencode symbol=$coin -d startTime=$((t - 9)) -d endTime=$t -d limit=1000 -o $f || echo "no answer $coin $t" >&2
  sleep 0.3
done < $OUT/need.tsv
$W/xlive read $RUN $OUT
cat $OUT/units.txt $OUT/door.tsv
