#!/usr/bin/env python3
"""TK-916: listing-only of data.binance.vision futures/um for the 2024 window 2023-12-12 .. 2024-12-11 (copy of TK-898 list2025.py).
Kinds: aggTrades, klines1m, fundingRate (monthly, for the record only). Output /data/tk916/list/files.tsv (kind sym period size etag)."""
import os
import sys
import time
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, "/data/p42-tk695/code")
import tk686_probe as P  # noqa: E402

OUT = "/data/tk916/list"
os.makedirs(OUT, exist_ok=True)
D0, D1 = "2023-12-12", "2024-12-11"
t0 = time.time()
dirs = sorted(p.rstrip("/").split("/")[-1] for k, p, _, _ in P.s3_list(P.BASE + "daily/aggTrades/", "/") if k == "dir")
syms = [s for s in dirs if s.endswith("USDT") and "_" not in s]
print("dirs", len(dirs), "USDT", len(syms), int(time.time() - t0), flush=True)
with ThreadPoolExecutor(8) as pool:
    agg = dict(zip(syms, pool.map(lambda s: P.list_kind("aggTrades", s, D0, D1), syms)))
need = sorted(s for s, v in agg.items() if v)
rows = [("aggTrades", s, d, z, e) for s, v in agg.items() for d, z, e in v]
print("aggTrades files", len(rows), "coins", len(need), int(time.time() - t0), flush=True)
for kind in ("klines1m", "fundingRate"):
    with ThreadPoolExecutor(8) as pool:
        res = list(pool.map(lambda s: P.list_kind(kind, s, D0, D1), need))
    n = 0
    for s, v in zip(need, res):
        rows += [(kind, s, d, z, e) for d, z, e in v]
        n += len(v)
    print(kind, n, int(time.time() - t0), flush=True)
with open(OUT + "/files.tsv.tmp", "w", encoding="utf-8") as f:
    for r in rows:
        f.write("\t".join(map(str, r)) + "\n")
os.replace(OUT + "/files.tsv.tmp", OUT + "/files.tsv")
print("done", len(rows), int(time.time() - t0), flush=True)
