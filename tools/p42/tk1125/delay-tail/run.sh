#!/bin/bash
# Glue: TK-1125 H-636 (`kb/task/TK-1125/delay-tail.md`), on srv: `alpha-look assembly --brake --delay-tail` over stored lots of
# version 4 (read only): H-621's at 4 and 8 ms, the assembly's at 4 and 16 ms (old post-only rule). Computes nothing.
# usage: run.sh <alpha-look> <out dir>
set -euo pipefail
export LC_ALL=C
B=$1; O=$2
H=/tmp/tk1125-po; L=/data/tk1125/assembly/lots; N=/data/tk1125/newdays; TICKS=/data/p42-tk599/tick-store
NF=$N/2026-02-01_2026-07-31; NO=$N/2026-10-01_2026-12-18-warm
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }
# the old rule's lots laid out as the reader takes a pass: `sn/`, `walk.tsv`, `store/`
for R in fj oct; do
  mkdir -p $O/old/$R
  ln -sfn $L/$R $O/old/$R/sn; ln -sfn $L/$R/walk.tsv $O/old/$R/walk.tsv; ln -sfn $H/$R/new4/store $O/old/$R/store
done
s=$(date +%s)
nice -n 10 $B assembly --brake --delay-tail --flights 4 \
  --range $NF 2026-02-01 2026-07-31 $H/fj/new4 0 0 0 --range $NO 2026-10-01 2026-12-18 $H/oct/new4 0 0 0 \
  --slow-range $NF 2026-02-01 2026-07-31 $H/fj/new8c 0 0 0 --slow-range $NO 2026-10-01 2026-12-18 $H/oct/new8c 0 0 0 \
  --old-range $NF 2026-02-01 2026-07-31 $O/old/fj 0 0 0 --old-range $NO 2026-10-01 2026-12-18 $O/old/oct 0 0 0 \
  --tape $TICKS --threads 6 --out $O > $O/run.log 2>&1 || { tail -20 $O/run.log; exit 1; }
echo "wall delay-tail $(( $(date +%s) - s )) s"
