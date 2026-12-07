#!/usr/bin/env python3
"""TK-947 step 1: listing of data.binance.vision futures/um daily/aggTrades for every USDT contract, 2024-12-01 … today (no downloads),
plus a Binance fapi exchangeInfo snapshot (onboardDate, deliveryDate, status, underlyingType).  srv, stdlib; reuses tk686_probe.
  python3 list_all.py <out dir>   →  <out>/agg.tsv (sym, day, size), <out>/exinfo.json
"""
import json, os, sys, time, urllib.request
sys.path.insert(0, "/data/p42-tk695/code")
import tk686_probe as P
from concurrent.futures import ThreadPoolExecutor

OUT = sys.argv[1]
os.makedirs(OUT, exist_ok=True)
D0, D1 = "2024-12-01", time.strftime("%Y-%m-%d", time.gmtime())
t0 = time.time()
with urllib.request.urlopen("https://fapi.binance.com/fapi/v1/exchangeInfo", timeout=60) as r:
    open(f"{OUT}/exinfo.json", "wb").write(r.read())
dirs = sorted(p.rstrip("/").split("/")[-1] for k, p, _, _ in P.s3_list(P.BASE + "daily/aggTrades/", "/") if k == "dir")
syms = [s for s in dirs if s.endswith("USDT") and "_" not in s]
print("dirs", len(dirs), "USDT", len(syms), int(time.time() - t0), flush=True)
with ThreadPoolExecutor(8) as pool:
    agg = dict(zip(syms, pool.map(lambda s: P.list_kind("aggTrades", s, D0, D1), syms)))
with open(f"{OUT}/agg.tsv.tmp", "w", encoding="utf-8") as f:
    for s in syms:
        for d, z, _ in agg[s]:
            f.write(f"{s}\t{d}\t{z}\n")
os.replace(f"{OUT}/agg.tsv.tmp", f"{OUT}/agg.tsv")
print("done files", sum(len(v) for v in agg.values()), "coins", sum(1 for v in agg.values() if v), int(time.time() - t0), flush=True)
