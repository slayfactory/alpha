#!/usr/bin/env python3
"""TK-916: 2024 universe (rule TK-621: aggTrades on >= 1 day of the window 2023-12-12 .. 2024-12-11), TradFi excluded by
/data/p42-tk695/tradfi.txt (В-175) except names whose aggTrades end before 2025 (reused crypto symbols, printed).
Sizes per month for the card and the go / no-go (resident = `.tk` at the TK-901 ratio 0,219 + m42 growth at the TK-899 2025 ratio (4,00 − 2,02) / 7,92 of the klines zips).
  python3 universe_2024.py  → /data/tk916/universe-2024.json, /data/tk916/sizes.json"""
import collections
import json

F = "/data/tk916/list/files.tsv"
D0, D1 = "2023-12-12", "2024-12-11"
tradfi = set(open("/data/p42-tk695/tradfi.txt").read().split())
agg = collections.defaultdict(dict)
kl = collections.defaultdict(dict)
fr = collections.defaultdict(dict)
for line in open(F, encoding="utf-8"):
    k, s, p, z, _ = line.rstrip("\n").split("\t")
    {"aggTrades": agg, "klines1m": kl, "fundingRate": fr}[k][s][p] = int(z)
alive = [s for s in agg if any(D0 <= d <= D1 for d in agg[s])]
tf = sorted(s for s in alive if s in tradfi)
print("tradfi names with aggTrades in the window:", tf, {s: (min(agg[s]), max(agg[s]), len(agg[s])) for s in tf})
# a TradFi name trading in 2024 is a reused crypto symbol (Binance TradFi perpetuals start in 2025; ANTUSDT = Aragon, MDTUSDT = Measurable Data):
# kept as crypto
reused = sorted(s for s in tf if max(agg[s]) < "2025-01-01")
u = sorted(s for s in alive if s not in tradfi or s in reused)
print("tradfi names kept as reused crypto symbols:", reused)
print("crypto contracts:", len(u), "of", len(alive))
first = {s: min(agg[s]) for s in u}
last = {s: max(agg[s]) for s in u}
print("alive on", D0, sum(1 for s in u if first[s] <= D0), "| listed after", sum(1 for s in u if first[s] > D0),
      "| stopped before", D1, sum(1 for s in u if last[s] < D1))
M = collections.defaultdict(lambda: collections.Counter())
for s in u:
    for d, z in agg[s].items():
        if D0 <= d <= D1:
            M[d[:7]]["agg_files"] += 1
            M[d[:7]]["agg_bytes"] += z
            M[d[:7]]["coins_" + s] = 1
    for d, z in kl[s].items():
        if D0 <= d <= D1:
            M[d[:7]]["kl_files"] += 1
            M[d[:7]]["kl_bytes"] += z
rows = {}
for m in sorted(M):
    c = M[m]
    rows[m] = {"coins": sum(1 for k in c if k.startswith("coins_")), "agg_files": c["agg_files"], "agg_gb": round(c["agg_bytes"] / 1e9, 2),
               "kl_files": c["kl_files"], "kl_gb": round(c["kl_bytes"] / 1e9, 3)}
    print(m, rows[m])
A = sum(r["agg_gb"] for r in rows.values())
K = sum(r["kl_gb"] for r in rows.values())
na = sum(r["agg_files"] for r in rows.values())
nk = sum(r["kl_files"] for r in rows.values())
nm = sum(1 for s in u for d in agg[s] if D0 <= d <= D1 and d not in kl[s])
fz = sum(z for s in u for p, z in fr[s].items())
big = sorted(((z, s, d) for s in u for d, z in agg[s].items() if D0 <= d <= D1), reverse=True)[:3]
R = {"window": [D0, D1], "contracts": len(u), "tradfi_seen": tf, "kept_reused": reused, "agg_files": na, "agg_gb": round(A, 2), "kl_files": nk, "kl_gb": round(K, 3),
     "agg_days_without_klines": nm, "funding_monthly_files": sum(len(v) for v in fr.values()), "funding_mb": round(fz / 1e6, 1),
     "tk_gb_model_0219": round(A * 0.219, 1), "m42_gb_model": round(K * (4.00 - 2.02) / 7.92, 2), "largest": big, "month": rows}
print(json.dumps({k: v for k, v in R.items() if k != "month"}))
json.dump(u, open("/data/tk916/universe-2024.json", "w"))
json.dump(R, open("/data/tk916/sizes.json", "w"), indent=1)
