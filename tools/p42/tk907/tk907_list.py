#!/usr/bin/env python3
"""TK-907: listing (no downloads) of Binance SPOT daily aggTrades + klines 1m on data.binance.vision for the coins of our futures stores.
  python3 tk907_list.py <out_dir> <d0> <d1>
Futures universe = /data/tk898/universe-2025.json (586) ∪ /data/p42-tk621/universe/symbols-crypto.txt (c539) minus TradFi.
Spot pair of a contract: the same symbol if spot has it, else the base without the size prefix (1000PEPEUSDT → PEPEUSDT,
1000000MOGUSDT → MOGUSDT, 1MBABYDOGEUSDT → BABYDOGEUSDT), else ALIAS; no pair → `-` in map.tsv (a fact for the hypothesis).
Out: map.tsv (futures, spot|-, how), files.tsv (kind sym day size etag; kind aggTrades | klines1m — the format of /data/tk898/list/files.tsv),
summary.json (per month: coins, files, GB)."""
import json
import os
import re
import sys
import time
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, "/data/p42-tk695/code")
import tk686_probe as P  # noqa: E402  (s3_list, list_kind of TK-686)

OUT, D0, D1 = sys.argv[1:4]
P.BASE = "data/spot/"
ALIAS = {"LUNA2USDT": "LUNAUSDT"}  # Terra 2.0: futures LUNA2, spot LUNA
PREFIX = re.compile(r"^(1000000|100000|10000|1000|1M)(?=[A-Z])")
os.makedirs(OUT, exist_ok=True)
t0 = time.time()
fut = set(json.load(open("/data/tk898/universe-2025.json", encoding="utf-8")))
fut |= set(open("/data/p42-tk621/universe/symbols-crypto.txt", encoding="utf-8").read().replace(",", " ").split())
fut -= set(open("/data/p42-tk695/tradfi.txt", encoding="utf-8").read().split())
spot_dirs = {p.rstrip("/").split("/")[-1] for k, p, _, _ in P.s3_list(P.BASE + "daily/aggTrades/", "/") if k == "dir"}
print("futures", len(fut), "spot aggTrades dirs", len(spot_dirs), int(time.time() - t0), flush=True)
pairs = []
for f in sorted(fut):
    if f in spot_dirs:
        pairs.append((f, f, "same"))
    elif PREFIX.sub("", f) in spot_dirs and PREFIX.sub("", f) != f:
        pairs.append((f, PREFIX.sub("", f), "prefix"))
    elif ALIAS.get(f) in spot_dirs:
        pairs.append((f, ALIAS[f], "alias"))
    else:
        pairs.append((f, "-", "none"))
with open(f"{OUT}/map.tsv", "w", encoding="utf-8") as fh:
    fh.write("".join("\t".join(p) + "\n" for p in pairs))
spot = sorted({s for _, s, _ in pairs if s != "-"})
print("spot pairs", len(spot), "no spot", sum(1 for p in pairs if p[1] == "-"), flush=True)
rows = []
for kind in ("aggTrades", "klines1m"):
    with ThreadPoolExecutor(8) as pool:
        res = list(pool.map(lambda s: P.list_kind(kind, s, D0, D1), spot))
    for s, v in zip(spot, res):
        rows += [(kind, s, d, z, e) for d, z, e in v]
    print(kind, sum(len(v) for v in res), int(time.time() - t0), flush=True)
with open(f"{OUT}/files.tsv", "w", encoding="utf-8") as fh:
    fh.write("".join("\t".join(map(str, r)) + "\n" for r in rows))
M = defaultdict(lambda: {"coins": set(), "agg_files": 0, "agg_bytes": 0, "kl_files": 0, "kl_bytes": 0})
for k, s, d, z, _ in rows:
    m = M[d[:7]]
    p = "agg" if k == "aggTrades" else "kl"
    m[p + "_files"] += 1
    m[p + "_bytes"] += z
    if k == "aggTrades":
        m["coins"].add(s)
summ = {"window": [D0, D1], "futures": len(fut), "spot_pairs": len(spot),
        "how": {h: sum(1 for p in pairs if p[2] == h) for h in ("same", "prefix", "alias", "none")},
        "spot_with_agg": len({r[1] for r in rows if r[0] == "aggTrades"}),
        "month": {k: {**{x: v[x] for x in v if x != "coins"}, "coins": len(v["coins"])} for k, v in sorted(M.items())}}
summ["total"] = {x: sum(v[x] for v in summ["month"].values()) for x in ("agg_files", "agg_bytes", "kl_files", "kl_bytes")}
json.dump(summ, open(f"{OUT}/summary.json", "w"), indent=1)
print("done rows", len(rows), "agg GB %.2f kl GB %.2f" % (summ["total"]["agg_bytes"] / 1e9, summ["total"]["kl_bytes"] / 1e9), int(time.time() - t0), flush=True)
