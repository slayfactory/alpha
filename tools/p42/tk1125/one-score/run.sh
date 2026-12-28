#!/bin/bash
# Glue: TK-1125 H-634 (`kb/task/TK-1125/one-score.md`), on srv: `alpha-look assembly --score` over H-621's stored lots of version 4 at
# 4 ms (read only). Computes nothing. Outputs in /tmp/tk1125-os.   usage: run.sh <signs|eye|read>
set -euo pipefail
export LC_ALL=C
STAGE=$1; W=/tmp/tk1125-os; H=/tmp/tk1125-po
NF=/data/tk1125/newdays/2026-02-01_2026-07-31; NO=/data/tk1125/newdays/2026-10-01_2026-12-18-warm
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }
mkdir -p $W/$STAGE
s=$(date +%s)
$W/bin/alpha-look assembly --score $STAGE --signs-file $W/signs.tsv --flights 4 \
  --range $NF 2026-02-01 2026-07-31 $H/fj/new4 0 0 0 --range $NO 2026-10-01 2026-12-18 $H/oct/new4 0 0 0 \
  --tape /data/p42-tk599/tick-store --threads 6 --out $W/$STAGE > $W/$STAGE/run.log 2>&1 || { tail -20 $W/$STAGE/run.log; exit 1; }
echo "wall $STAGE $(( $(date +%s) - s )) s"
