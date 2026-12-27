#!/bin/bash
# Glue: TK-1125, the stop not fired at the news of the fill (`kb/task/TK-1125/stood-stop.md`), the server side (computes nothing).
# usage: run.sh seen|new - one systemd unit, two threads, nice 15:
# 1. `fast-turn --stood-fills` writes the standing lots with the exit at fill + 8 ms; 2. `book walk` walks them through the
# stored books; 3. `fast-turn --stood` deals the three rows with and without them (the limit's sales from H-609's walk).
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
P=/data/tk1125/newdays; D=/data/tk1125/stood
case ${1:?seen|new} in
  seen) O=$P/2026-10-01_2026-12-18-warm; store=/data/tk1125/fast-turn/seen-store
        base="--dir $O --from 2026-10-01 --to 2026-12-18 --store $store --gate 954.20 406.25 52.408" ;;
  new) O=$P/2026-02-01_2026-07-31; store=/data/tk1125/risk-row/2026-02-01_2026-07-31/warm-store
       base="--dir $O --from 2026-02-01 --to 2026-07-31 --store $store --gate 2141.191 1119.75 68.059" ;;
  *) echo "seen | new"; exit 2 ;;
esac
R=$D/$1
fills=; for g in 0 250 500 750; do fills+="$R/p$g/fills.tsv "; done
look="$D/alpha-look fast-turn $base --tape /data/p42-tk599/tick-store --threads 2 --out $R"
ssh "${SSH_ID[@]}" root@5.231.25.224 "mkdir -p $R && cat > $R/job.sh && systemd-run --unit=tk1125-stood-$1 --collect -p MemoryMax=6G -p CPUQuota=200% -p Nice=15 -p EnvironmentFile=/root/.chft.env bash $R/job.sh" <<JOB
set -e
$look --stood-fills $R > $R/fills.log 2>&1
$P/alpha-wickentry.b48be59a book walk --beyond-after --fills $fills --store $O/warm-store --stored-only --threads 2 --out $R/walk.tsv > $R/walk.summary 2> $R/walk.err
$look --stood $R --slip /data/tk1125/stop-slip/$1/walk.tsv > $R/stood.log 2>&1
JOB
