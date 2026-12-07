#!/usr/bin/env python3
"""TK-960: day-block bootstrap (block ⌈n^(1/3)⌉ days, 5 000 draws) of the variant − base daily P&L, per year: ΔΣ 90 % interval and the share of draws with ΔSharpe > 0.
  python3 boot.py <base root:cell> <root:cell:label>…"""
import sys
import numpy as np
import lib as L
rng = np.random.default_rng(960)


def daily(rows, y):
    lo, hi = L.YEARS[y]
    y0 = L.C.ms(lo); nd = (L.C.ms(hi) - y0) // L.DAYMS + 1
    d = np.zeros(nd)
    for r in rows:
        if r["y"] == y:
            d[min(nd - 1, (r["ext"] - y0) // L.DAYMS)] += r["pnl"]
    return d


def sh(x):
    return x.mean(axis=-1) / x.std(axis=-1, ddof=1) * np.sqrt(365)


br, bc = sys.argv[1].split(":")[:2]
base = L.load_cell(br, bc)
print("| variant vs base | year | ΔΣ $ [90 %] | ΔSharpe | P(ΔSharpe > 0) |\n|---|---|---|---|---|")
for spec in sys.argv[2:]:
    root, cell, lab = spec.split(":")
    v = L.load_cell(root, cell)
    for y in ("2025", "2026"):
        a, b = daily(base, y), daily(v, y)
        n = len(a); blk = int(np.ceil(n ** (1 / 3))); nb = int(np.ceil(n / blk))
        st = rng.integers(0, n - blk + 1, (5000, nb))
        idx = (st[:, :, None] + np.arange(blk)).reshape(5000, -1)[:, :n]
        A, B = a[idx], b[idx]
        dS = (B - A).sum(axis=1)
        dsh = sh(B) - sh(A)
        lo_, hi_ = np.percentile(dS, [5, 95])
        print(f"| {lab} | {y} | {b.sum() - a.sum():+.0f} [{lo_:+.0f}; {hi_:+.0f}] | {sh(b) - sh(a):+.2f} | {(dsh > 0).mean():.2f} |")
