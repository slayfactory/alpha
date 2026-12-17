#!/usr/bin/env python3
"""TK-1125: attack on the lead of mode_sort.py (a high return share of the last 10 resolved virtual fills -> rest the limit in advance) and on line A itself (seen data, descriptive; events.npz, quote lag 0).

Tables: (1) line A split by how fast the outcome came (<= 2 ms = the sweep itself or a bounce inside it; no order can act there); (2) the share of instant continuations by the level distance;
(3) the lead (last-10 return share >= 0.7 and >= 0.9; OUR cut points, fixed before the look at this table, the data were seen once): months, coin-days, concentration, side, day group, and the same money when a return
that came within L ms of the fill is counted as no exit (flat at the level, fees paid) for L = 4 / 230 ms (an ASSUMPTION, not a bound: the exit order cannot be resting before the fill; pass 2 `wick_armed.py` arms the exit instead).

  srv: FEE_MK=1.4 FEE_TK=3.5 /data/tk592/venv/bin/python lead_attack.py <out dir>
"""
import json
import os
import sys

import numpy as np
import pandas as pd

MK, TK = float(os.environ.get("FEE_MK", "1.4")), float(os.environ.get("FEE_TK", "3.5"))
out = sys.argv[1]
E = np.load(os.path.join(out, "events.npz"))["E"]
meta = json.load(open(os.path.join(out, "meta.json")))["meta"]
E = E[E[:, 2] == 0]
side, k, ti, PL, dbps, cls, exit_p, exit_dt = E[:, 0], E[:, 1], E[:, 3], E[:, 4], E[:, 5], E[:, 7], E[:, 8], E[:, 9]
cd = E[:, 36].astype(int)
grp = np.array([m["grp"] for m in meta])[cd]
month = np.array([m["date"][:7] for m in meta])[cd]
gross = side * (exit_p - PL) / PL * 1e4
netA = gross - np.where(cls == 1, 2 * MK, MK + TK)
r10 = np.full(len(E), np.nan)
for kk in np.unique(k):
    for c in np.unique(cd[k == kk]):
        ix = np.where((k == kk) & (cd == c))[0]
        end = ti[ix] + exit_dt[ix]
        o = np.argsort(end)
        cs = np.concatenate([[0.0], np.cumsum((cls[ix][o] == 1).astype(float))])
        n_prior = np.searchsorted(end[o], ti[ix], side="right")
        ok = n_prior >= 10
        r10[ix[ok]] = (cs[n_prior[ok]] - cs[n_prior[ok] - 10]) / 10
f = open(os.path.join(out, f"lead-attack-mk{MK:g}-tk{TK:g}.md"), "w")
f.write(f"# TK-1125 lead attack (measured, seen data; fees maker {MK:g} / taker {TK:g} bps)\n\n## 1. Line A by the speed of the outcome\n\n| k · outcome within | n | returns | continuations | net / trade | net sum |\n|---|---|---|---|---|---|\n")
for kk in np.unique(k):
    for lo, hi, nm in ((-1, 2, "<= 2 ms"), (2, 1000, "2 ms - 1 s"), (1000, 60000, "1 - 60 s"), (60000, 1e12, "> 60 s")):
        m = (k == kk) & (exit_dt > lo) & (exit_dt <= hi)
        if m.any():
            f.write(f"| k {kk:g} · {nm} | {int(m.sum())} | {int((cls[m] == 1).sum())} | {int((cls[m] == 2).sum())} | {netA[m].mean():+.1f} | {netA[m].sum():+.0f} |\n")
f.write("\n## 2. Instant (<= 2 ms) continuations by the level distance k d\n\n| k · level distance | n | instant continuation share | instant return share | A net / trade |\n|---|---|---|---|---|\n")
for kk in np.unique(k):
    dist = kk * dbps
    for lo, hi, nm in ((0, 30, "< 30 bps"), (30, 100, "30-100"), (100, 300, "100-300"), (300, 1e9, ">= 300")):
        m = (k == kk) & (dist >= lo) & (dist < hi)
        if m.any():
            f.write(f"| k {kk:g} · {nm} | {int(m.sum())} | {((cls[m] == 2) & (exit_dt[m] <= 2)).mean():.2f} | {((cls[m] == 1) & (exit_dt[m] <= 2)).mean():.2f} | {netA[m].mean():+.1f} |\n")
f.write("\n## 3. The lead: last-10 return share of the coin-day at / above the cut -> the current fill, line A\n\n"
        "| k · cut | n | coin-days | return share | net / trade | net sum | best 5 coin-days | without them | positive coin-days | buy under n x net | sell over n x net | enr n x net | ctl n x net | "
        "returns <= 4 ms flat: net / trade | returns <= 230 ms flat: net / trade | by month net sum (n) |\n|" + "---|" * 16 + "\n")
for kk in np.unique(k):
    for cut in (0.7, 0.85):
        m = (k == kk) & (r10 >= cut)
        if not m.any():
            continue
        s = pd.Series(netA[m]).groupby(cd[m]).sum().sort_values()

        def sub(mm):
            return f"{int(mm.sum())} x {netA[mm].mean():+.1f}" if mm.any() else "0"

        def flat(L):
            fast = m & (cls == 1) & (exit_dt <= L)
            v = np.where(fast, -(MK + TK), netA)
            return v[m].mean()
        mo = " · ".join(f"{x[5:]}: {netA[m & (month == x)].sum():+.0f} ({int((m & (month == x)).sum())})" for x in sorted(set(month)))
        f.write(f"| k {kk:g} · >= {cut:g} | {int(m.sum())} | {len(s)} | {(cls[m] == 1).mean():.2f} | {netA[m].mean():+.1f} | {netA[m].sum():+.0f} | {s.tail(5).sum():+.0f} | {s.sum() - s.tail(5).sum():+.0f} | {int((s > 0).sum())} | "
                f"{sub(m & (side > 0))} | {sub(m & (side < 0))} | {sub(m & (grp == 'enr'))} | {sub(m & (grp == 'ctl'))} | {flat(4):+.1f} | {flat(230):+.1f} | {mo} |\n")
f.write("\n## 4. The complement: last-10 return share < 0.5 -> the reverse at the level (gross of the stop-entry with the move = minus the gross of A; fees and the entry slippage NOT taken)\n\n| k | n | continuation share | reverse gross / trade | of it in outcomes <= 2 ms | in later outcomes |\n|---|---|---|---|---|---|\n")
for kk in np.unique(k):
    m = (k == kk) & (r10 < 0.5)
    if m.any():
        fast = m & (exit_dt <= 2)
        f.write(f"| {kk:g} | {int(m.sum())} | {(cls[m] == 2).mean():.2f} | {-gross[m].mean():+.1f} | {-gross[fast].sum() / m.sum():+.1f} | {-gross[m & ~fast].sum() / m.sum():+.1f} |\n")
f.close()
