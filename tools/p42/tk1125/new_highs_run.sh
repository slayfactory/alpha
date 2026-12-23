#!/bin/sh
# Glue: TK-1125 PS-1493..1495 on srv: `events` = the one tape pass (under the engine lock); `money` = entries and tables over its files, E2 left out unless E2=1 (PS-1495 8). Computes nothing.
set -eu
P=/data/tk1125/new-highs
B=$P/bin/alpha-wickentry
PATHS=/dev/shm/tk1125-newhighs/paths
S=/data/tk1125
case "$1" in
events)
  exec "$B" new-highs events --root /data/p42-tk599/tick-store --blows $S/blow-elsewhere/blows.tsv \
    --blocks 2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 \
    --liq /data/liq-vendor/all --engine-ctx $S/retune-v3/ctx/one --engine-orders $S/line-flight/run/p0/blow-orders.tsv \
    --object $S/blow-elsewhere/run/p0/blow-orders.tsv --site $P/site.tsv --out $P/run --paths $PATHS --threads 8 ;;
money)
  NO=--no-e2; [ "${E2:-0}" = 1 ] && NO=
  "$B" new-highs entries --events $P/run/events.tsv --paths $PATHS --out $P/run/trades.tsv --threads 4 $NO
  "$B" new-highs entries --events $P/run/wide.tsv --paths $PATHS --out $P/run/trades-wide.tsv --threads 4 --only-e0
  "$B" new-highs tables --events $P/run/events.tsv --trades $P/run/trades.tsv --wide $P/run/wide.tsv --wide-trades $P/run/trades-wide.tsv \
    --exinfo $S/exinfo-20261222.json --out $P/tables ;;
*) echo "events|money"; exit 2 ;;
esac
