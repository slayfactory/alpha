#!/bin/sh
# Glue: TK-1125 H-541 (eat-time-draft.md), `alpha-look spent`: the stick of every marked lot from the stored tape, one test. Computes nothing.
# systemd-run --unit=tk1125-spent --collect -p MemoryMax=12G -p CPUQuota=300% -p CPUWeight=10 sh /data/tk1125/spent/spent.sh
set -eu
D=/data/tk1125; P=$D/spent; R=$D/recheck/run
s=$(date +%s)
"$P/alpha-look" spent --run $R/p0 $R/p500 $R/p250 $R/p750 --walk $D/behind/walk-mended.tsv --days $D/blow-elsewhere/days.tsv \
  --a-lots $D/behind/out/lots.tsv --b-marks $D/passport/out/passport-marks.tsv --rows $D/critic-small/tape.tsv \
  --out $P/out --threads 3
echo "wall $(($(date +%s) - s)) s"
