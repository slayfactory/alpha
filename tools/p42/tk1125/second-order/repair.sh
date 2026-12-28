#!/bin/bash
# Glue: TK-1125, the stop's charge repaired (`kb/task/TK-1125/post-only.md`): H-621's versions table (`/tmp/tk1125-po/versions.sh`) by
# this tree's reader on H-621's stored lots and walks (read only), into /tmp/tk1125-so/rep/v<flight>. Computes nothing.
# usage: repair.sh <4|8>
set -euo pipefail
export LC_ALL=C
F=$1
H=/tmp/tk1125-po; OUT=/tmp/tk1125-so/rep/v$F
NF=/data/tk1125/newdays/2026-02-01_2026-07-31; NO=/data/tk1125/newdays/2026-10-01_2026-12-18-warm
case $F in
  4) NEWS=new4 ;;
  8) NEWS=new8c ;;
  *) echo "flight: 4 | 8"; exit 2 ;;
esac
mkdir -p $OUT
s=$(date +%s)
/tmp/tk1125-so/bin/alpha-look assembly --versions --flights $F \
  --range $NF 2026-02-01 2026-07-31 $H/fj/$NEWS 0 0 0 --range $NO 2026-10-01 2026-12-18 $H/oct/$NEWS 0 0 0 \
  --stored-range $NF 2026-02-01 2026-07-31 /dev/shm/tk1125-assembly/fj 0 0 0 \
  --stored-range $NO 2026-10-01 2026-12-18 /dev/shm/tk1125-assembly/oct 0 0 0 \
  --tape /data/p42-tk599/tick-store --threads 3 --out $OUT > $OUT/run.log 2>&1 || { tail -20 $OUT/run.log; exit 1; }
echo "wall versions $F $(( $(date +%s) - s )) s"
