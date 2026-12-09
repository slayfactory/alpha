#!/usr/bin/env python3
"""TK-968 FIX 2: park cells of the feature pass vs TK-954 park.npz at the same (setup, τ ∈ [t, t + 59,5 s]) — share within 2 % per year, split by
the effective-tick multiple k (info.jsonl `k`, else scan.tsv), and the families that differ.   python3 cmp_year.py <feat dir> [scan.tsv]"""
import csv
import json
import sys
from collections import Counter

import numpy as np

d = sys.argv[1]
K = {}
if len(sys.argv) > 2:
    for r in csv.DictReader(open(sys.argv[2]), delimiter="\t"):
        K[(r["sym"], int(r["i"]))] = int(r["k"])
z = np.load("/data/tk954/out/park.npz")
keys = z["keys"].tolist(); kw = {k: i for i, k in enumerate(keys)}
win, tau, X = z["win"], z["tau"], z["X"]
feats = z["feats"].tolist()
fam = {r["name"]: r["family"] for r in csv.DictReader(open(f"{d}/features.tsv"), delimiter="\t")}
order = np.argsort(win, kind="stable"); ws = win[order]
tot, eq, fd = Counter(), Counter(), {}
for l in open(f"{d}/info.jsonl"):
    r = json.loads(l)
    if "err" in r or r["ev"] != "trade":
        continue
    k = f"trade|{r['sym']}|{r['t']}"
    if k not in kw:
        continue
    kk = r.get("k", K.get((r["sym"], r["i"]), 0))
    grp = (r["day"][:4], "k=1" if kk == 1 else "k>1" if kk > 1 else "k?")
    f = np.load(f"{d}/f/{r['i']}.npz")
    a, b = np.searchsorted(ws, kw[k], "left"), np.searchsorted(ws, kw[k], "right")
    sel = order[a:b]
    t_old, X_old = tau[sel], X[sel]
    m = np.isin(f["tau"], t_old) & (f["tau"] >= r["t"]) & (f["tau"] <= r["t"] + 59_500)
    Xn, Xo = f["X"][m], X_old[np.searchsorted(t_old, f["tau"][m])]
    c = np.isclose(np.nan_to_num(Xn, nan=-9e9), np.nan_to_num(Xo, nan=-9e9), rtol=0.02, atol=1e-3)
    tot[grp] += c.size; eq[grp] += int(c.sum())
    tot[grp + ("setups",)] += 1
    fd.setdefault(grp, Counter())
    for j in np.flatnonzero(~c.all(0)):
        fd[grp][fam.get(feats[j], "?")] += int((~c[:, j]).sum())
for g in sorted(k for k in tot if len(k) == 2):
    print(f"{g[0]} {g[1]}: setups {tot[g + ('setups',)]} · cells within 2 % {eq[g] / tot[g]:.4f} of {tot[g]} · differing by family {fd[g].most_common(6)}")
