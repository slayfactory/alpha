#!/usr/bin/env python3
"""TK-898: listing-only (no downloads) of data.binance.vision futures/um for 2025 (+ warm-up from 2024-12-01). Reuses tk686_probe.list_kind."""
import sys, time, json, os
sys.path.insert(0, "/data/p42-tk695/code")
import tk686_probe as P
from concurrent.futures import ThreadPoolExecutor
OUT = "/data/tk898/list"; os.makedirs(OUT, exist_ok=True)
D0, D1 = "2024-12-01", "2025-12-31"
t0 = time.time()
dirs = sorted(p.rstrip("/").split("/")[-1] for k, p, _, _ in P.s3_list(P.BASE + "daily/aggTrades/", "/") if k == "dir")
syms = [s for s in dirs if s.endswith("USDT") and "_" not in s]
print("dirs", len(dirs), "USDT", len(syms), int(time.time() - t0), flush=True)
rows = []
with ThreadPoolExecutor(6) as pool:
    agg = dict(zip(syms, pool.map(lambda s: P.list_kind("aggTrades", s, D0, D1), syms)))
need = sorted(s for s, v in agg.items() if v)
print("aggTrades files", sum(len(v) for v in agg.values()), "coins", len(need), int(time.time() - t0), flush=True)
rows += [("aggTrades", s, d, z, e) for s, v in agg.items() for d, z, e in v]
for kind in ("klines1m", "metrics", "premium1m", "fundingRate", "bookDepth"):
    with ThreadPoolExecutor(6) as pool:
        res = list(pool.map(lambda s: P.list_kind(kind, s, D0, D1), need))
    n = 0
    for s, v in zip(need, res):
        rows += [(kind, s, d, z, e) for d, z, e in v]; n += len(v)
    print(kind, n, int(time.time() - t0), flush=True)
    with open(f"{OUT}/files.tsv", "w", encoding="utf-8") as f:
        for r in rows: f.write("\t".join(map(str, r)) + "\n")
print("done", len(rows), int(time.time() - t0), flush=True)
