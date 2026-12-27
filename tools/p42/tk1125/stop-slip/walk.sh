#!/bin/bash
# Glue: TK-1125 H-609, the server side (computes nothing; `book walk --stop-at` prices the stopped lots sold these ms after the
# crossing print through the same books as the stored exits). usage: walk.sh seen|new - one systemd unit, two threads, up to 6 GB.
# 4 = the stored sale (calibration); 0, 1 = a resting stop (the crossing print, the next); X + 8 = the market order after a limit
# that waited X ms (X = 20 / 100 / 500 / 2000).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
P=/data/tk1125/newdays; D=/data/tk1125/stop-slip
case ${1:?seen|new} in
  seen) O=$P/2026-10-01_2026-12-18-warm ;;
  new) O=$P/2026-02-01_2026-07-31 ;;
  *) echo "seen | new"; exit 2 ;;
esac
fills=; for g in 0 250 500 750; do fills+="$O/sn/p$g/fills.tsv "; done
ssh "${SSH_ID[@]}" root@5.231.25.224 "mkdir -p $D/$1 && systemd-run --unit=tk1125-stopwalk-$1 --collect -p MemoryMax=6G -p CPUQuota=200% -p Nice=15 -p EnvironmentFile=/root/.chft.env bash -c '$P/alpha-wickentry.b48be59a book walk --fills $fills --store $O/warm-store --stored-only --stop-at 0,1,4,28,108,508,2008 --ticks /data/p42-tk599/tick-store --signal \"mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42\" --grid-mo 0:125,250:187,500:0,750:62 --threads 2 --out $D/$1/walk.tsv > $D/$1/walk.summary 2> $D/$1/walk.err'"
