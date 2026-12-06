#!/usr/bin/env python3
"""TK-916: plan of the 2024 download (window 2023-12-12 .. 2024-12-11, copy of TK-901 tk901_plan.py) split into 7-day batches.
  python3 tk916_plan.py <files.tsv> <universe-2024.json> <exclude.txt (TK-916: /dev/null — universe_2024.py already filtered TradFi)> <plan_dir>
Per batch <plan_dir>/<id>/missing.tsv (rows `kind sym day size etag`, kind aggTrades | klines — the input of tk916_dl.py);
<plan_dir>/batches.json — [{id, d0, d1, agg_files, agg_bytes, kl_files, kl_bytes}]; <plan_dir>/expect.json — listing per month."""
import datetime as D
import json
import os
import sys
from collections import defaultdict

FILES, UNI, TRADFI, OUT = sys.argv[1:5]
D0, D1, STEP = "2023-12-12", "2024-12-11", 7
uni = set(json.load(open(UNI, encoding="utf-8"))) - set(open(TRADFI, encoding="utf-8").read().split())
rows = []
for line in open(FILES, encoding="utf-8"):
    k, s, d, z, e = line.rstrip("\n").split("\t")
    if k in ("aggTrades", "klines1m") and s in uni and D0 <= d <= D1:
        rows.append(("aggTrades" if k == "aggTrades" else "klines", s, d, int(z), e))
a, b = D.date.fromisoformat(D0), D.date.fromisoformat(D1)
batches = []
x = a
while x <= b:
    y = min(x + D.timedelta(STEP - 1), b)
    batches.append({"id": "b%02d" % len(batches), "d0": x.isoformat(), "d1": y.isoformat()})
    x = y + D.timedelta(1)
by = defaultdict(list)
for r in rows:
    for bt in batches:
        if bt["d0"] <= r[2] <= bt["d1"]:
            by[bt["id"]].append(r)
            break
month = defaultdict(lambda: {"agg_files": 0, "agg_bytes": 0, "kl_files": 0, "kl_bytes": 0})
for r in rows:
    m = month[r[2][:7]]
    p = "agg" if r[0] == "aggTrades" else "kl"
    m[p + "_files"] += 1
    m[p + "_bytes"] += r[3]
for bt in batches:
    rs = sorted(by[bt["id"]], key=lambda r: (r[2], r[1], r[0]))
    os.makedirs(f"{OUT}/{bt['id']}", exist_ok=True)
    with open(f"{OUT}/{bt['id']}/missing.tsv", "w", encoding="utf-8") as f:
        for r in rs:
            f.write("\t".join(map(str, r)) + "\n")
    for p, kind in (("agg", "aggTrades"), ("kl", "klines")):
        bt[p + "_files"] = sum(1 for r in rs if r[0] == kind)
        bt[p + "_bytes"] = sum(r[3] for r in rs if r[0] == kind)
json.dump(batches, open(f"{OUT}/batches.json", "w"), indent=1)
tot = {k: sum(m[k] for m in month.values()) for k in ("agg_files", "agg_bytes", "kl_files", "kl_bytes")}
json.dump({"window": [D0, D1], "contracts": len(uni), "contracts_with_rows": len({r[1] for r in rows}), "total": tot,
           "month": dict(sorted(month.items()))}, open(f"{OUT}/expect.json", "w"), indent=1)
print("contracts", len(uni), "batches", len(batches), "agg files", tot["agg_files"], "GB %.2f" % (tot["agg_bytes"] / 1e9),
      "klines files", tot["kl_files"], "GB %.2f" % (tot["kl_bytes"] / 1e9),
      "max batch GB %.2f" % (max(bt["agg_bytes"] + bt["kl_bytes"] for bt in batches) / 1e9))
