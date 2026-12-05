#!/bin/bash
# TK-881: the 3-day context columns (m3, rg3, s1/s2/s3) for the 1 330 candidates of the TK-878 batch tables; no engine, one python per window (≤ 3 at once).
#   systemd-run --unit=tk881-ctx --collect -p MemoryMax=20G -p CPUQuota=300% -p Nice=15 bash /data/tk881/code/run_ctx.sh
set -uo pipefail
B=/data/tk878/batch; O=/data/tk881/ctx; CODE=/data/tk881/code; PY=/data/tk592/venv/bin/python; T=/data/p42-tk621
mkdir -p $O
for w in m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd; do
  C=$T/$w/cache; [ $w = fwd ] && C=/data/tk855/bot/cache
  $PY -I $CODE/ftab_ctx.py $B/ftab_$w.csv $C $O/ctx_$w.csv --gate 2>> $O/ctx.log || echo "FAIL $w" >> $O/ctx.log
done
echo done >> $O/ctx.log
