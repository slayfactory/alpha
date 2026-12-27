#!/bin/bash
# Glue: TK-1125 H-609, the server side (computes nothing). usage: run.sh seen|new - one systemd unit, two threads, nice 15:
# 1. `fast-turn --slip-gaps` writes the live cell's fills and trigger gaps; 2. `book walk --stop-at` prices the stopped lots sold
# 0 / 1 / 4 / 28 / 108 / 508 / 2008 ms after the trigger through the same books as the stored exits (4 = the stored sale);
# 3. `fast-turn --slip` reads it. `seen` first: its slip-borders.tsv is carried to `new`.
set -euo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/../../../_ssh.sh"
P=/data/tk1125/newdays; D=/data/tk1125/stop-slip
case ${1:?seen|new} in
  seen) O=$P/2026-10-01_2026-12-18-warm; store=/data/tk1125/fast-turn/seen-store; borders=
        base="--dir $O --from 2026-10-01 --to 2026-12-18 --store $store --gate 954.20 406.25 52.408" ;;
  new) O=$P/2026-02-01_2026-07-31; store=/data/tk1125/risk-row/2026-02-01_2026-07-31/warm-store; borders="--slip-borders $D/seen/slip-borders.tsv"
       base="--dir $O --from 2026-02-01 --to 2026-07-31 --store $store --gate 2141.191 1119.75 68.059" ;;
  *) echo "seen | new"; exit 2 ;;
esac
R=$D/$1
fills=; for g in 0 250 500 750; do fills+="$R/in/p$g/fills.tsv "; done
look="$D/alpha-look fast-turn $base --tape /data/p42-tk599/tick-store --threads 2"
step1="$look --slip-gaps $R/in --out $R > $R/gaps.log 2>&1"
step2="$P/alpha-wickentry.b48be59a book walk --fills $fills --store $O/warm-store --stored-only --stop-at 0,1,4,28,108,508,2008 --ticks /data/p42-tk599/tick-store --signal \"mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42\" --grid-mo 0:125,250:187,500:0,750:62 --threads 2 --out $R/walk.tsv > $R/walk.summary 2> $R/walk.err"
step3="$look --slip $R/walk.tsv $borders --out $R > $R/slip.log 2>&1"
ssh "${SSH_ID[@]}" root@5.231.25.224 "mkdir -p $R/in && cat > $R/job.sh && systemd-run --unit=tk1125-slip-$1 --collect -p MemoryMax=6G -p CPUQuota=200% -p Nice=15 -p EnvironmentFile=/root/.chft.env bash $R/job.sh" <<JOB
set -e
$step1
$step2
$step3
JOB
