#!/usr/bin/env python3
"""TK-968 FIX 2 / 3 summary from scan.tsv: effective-tick scope by year / class; norm5 rebin approximation on k = 1 setups; the no-normal setups
by year · month · coin · class with the coverage reason.   python3 sanity_sum.py <scan.tsv> <tk955 win root>"""
import csv
import json
import sys
from collections import Counter

import numpy as np

sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
from feat import rebin  # noqa: E402

rows = list(csv.DictReader(open(sys.argv[1]), delimiter="\t"))
root = sys.argv[2]
M = [json.loads(l) for l in open(f"{root}/meta.jsonl")]
cls = lambda r: {"win": "win", "loss": "small", "stop": "stop"}.get(r["out"], r["ev"])  # noqa: E731
print("## effective tick (k = grid multiple of the TK-955 tick)")
for y in ("2025", "2026"):
    R = [r for r in rows if r["day"][:4] == y]
    kk = Counter(int(r["k"]) for r in R)
    big = [r for r in R if int(r["k"]) > 1]
    print(f"{y}: setups {len(R)} · k>1 {len(big)} ({100 * len(big) / len(R):.1f} %) · k {dict(sorted(kk.items()))} · by class {dict(Counter(cls(r) for r in big))} "
          f"· coins {len({r['sym'] for r in big})}")
    st = [r for r in R if cls(r) == "stop"]
    print(f"   stops with k>1: {sum(int(r['k']) > 1 for r in st)} of {len(st)}")
print("coins with k>1:", Counter(r["sym"] for r in rows if int(r["k"]) > 1).most_common(12))
# norm5 approximation on k = 1 setups (the rebin formula with k = 1 vs the stored medians of the 5-window sums)
rat = []
for r, m in zip(rows, M):
    if int(r["k"]) != 1 or r["norm_file"] != "1":
        continue
    z = dict(np.load(f"{root}/n/{m['sym']}-{m['anchor']}.npz"))
    z1, _ = rebin(z, 1)
    a, b = z1["norm5"][:, :21].astype(float), z["norm5"][:, :21].astype(float)
    ok = b > 0
    rat.append(np.median(a[ok] / b[ok]) if ok.any() else np.nan)
rat = np.array(rat)
print(f"## norm5 rebin approximation (Σ of medians ÷ median of Σ, distances 0…20, per-setup median over k = 1 setups, n {np.isfinite(rat).sum()}): "
      f"p10 {np.nanpercentile(rat, 10):.3f} · median {np.nanmedian(rat):.3f} · p90 {np.nanpercentile(rat, 90):.3f}")
print("## no-normal setups")
nn = [(r, m) for r, m in zip(rows, M) if r["norm_file"] != "1" or str(r["n_norm"]) in ("0", "None")]
print("| year | month | coin | class | n_norm | status | replay start − w0, min | unverified s | ob hours missing | TK-952 month flag |")
print("|---|---|---|---|---|---|---|---|---|---|")
for r, m in sorted(nn, key=lambda x: x[0]["day"]):
    print(f"| {r['day'][:4]} | {r['day'][:7]} | {r['sym']} | {cls(r)} | {r['n_norm']} | {r['status']} | {r['replay_start_rel_w0_min']} | {r['unverified_s']} | "
          f"{r['ob_missing']} | {r['verified_note']} |")
for y in ("2025", "2026"):
    a = [cls(r) for r, _ in nn if r["day"][:4] == y]
    st = sum(cls(r) == "stop" for r in rows if r["day"][:4] == y)
    print(f"{y}: no-normal {len(a)} · {dict(Counter(a))} · stops dropped {a.count('stop')} of {st} ({100 * a.count('stop') / max(st, 1):.1f} %)")
print("by month:", dict(sorted(Counter(r["day"][:7] for r, _ in nn).items())))
