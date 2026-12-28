#!/bin/bash
# Glue: TK-1125 H-636, the 12 ms cell's rows (`kb/task/TK-1125/delay-tail.md`), on srv after `run.sh` (its `old/`) and `chain12.sh`.
# Computes nothing.   usage: run12.sh <alpha-look> <out dir> <run.sh's out dir>
set -euo pipefail
export LC_ALL=C
B=$1; O=$2; OLD=$3/old
H=/tmp/tk1125-po; W=/tmp/tk1125-dt12; N=/data/tk1125/newdays; TICKS=/data/p42-tk599/tick-store
NF=$N/2026-02-01_2026-07-31; NO=$N/2026-10-01_2026-12-18-warm
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }
mkdir -p $O
s=$(date +%s)
nice -n 10 $B assembly --brake --delay-tail --flights 4 \
  --range $NF 2026-02-01 2026-07-31 $W/fj/four12 0 0 0 --range $NO 2026-10-01 2026-12-18 $W/oct/four12 0 0 0 \
  --slow-range $NF 2026-02-01 2026-07-31 $H/fj/new8c 0 0 0 --slow-range $NO 2026-10-01 2026-12-18 $H/oct/new8c 0 0 0 \
  --old-range $NF 2026-02-01 2026-07-31 $OLD/fj 0 0 0 --old-range $NO 2026-10-01 2026-12-18 $OLD/oct 0 0 0 \
  --mid-range $NF 2026-02-01 2026-07-31 $W/fj/new12 0 0 0 --mid-range $NO 2026-10-01 2026-12-18 $W/oct/new12 0 0 0 \
  --tape $TICKS --threads 6 --out $O > $O/run.log 2>&1 || { tail -20 $O/run.log; exit 1; }
echo "wall delay-tail-12 $(( $(date +%s) - s )) s"
