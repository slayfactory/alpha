#!/usr/bin/env python3
"""TK-1045: collects the compact null results (res_<batch>.json from nullread45.py) into null_summary.json for read45: {kind: {head: {year: [Δ pp a month per draw]}}};
kinds n2 / n1 (H-418 heads b1..b4, from batches.json) and n3t (engine N3t of F1n, head f1n, batches n3t_0 / n3t_1). Prints the counts and the percentiles.

  python3 agg_nulls45.py <nulls dir>
"""
import json
import os
import sys

import numpy as np

d = sys.argv[1]
out = {"n2": {}, "n1": {}, "n3t": {}}
for b in json.load(open(f"{d}/batches.json")):
    p = f"{d}/res_{b['batch']}.json"
    if not os.path.exists(p):
        continue
    res = json.load(open(p))
    o = out[b["kind"]].setdefault(b["head"], {"2025": [], "2026": []})
    for nm in b["names"]:
        o["2025"].append(res[nm][0])
        o["2026"].append(res[nm][1])
for part in (0, 1):
    p = f"{d}/res_n3t_{part}.json"
    if os.path.exists(p):
        res = json.load(open(p))
        o = out["n3t"].setdefault("f1n", {"2025": [], "2026": []})
        for nm in sorted(res):
            o["2025"].append(res[nm][0])
            o["2026"].append(res[nm][1])
json.dump(out, open(f"{d}/null_summary.json", "w"))
for k, v in out.items():
    for h, y in v.items():
        print(k, h, "draws", len(y["2025"]), {yr: [round(float(np.percentile(x, q)), 2) for q in (5, 50, 95)] for yr, x in y.items()})
