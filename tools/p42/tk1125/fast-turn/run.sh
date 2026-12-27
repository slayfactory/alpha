#!/bin/bash
# Glue: TK-1125 H-602, the server side (computes nothing; the reader is `alpha-look fast-turn`, looks/src/fastturn/).
# usage: run.sh new|store|seen   - one systemd unit on srv at a time, three threads, up to 5 GB (measured peak 4 GB, 9 min `new`,
# 1.5 min `seen`). `store` = the warm windows before the sends of the seen days (the risk row kept no copy of them), before `seen`.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
P=/data/tk1125/newdays; D=/data/tk1125/fast-turn; R=/data/tk1125/risk-row; L=/data/tk1125/line-wait; S=$D/seen-store
unit() { # <name> <command line on srv>
  ssh "${SSH_ID[@]}" root@5.231.25.224 "[ -d $S ] || cp -as $P/2026-10-01_2026-12-18-warm/warm-store $S; systemd-run --unit=tk1125-fastturn-$1 --collect -p MemoryMax=5G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env bash -c '$2'"
}
read_as() { unit "$1" "$D/alpha-look fast-turn $2 --tape /data/p42-tk599/tick-store --threads 3 --out $D/$1 > $D/$1.log 2>&1"; }
case ${1:?new|store|seen} in
  new) read_as new "--dir $P/2026-02-01_2026-07-31 --from 2026-02-01 --to 2026-07-31 --store $R/2026-02-01_2026-07-31/warm-store --gate 2141.191 1119.75 68.059 --flight-dir /data/tk1125/flight-feb-jul --flight-gate 3404:2141.191:1119.75:68.059 3405:2091.818:1111:84.799 3406:2132.619:1094.5:76.072 3408:1505.228:1024.25:82.391" ;;
  store) unit store "$P/alpha-wickentry.b48be59a book warm --list $R/2026-10-01_2026-12-18-warm/sends.tsv --store $S --warm-min 90 --threads 3 > $D/seen-store.tsv 2> $D/seen-store.err" ;;
  seen) read_as seen "--dir $P/2026-10-01_2026-12-18-warm --from 2026-10-01 --to 2026-12-18 --store $S --gate 954.357 406.25 52.408 --charge-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 --charge-walk $L/walk.tsv --charge-cell 504" ;;
  *) echo "new | store | seen"; exit 2 ;;
esac
