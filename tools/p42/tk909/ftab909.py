#!/usr/bin/env python3
"""TK-909: static candidate table for the engine check of the H17 cells (prereg PS-1182, check (b)).

  python3 ftab909.py <ftab_<w>.csv> <window T0 YYYY-MM-DD> <cache dir> <out.csv>     (srv, /data/tk592/venv/bin/python)

Columns (1 = skip): k5 = night 00–03 GMT+4 OR h3 (must reproduce the K5N run, fa=h3n of `--ftab @hot`),
g125 / g150 / g200 = night OR (h3 AND BTC heat < T); BTC heat as tools/p42/tk906/causes.py btc_hot (causal). An empty h3 stays a pass (as h3n).
"""
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
sys.path.insert(0, os.path.join(HERE, ".."))
import causes as C  # noqa: E402

src, t0, cache, out = sys.argv[1:5]
base = C.ms(t0)
_, bq = C.btc_close(cache)
n = 0
with open(out, "w", newline="") as fo:
    wr = csv.writer(fo)
    wr.writerow(["sym", "sig_ms", "k5", "g125", "g150", "g200"])
    for r in csv.DictReader(open(src)):
        s = int(r["sig_ms"])
        night = ((base + s) // 3_600_000 + 4) % 24 < 4
        e = s // 60000 - 1
        bh = (bq[e + 1] - bq[e - 59]) / ((bq[e + 1] - bq[e - 1439]) / 24) if 1440 <= e < len(bq) - 1 and bq[e + 1] > bq[e - 1439] else float("nan")
        h = r["h3"]
        if h == "" and not night:
            wr.writerow([r["sym"], s, "", "", "", ""])
            continue
        hot = h == "1"
        row = [1 if night or hot else 0] + [1 if night or (hot and bh < t) else 0 for t in (1.25, 1.5, 2.0)]
        wr.writerow([r["sym"], s] + row)
        n += 1
print(f"{out}: {n} rows with a value")
