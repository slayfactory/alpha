#!/bin/bash
# TK-986 (coordinator order 11.12): fetch the remaining vendor liquidation hours (compact parquet, raw never stored) into ONE shared directory.
#   srv:  systemd-run --unit=tk986-liqrest --nice=15 -p CPUQuota=100% -p MemoryMax=6G -p EnvironmentFile=/root/.chft.env --collect /data/tk986/code/liq_fetch_rest.sh
# Starts only after unit tk985-liqdl has finished (one downloader at a time); plan = hours with liquidation objects (status API, coverage.csv + fresh csv) not yet present in
# /data/tk931/liq/all, /data/tk985/s1b/liq/all or the output; chunks of 240 hours; stops before a chunk if free disk on /data < 25 GB.
# Out: /data/liq-vendor/all/<YYYY-MM-DD_HH>.parquet (same compact schema as /data/tk931/liq/all) + /data/liq-vendor/log.csv (hour, *, status, rows); resumable (log.csv).
set -u
OUT=/data/liq-vendor; mkdir -p $OUT
while systemctl is-active --quiet tk985-liqdl; do sleep 60; done
/usr/bin/python3 - <<'PY'
import csv, os, glob
have = set()
for d in ("/data/tk931/liq/all", "/data/tk985/s1b/liq/all", "/data/liq-vendor/all"):
    have |= {os.path.basename(f)[:-8].replace("_", " ") for f in glob.glob(d + "/*.parquet")}
hours = set()
for p in ("/data/tk931/coverage.csv", "/data/tk985/audit/fresh-2026-11-25.csv", "/data/tk986/out/fresh.csv"):
    if os.path.exists(p):
        for r in csv.DictReader(open(p)):
            if r["liquidations"].isdigit() and int(r["liquidations"]) > 0:
                hours.add(r["hour"])
todo = sorted(hours - have)
with open("/data/liq-vendor/plan.csv", "w") as f:
    f.write("kind,hour,symbol\n")
    for h in todo:
        f.write(f"all,{h},\n")
print("plan", len(todo), "hours; have", len(have), flush=True)
PY
N=$(($(wc -l < $OUT/plan.csv) - 1))
i=0
while [ $i -lt $N ]; do
  free=$(df --output=avail -BG /data | tail -1 | tr -dc 0-9)
  if [ "$free" -lt 25 ]; then echo "STOP free=${free}G < 25G at $i/$N"; exit 3; fi
  { echo "kind,hour,symbol"; tail -n +2 $OUT/plan.csv | sed -n "$((i+1)),$((i+240))p"; } > $OUT/chunk.csv
  NPROC=1 /data/tk931/venv/bin/python /data/tk931/extract.py $OUT/chunk.csv $OUT >> $OUT/run.log 2>&1
  i=$((i+240)); echo "chunk done $i/$N free=${free}G" >> $OUT/run.log
done
echo DONE >> $OUT/run.log
