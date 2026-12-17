#!/usr/bin/env python3
"""TK-1125: does a per-coin sort «rest in advance / virtual limits / skip» hold on later wicks of the same coin-day? (seen data, descriptive; reads events.npz of wick_sample.py, quote lag 0).

Sort key (causal, OURS): the share of returns among the last 10 RESOLVED virtual fills of the same coin-day and k (both sides; resolved = outcome time <= the time of the current fill).
Judged on the current fill: line A (limit alone) and the gated line (flip + 4 ms taker). Second table: the first half of the coin-day (UTC) against the second half.

  srv: FEE_MK=1.4 FEE_TK=3.5 /data/tk592/venv/bin/python mode_sort.py <out dir>
"""
import json
import os
import sys

import numpy as np

MK, TK = float(os.environ.get("FEE_MK", "1.4")), float(os.environ.get("FEE_TK", "3.5"))
out = sys.argv[1]
E = np.load(os.path.join(out, "events.npz"))["E"]
E = E[E[:, 2] == 0]
side, k, ti, PL, cls, exit_p, exit_dt = E[:, 0], E[:, 1], E[:, 3], E[:, 4], E[:, 7], E[:, 8], E[:, 9]
cd = E[:, 36].astype(int)
netA = side * (exit_p - PL) / PL * 1e4 - np.where(cls == 1, 2 * MK, MK + TK)
e = E[:, 16 + 2 * 4 + 1]
netG = np.where(np.isnan(e), np.nan, side * (exit_p - e) / e * 1e4 - np.where(cls == 1, TK + MK, 2 * TK))
r10 = np.full(len(E), np.nan)
half = np.zeros(len(E), int)
for kk in np.unique(k):
    for c in np.unique(cd[k == kk]):
        ix = np.where((k == kk) & (cd == c))[0]
        end = ti[ix] + exit_dt[ix]
        o = np.argsort(end)
        es, rs = end[o], (cls[ix][o] == 1).astype(float)
        cs = np.concatenate([[0.0], np.cumsum(rs)])
        n_prior = np.searchsorted(es, ti[ix], side="right")
        ok = n_prior >= 10
        r10[ix[ok]] = (cs[n_prior[ok]] - cs[n_prior[ok] - 10]) / 10
        half[ix] = ((ti[ix] % 86_400_000) >= 43_200_000).astype(int)
f = open(os.path.join(out, f"mode-sort-mk{MK:g}-tk{TK:g}.md"), "w")
f.write(f"# TK-1125 mode sort (measured, seen data; fees maker {MK:g} / taker {TK:g} bps)\n\n## 1. Return share of the last 10 resolved fills of the coin-day -> the current fill\n\n"
        "| k · last-10 return share | n | return share now | A net / trade | A net sum | gated n | gated net / trade | gated net sum |\n|---|---|---|---|---|---|---|---|\n")
B = ((-1, 0.5, "< 0.5"), (0.5, 0.7, "0.5-0.7"), (0.7, 0.85, "0.7-0.8"), (0.85, 2, ">= 0.9"))
for kk in np.unique(k):
    for lo, hi, nm in B:
        m = (k == kk) & (r10 >= lo) & (r10 < hi)
        if m.any():
            g = netG[m]
            g = g[~np.isnan(g)]
            f.write(f"| k {kk:g} · {nm} | {int(m.sum())} | {(cls[m] == 1).mean():.2f} | {netA[m].mean():+.1f} | {netA[m].sum():+.0f} | {len(g)} | {(g.mean() if len(g) else 0):+.1f} | {g.sum():+.0f} |\n")
    m = (k == kk) & np.isnan(r10)
    if m.any():
        f.write(f"| k {kk:g} · fewer than 10 prior | {int(m.sum())} | {(cls[m] == 1).mean():.2f} | {netA[m].mean():+.1f} | {netA[m].sum():+.0f} | | | |\n")
f.write("\n## 2. First half of the coin-day (UTC) -> second half, line A\n\n| k · first half | coin-days | second half: positive coin-days | n fills | net / trade | net sum |\n|---|---|---|---|---|---|\n")
for kk in np.unique(k):
    pos, neg = [], []
    for c in np.unique(cd[k == kk]):
        a = (k == kk) & (cd == c) & (half == 0)
        b = (k == kk) & (cd == c) & (half == 1)
        if a.sum() >= 5 and b.sum() >= 5:
            (pos if netA[a].mean() > 0 else neg).append(netA[b])
    for nm, grp in (("net > 0", pos), ("net <= 0", neg)):
        if grp:
            allv = np.concatenate(grp)
            f.write(f"| k {kk:g} · {nm} | {len(grp)} | {sum(1 for g in grp if g.sum() > 0)} | {len(allv)} | {allv.mean():+.1f} | {allv.sum():+.0f} |\n")
f.close()
