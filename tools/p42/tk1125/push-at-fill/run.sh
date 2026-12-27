#!/bin/bash
# Glue: TK-1125 H-605, the server side (computes nothing; the reader is `alpha-look fast-turn --push`, looks/src/fastturn/push.rs).
# usage: run.sh seen|new [--rule]   - one systemd unit on srv at a time, two threads, up to 5 GB. `seen` first: its borders.tsv is
# read by `new`. `--rule` = the page's cancel rule, only after the main mark split both ranges.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
P=/data/tk1125/newdays; D=/data/tk1125/push-at-fill; R=/data/tk1125/risk-row; L=/data/tk1125/line-wait
S=/data/tk1125/fast-turn/seen-store
read_as() { # <name> <args of the reader>
  ssh "${SSH_ID[@]}" root@5.231.25.224 "systemd-run --unit=tk1125-push-$1 --collect -p MemoryMax=5G -p CPUQuota=200% -p EnvironmentFile=/root/.chft.env bash -c '$D/alpha-look fast-turn --push $2 --tape /data/p42-tk599/tick-store --threads 2 --out $D/$1 > $D/$1.log 2>&1'"
}
RULE=${2:-}
case ${1:?seen|new} in
  seen) read_as seen "$RULE --dir $P/2026-10-01_2026-12-18-warm --from 2026-10-01 --to 2026-12-18 --store $S --gate 954.357 406.25 52.408 --charge-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 --charge-walk $L/walk.tsv --charge-cell 504" ;;
  new) read_as new "$RULE --borders $D/seen/borders.tsv --dir $P/2026-02-01_2026-07-31 --from 2026-02-01 --to 2026-07-31 --store $R/2026-02-01_2026-07-31/warm-store --gate 2141.191 1119.75 68.059" ;;
  *) echo "seen | new [--rule]"; exit 2 ;;
esac
