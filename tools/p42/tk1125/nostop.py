#!/usr/bin/env python3
"""TK-1125: the owner's reading of the limit at the wick — NO stop (he named none): virtual fill at the level, exit by limit at the centre frozen at the fill, else a 600 s time-out (seen data, descriptive).

Reads events.npz of `STOP_MULT=1e9 LAGS=0 wick_sample.py run`. The tail read of VESSELS § 6: how far against us the price goes before the outcome, in units of the level distance k d, and what a stop at
m x k d would do BY ARITHMETIC on the same fills (exit at the stop level itself, no gap, re-arming not modelled: a model row, optimistic for the stop).
Sort key of mode_sort.py (return share of the last 10 resolved fills of the coin-day) beside.

  srv: FEE_MK=1.4 FEE_TK=3.5 /data/tk592/venv/bin/python nostop.py <out dir>
"""
import json
import os
import sys

import numpy as np
import pandas as pd

MK, TK = float(os.environ.get("FEE_MK", "1.4")), float(os.environ.get("FEE_TK", "3.5"))
out = sys.argv[1]
E = np.load(os.path.join(out, "events.npz"))["E"]
M = json.load(open(os.path.join(out, "meta.json")))
meta = M["meta"]
side, k, ti, PL, dbps, rng, cls, exit_p, exit_dt, ext = E[:, 0], E[:, 1], E[:, 3], E[:, 4], E[:, 5], E[:, 6], E[:, 7], E[:, 8], E[:, 9], E[:, 10]
cd = E[:, 36].astype(int)
month = np.array([m["date"][:7] for m in meta])[cd]
grp = np.array([m["grp"] for m in meta])[cd]
gross = side * (exit_p - PL) / PL * 1e4
net = gross - np.where(cls == 1, 2 * MK, MK + TK)
dist = k * dbps
ov = side * (PL - ext) / PL * 1e4 / dist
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
f = open(os.path.join(out, f"nostop-mk{MK:g}-tk{TK:g}.md"), "w")
f.write(f"# TK-1125 no-stop line (measured, seen data; fees maker {MK:g} / taker {TK:g} bps)\n\ncoin-days {len(meta)} of {M['planned']} (enr {sum(m['grp'] == 'enr' for m in meta)}, ctl {sum(m['grp'] == 'ctl' for m in meta)}), "
        f"events {len(E)}, wall {M['wall']} s\n\n")
H = "| cut | n | returns n x net bps | time-outs n x net bps | return share | net / trade | net sum | worst trade | worst 5 coin-days | best 5 coin-days | positive coin-days |\n|" + "---|" * 11 + "\n"


def row(label, m, v=None):
    v = net if v is None else v
    if not m.any():
        return f"| {label} | 0 |" + " |" * 9 + "\n"
    w, s = m & (cls == 1), m & (cls == 3)
    g = pd.Series(v[m]).groupby(cd[m]).sum().sort_values()
    return (f"| {label} | {int(m.sum())} | {int(w.sum())} x {(v[w].mean() if w.any() else 0):+.1f} | {int(s.sum())} x {(v[s].mean() if s.any() else 0):+.1f} | {w.sum() / m.sum():.2f} | {v[m].mean():+.1f} | {v[m].sum():+.0f} | "
            f"{v[m].min():+.0f} | {g.head(5).sum():+.0f} | {g.tail(5).sum():+.0f} | {int((g > 0).sum())} of {len(g)} |\n")


f.write("## 1. Limit alone, no stop: exit at the centre or at 600 s\n\n" + H)
for kk in np.unique(k):
    a = k == kk
    f.write(row(f"k {kk:g} · all", a))
    f.write(row(f"k {kk:g} · buy under", a & (side > 0)))
    f.write(row(f"k {kk:g} · sell over", a & (side < 0)))
    for b, nm in ((0, "range < 3 %"), (1, "3-10 %"), (2, "10-30 %"), (3, ">= 30 %")):
        f.write(row(f"k {kk:g} · trailing 60-min {nm}", a & (np.digitize(np.nan_to_num(rng, nan=-1), [3, 10, 30]) == b) & ~np.isnan(rng)))
    f.write(row(f"k {kk:g} · enr", a & (grp == "enr")))
    f.write(row(f"k {kk:g} · ctl", a & (grp == "ctl")))
    for lo, hi, nm in ((-1, 0.5, "last-10 return share < 0.5"), (0.5, 0.7, "0.5-0.7"), (0.7, 0.85, "0.7-0.8"), (0.85, 2, ">= 0.9")):
        f.write(row(f"k {kk:g} · {nm}", a & (r10 >= lo) & (r10 < hi)))
    for mo in sorted(set(month)):
        f.write(row(f"k {kk:g} · {mo}", a & (month == mo)))
f.write("\n## 2. Tail read: the farthest move against the fill before the outcome, in units of the level distance k d\n\n"
        "| k | n | level distance bps p50 | mean | p50 | p90 | p99 | share >= 0.5 | >= 1 | >= 2 | >= 3 | >= 5 | returns: mean | time-outs: mean | return within 2 ms | 1 s | 60 s | 600 s |\n|" + "---|" * 18 + "\n")
for kk in np.unique(k):
    a = k == kk
    w = a & (cls == 1)
    f.write(f"| {kk:g} | {int(a.sum())} | {np.median(dist[a]):.0f} | {ov[a].mean():.2f} | {np.median(ov[a]):.2f} | {np.percentile(ov[a], 90):.2f} | {np.percentile(ov[a], 99):.2f} | "
            + " | ".join(f"{(ov[a] >= x).mean():.2f}" for x in (0.5, 1, 2, 3, 5)) + f" | {ov[w].mean():.2f} | {ov[a & (cls == 3)].mean():.2f} | "
            + " | ".join(f"{(w & (exit_dt <= x)).sum() / a.sum():.2f}" for x in (2, 1000, 60000, 600001)) + " |\n")
f.write("\n## 3. A stop at m x k d by arithmetic on the same fills (model: exit at the stop level, taker; no gap, no re-arming)\n\n| k · m | stopped n | net / trade | net sum | worst 5 coin-days | positive coin-days |\n|---|---|---|---|---|---|\n")
for kk in np.unique(k):
    a = k == kk
    for m_ in (0.5, 1, 2, 3, 5):
        st = ov >= m_
        v = np.where(st, -m_ * dist - (MK + TK), net)
        g = pd.Series(v[a]).groupby(cd[a]).sum().sort_values()
        f.write(f"| k {kk:g} · {m_:g} | {int((a & st).sum())} | {v[a].mean():+.1f} | {v[a].sum():+.0f} | {g.head(5).sum():+.0f} | {int((g > 0).sum())} of {len(g)} |\n")
    f.write(f"| k {kk:g} · none | 0 | {net[a].mean():+.1f} | {net[a].sum():+.0f} | | |\n")
f.write("\n## 4. Gated real entry under the same exits (no stop): the first with-us taker print >= reaction + L\n\n| k · reaction · L | n | return share | level -> entry bps | net / trade | net sum | worst trade |\n|---|---|---|---|---|---|---|\n")
RN = ("turn", "decay", "flip")
for kk in np.unique(k):
    a = k == kk
    for r in range(3):
        for l, L in ((1, 4), (2, 230)):
            e = E[:, 16 + r * 4 + l]
            m = a & ~np.isnan(e)
            if m.any():
                v = side[m] * (exit_p[m] - e[m]) / e[m] * 1e4 - np.where(cls[m] == 1, TK + MK, 2 * TK)
                f.write(f"| k {kk:g} · {RN[r]} · {L} ms | {int(m.sum())} | {(cls[m] == 1).mean():.2f} | {(side[m] * (e[m] - PL[m]) / PL[m] * 1e4).mean():+.1f} | {v.mean():+.1f} | {v.sum():+.0f} | {v.min():+.0f} |\n")
f.write("\n## 5. The same line when a return that came within L ms of the fill is counted as no exit (flat at the level, fees paid): the exit order cannot rest before the fill (an ASSUMPTION — a flat exit at the level, not a fill model; pass 2 `wick_armed.py` replaces it with armed exits)\n\n"
        "| cut | n | returns within 4 ms | L 4 ms: net / trade | net sum | positive coin-days | L 230 ms: net / trade | net sum | without the worst 5 and best 5 coin-days (L 4 ms): net sum |\n|" + "---|" * 9 + "\n")
rb = np.digitize(np.nan_to_num(rng, nan=-1), [3, 10, 30])
for kk in np.unique(k):
    a = k == kk
    cuts = [("all", a), ("buy under", a & (side > 0)), ("sell over", a & (side < 0)), ("trailing 60-min >= 10 %", a & (rb >= 2)), ("trailing 60-min >= 30 %", a & (rb == 3)),
            ("last-10 return share >= 0.7", a & (r10 >= 0.7)), ("last-10 return share >= 0.9", a & (r10 >= 0.85)), ("last-10 return share < 0.5", a & (r10 < 0.5))]
    for nm, m in cuts:
        if not m.any():
            continue
        v4 = np.where((cls == 1) & (exit_dt <= 4), -(MK + TK), net)
        v230 = np.where((cls == 1) & (exit_dt <= 230), -(MK + TK), net)
        g = pd.Series(v4[m]).groupby(cd[m]).sum().sort_values()
        mid = g.iloc[5:-5].sum() if len(g) > 10 else float("nan")
        f.write(f"| k {kk:g} · {nm} | {int(m.sum())} | {int((m & (cls == 1) & (exit_dt <= 4)).sum())} | {v4[m].mean():+.1f} | {v4[m].sum():+.0f} | {int((g > 0).sum())} of {len(g)} | {v230[m].mean():+.1f} | {v230[m].sum():+.0f} | {mid:+.0f} |\n")
f.write("\n## 6. By month, L 4 ms flat-exit assumption: net sum (n)\n\n| month | " + " | ".join(f"k {kk:g}" for kk in np.unique(k)) + " | " + " | ".join(f"k {kk:g} buy under" for kk in np.unique(k)) + " |\n|" + "---|" * (1 + 2 * len(np.unique(k))) + "\n")
v4 = np.where((cls == 1) & (exit_dt <= 4), -(MK + TK), net)
for mo in sorted(set(month)):
    cells = [f"{v4[(k == kk) & (month == mo)].sum():+.0f} ({int(((k == kk) & (month == mo)).sum())})" for kk in np.unique(k)]
    cells += [f"{v4[(k == kk) & (month == mo) & (side > 0)].sum():+.0f} ({int(((k == kk) & (month == mo) & (side > 0)).sum())})" for kk in np.unique(k)]
    f.write(f"| {mo} | " + " | ".join(cells) + " |\n")
f.close()
