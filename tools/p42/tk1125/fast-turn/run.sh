#!/bin/bash
# Glue: TK-1125 H-602, the server side (computes nothing; the reader is `alpha-look fast-turn`, looks/src/fastturn/).
# usage: run.sh new|seen   - one systemd unit on srv per range; both may run at once (1.5 threads, 3 GB each)
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
P=/data/tk1125/newdays; D=/data/tk1125/fast-turn; R=/data/tk1125/risk-row; L=/data/tk1125/line-wait
case ${1:?new|seen} in
  new) A="--dir $P/2026-02-01_2026-07-31 --from 2026-02-01 --to 2026-07-31 --store $R/2026-02-01_2026-07-31/warm-store --gate 2141.191 1119.75 68.059 --flight-dir /data/tk1125/flight-feb-jul --flight-gate 3404:2141.191:1119.75:68.059 3405:2091.818:1111:84.799 3406:2132.619:1094.5:76.072 3408:1505.228:1024.25:82.391" ;;
  seen) A="--dir $P/2026-10-01_2026-12-18-warm --from 2026-10-01 --to 2026-12-18 --store $R/2026-10-01_2026-12-18-warm/warm-store --gate 954.357 406.25 52.408 --charge-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 --charge-walk $L/walk.tsv --charge-cell 504" ;;
  *) echo "new | seen"; exit 2 ;;
esac
ssh "${SSH_ID[@]}" root@5.231.25.224 "systemd-run --unit=tk1125-fastturn-$1 --collect -p MemoryMax=3G -p CPUQuota=150% -p EnvironmentFile=/root/.chft.env bash -c '/usr/bin/time -v $D/alpha-look fast-turn $A --tape /data/p42-tk599/tick-store --threads 2 --out $D/$1 > $D/$1.log 2>&1'"
