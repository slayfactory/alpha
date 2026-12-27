#!/bin/bash
# Glue: TK-1125 H-613 / H-612, the server side (computes nothing; the reader is `alpha-look fast-turn --saw`, looks/src/fastturn/saw/).
# The walk of the later sales is H-609's (`stop-slip/run.sh` first): the near parts over the risk set with the limit at the stop.
# usage: run.sh seen|new   - one systemd unit on srv at a time, two threads, nice 15, up to 6 GB. `seen` first: its cells.tsv is
# joined by `new`. Tables only; the prints stay in the tick store.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
P=/data/tk1125/newdays; D=/data/tk1125/ms-saw; R=/data/tk1125/risk-row
# no --charge-run: an exit without a book is charged from the walk's own cell 1504 lots (the gate of the task: 954.20)
S=/data/tk1125/fast-turn/seen-store
read_as() { # <name> <args of the reader>
  ssh "${SSH_ID[@]}" root@5.231.25.224 "systemd-run --unit=tk1125-mssaw-$1 --collect -p MemoryMax=6G -p CPUQuota=200% -p Nice=15 -p EnvironmentFile=/root/.chft.env bash -c '$D/alpha-look fast-turn --saw $2 --slip /data/tk1125/stop-slip/$1/walk.tsv --tape /data/p42-tk599/tick-store --threads 2 --out $D/$1 > $D/$1.log 2>&1'"
}
case ${1:?seen|new} in
  seen) read_as seen "--dir $P/2026-10-01_2026-12-18-warm --from 2026-10-01 --to 2026-12-18 --store $S --gate 954.20 406.25 52.408" ;;
  new) read_as new "--saw-seen $D/seen/cells.tsv --dir $P/2026-02-01_2026-07-31 --from 2026-02-01 --to 2026-07-31 --store $R/2026-02-01_2026-07-31/warm-store --gate 2141.191 1119.75 68.059" ;;
  *) echo "seen | new"; exit 2 ;;
esac
