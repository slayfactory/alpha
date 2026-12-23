#!/bin/bash
# Glue: TK-1125 PS-1540 (H-532) on srv: `paths` = the one pass over the tick store (under the engine lock), `read` = the tables from the path files; computes nothing.
# systemd-run --unit=tk1125-stick --collect -p MemoryMax=40G -p CPUWeight=1000 bash /dev/shm/tk1125-stick/stick-end.sh paths
set -euo pipefail
S=/data/tk1125; W=/dev/shm/tk1125-stick; B=$W/alpha-wickentry; OUT=$S/stick-end
ORDERS="$S/lev2/x1/p0/blow-orders.tsv $S/lev2/x1/p250/blow-orders.tsv $S/lev2/x1/p500/blow-orders.tsv $S/lev2/x1/p750/blow-orders.tsv"
mkdir -p $OUT
case "${1:?paths|read}" in
paths)
  . $S/all-coins/engine-lock.sh; PRIORITY=research p42_lock_acquire
  exec "$B" stick-end paths --root /data/p42-tk599/tick-store --main $S/new-highs/run/events.tsv --wide $S/who-blow/wide-list.tsv \
    --orders $ORDERS --blocks 2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 \
    --out $W/paths --threads ${TH:-8} ;;
read)
  exec "$B" stick-end read --paths $W/paths --exinfo $S/exinfo-20261222.json --lots $S/lev2/out-both/f1/lots.tsv --orders $ORDERS --out $OUT --threads ${TH:-8} ;;
esac
