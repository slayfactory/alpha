#!/usr/bin/env python3
"""TK-858 S8: download Binance USD-M `metrics` daily files (5m sum_open_interest) for the coins / days of the 429 trades
(entry day ± 1) -> /data/p42-tk858/oi/<SYM>/<SYM>-metrics-<date>.zip. Idempotent; 8 parallel."""
import datetime as dt
import json
import os
import subprocess
from concurrent.futures import ThreadPoolExecutor

OUT = "/data/p42-tk858/oi"
URL = "https://data.binance.vision/data/futures/um/daily/metrics/{s}/{s}-metrics-{d}.zip"
T = json.load(open("/data/p42-tk858/prep/trades.json"))
jobs = set()
for r in T:
    a = dt.datetime.fromtimestamp(r["entry_ms"] / 1000, dt.timezone.utc).date()
    b = dt.datetime.fromtimestamp(r["last_ms"] / 1000, dt.timezone.utc).date()
    d = a - dt.timedelta(days=1)
    while d <= b:
        jobs.add((r["sym"], d.isoformat()))
        d += dt.timedelta(days=1)


def get(j):
    s, d = j
    p = f"{OUT}/{s}/{s}-metrics-{d}.zip"
    if os.path.exists(p) and os.path.getsize(p) > 0:
        return 0
    os.makedirs(f"{OUT}/{s}", exist_ok=True)
    r = subprocess.run(["curl", "-sf", "--retry", "3", "-o", p, URL.format(s=s, d=d)])
    return r.returncode


with ThreadPoolExecutor(8) as ex:
    rc = list(ex.map(get, sorted(jobs)))
print("files", len(jobs), "failed", sum(1 for x in rc if x))
