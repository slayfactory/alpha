#!/bin/sh
# Glue: TK-1125 H-534 point 0 on srv: the mark stream's hours into /dev/shm (the 5 % list and the gate's days, then the 8 % blows, then every blow of 2.5 %; an hour once), then the count under the
# engine lock. Computes nothing.
# systemd-run --unit=tk1125-wall --collect -p MemoryMax=24G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/wall/run.sh
set -eu
W=/data/tk1125/wall; BIN=${BIN:-$W/alpha-wickentry-wall}; M=/dev/shm/tk1125-mark; L=/data/tk1125/new-highs/run; C=/dev/shm/tk1125-bound/mark
cd $W
$BIN new-highs wall-fetch --list $L/events.tsv --candles $C --gate-days 20 --out $M > fetch-5pct.tsv 2> fetch-5pct.err || { tail -5 fetch-5pct.err; exit 1; }
echo "DONE fetch 5pct"; du -sm $M | cut -f1
$BIN new-highs wall-fetch --list $L/wide.tsv --min-size-pct 8 --out $M > fetch-8pct.tsv 2> fetch-8pct.err || { tail -5 fetch-8pct.err; exit 1; }
echo "DONE fetch 8pct"; du -sm $M | cut -f1
$BIN new-highs wall-fetch --list $L/wide.tsv --out $M > fetch-all.tsv 2> fetch-all.err || { tail -5 fetch-all.err; exit 1; }
echo "DONE fetch all"; du -sm $M | cut -f1
s=$(date +%s)
flock /data/p42-engine.lock $BIN new-highs wall --events $L/wide.tsv --full /data/tk1125/who-blow/marks25.tsv --exinfo /data/tk1125/exinfo-20261222.json --mark $M --candles $C \
  --last-day 20805 --out $W/tables > wall.log 2> wall.err || { tail -20 wall.err; exit 1; }
echo "DONE wall $(( $(date +%s) - s )) s"
