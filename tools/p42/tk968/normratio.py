#!/usr/bin/env python3
"""TK-968 critic step-0 FIX 1: per-year ratio of the TK-955 normals (as the feature pass uses them: rebinned to the effective tick k·g when
k > 1) to the TK-930 normals of the same setup (TK-954 input), p10 / median / p90 per year × (k = 1 | k > 1) × (tick equal | not).
Per setup and field: Σ over both sides and distances 0…9 (norm1, norm5) or both sides (normsum), TK-955 ÷ TK-930.
  python3 normratio.py <scan.tsv>   (PYTHONPATH = tk968 code: feat.rebin)"""
import csv
import json
import sys
from collections import defaultdict

import numpy as np
from feat import rebin

K = {int(r["i"]): (int(r["k"]), float(r["tick"])) for r in csv.DictReader(open(sys.argv[1]), delimiter="\t")
     if r["tick"] not in ("", "None") and r["k"] not in ("", "None")}
m930 = {}
for l in open("/data/tk930/run/meta.jsonl"):
    m = json.loads(l)
    if m.get("status") == "ok":
        m930[(m["ev"], m["sym"], int(m["t_in"]))] = m
R = defaultdict(lambda: defaultdict(list))
n_miss = 0
for i, l in enumerate(open("/data/tk955/win/meta.jsonl")):
    m = json.loads(l)
    a = m930.get((m["ev"], m["sym"], int(m["anchor"])))
    if a is None or i not in K:
        continue
    try:
        zb = dict(np.load(f"/data/tk955/win/n/{m['sym']}-{m['anchor']}.npz"))
        zf = np.load(f"/data/tk930/run/w/{a['sym']}-{a['t']}.npz")
        za = {q: zf[q] for q in ("norm1", "norm5", "normsum")}
    except (OSError, KeyError):
        n_miss += 1
        continue
    if not {"norm1", "norm5", "normsum"} <= set(zb):
        n_miss += 1
        continue
    k, g = K[i]
    if k > 1:
        zb, _ = rebin(zb, k)
    same = abs(k * g - float(a["tick"])) <= 1e-12 * max(1.0, float(a["tick"]))
    grp = (m["day"][:4], "k=1" if k == 1 else "k>1", "tick=" if same else "tick≠")
    for f in ("norm1", "norm5"):
        x, y = float(np.sum(zb[f][:, :10])), float(np.sum(za[f][:, :10]))
        if y > 0:
            R[grp][f].append(x / y)
    x, y = float(np.sum(zb["normsum"])), float(np.sum(za["normsum"]))
    if y > 0:
        R[grp]["normsum"].append(x / y)
print(f"missing normal files: {n_miss}")
print("year\tk\ttick\tfield\tn\tp10\tmedian\tp90")
for grp in sorted(R):
    for f, v in R[grp].items():
        p = np.percentile(v, [10, 50, 90])
        print("\t".join(grp) + f"\t{f}\t{len(v)}\t{p[0]:.3f}\t{p[1]:.3f}\t{p[2]:.3f}")
for y in ("2025", "2026"):
    for f in ("norm1", "norm5", "normsum"):
        v = [x for g, d in R.items() if g[0] == y for x in d[f]]
        if v:
            print(f"ALL {y} {f}: n {len(v)} · median {np.median(v):.3f}")
