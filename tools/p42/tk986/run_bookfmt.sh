#!/bin/bash
# TK-986 book part: ONE unit = (1) trades hours of the 18 monthly L2 samples (BTC, ATOM) -> /data/tk986/dlm, (2) fmt probe on the orderbook files already there,
# (3) trade -> book delay per month. Output /data/tk986/out/bookfmt.json, bookdelay.json.
#   srv: systemd-run --unit=tk986-bookfmt --nice=10 -p CPUQuota=100% -p MemoryMax=8G -p EnvironmentFile=/root/.chft.env --collect /data/tk986/code/run_bookfmt.sh
set -u
DLM=/data/tk986/dlm; OUT=/data/tk986/out; PY=/data/tk931/venv/bin/python; C=/data/tk986/code
CASES=""; JOBS=$OUT/bookfmt_jobs.txt; : > $JOBS
for d in $(ls $DLM | sort); do
  for s in BTCUSDT ATOMUSDT; do CASES="$CASES $d:14:$s"; echo "$d 14 $s trades" >> $JOBS; done
done
$PY $C/dl_probe.py $DLM @$JOBS > $OUT/bookfmt_dl.log 2>&1
$PY $C/book_fmt.py fmt $DLM $OUT/bookfmt.json $CASES > $OUT/bookfmt.log 2>&1
$PY $C/book_fmt.py delay $DLM $OUT/bookdelay.json $CASES > $OUT/bookdelay.log 2>&1
echo BOOKFMTDONE >> $OUT/bookdelay.log
