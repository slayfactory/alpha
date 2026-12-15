#!/usr/bin/env python3
"""TK-1107 gate: the vendor book versus the public tape at the return trigger (TK-989 gate b: best ask at tb 37 .. 66 bps above the last buy print).

Reads the stored legs of TK-989 (legs.csv) and the stored captured books of TK-984 (book/b/*.npz: the raw vendor snapshot at tb, the tape around the leg).
No engine, no new pass over the tick store.

  gate_offset.py <legs.csv> <bookdir> <out.md>

Per leg (size 500, every class): top = raw best ask (buy leg) / best bid (sell leg) of the snapshot stamped tb; ref(tau) = last same-side tape print with time <= tb + tau.
dev(tau) = side * (top - ref) / ref in bps (+ = book worse for us than the tape).  A clock offset between the vendor stamp and the tape shows as a minimum of the
median |dev(tau)| at tau != 0, the same tau in every class and era.  Other readings printed: dev against the drift of the tape before tb (selection by the trigger),
dev against the spread, the share of legs where the book top lies outside [min, max] of the same-side prints within +-1 s.
"""
import sys

import numpy as np
import pandas as pd

TAUS = np.arange(-3000, 3001, 50)


def leg_stats(z, ms, kind):
    """returns (top, tb, tape_t, tape_p) for the buy / sell side of the capture at `ms`; tape sorted by time and filtered to the same side."""
    capidx = {int(x): j for j, x in enumerate(z["cap_t"])}
    i = capidx[ms]
    ob, oa = z["cap_off_b"], z["cap_off_a"]
    if kind == "buy":
        lv = z["ap"][oa[i]:oa[i + 1]]
    else:
        lv = z["bp"][ob[i]:ob[i + 1]]
    if len(lv) == 0:
        return None
    tb = int(z["cap_tb"][i])
    tt, tp, tbm = z["tt"], z["tp"], z["tbm"]
    m = tbm if kind == "buy" else ~tbm
    t, p = tt[m], tp[m]
    o = np.argsort(t, kind="stable")
    bid = z["bp"][ob[i]:ob[i + 1]]
    ask = z["ap"][oa[i]:oa[i + 1]]
    other = (bid[0] if kind == "buy" else ask[0]) if len(bid) and len(ask) else np.nan
    return int(lv[0]), tb, t[o], p[o], float(other)


def main(legs_csv, bookdir, out):
    legs = pd.read_csv(legs_csv)
    legs = legs[(legs["size"] == 500) & legs.cls.isin(["e1", "e2", "e12", "rt", "trail", "stop"])].copy()
    recs = []
    curves = []
    for (sym, sig), g in legs.groupby(["sym", "sig"]):
        z = np.load(f"{bookdir}/b/{sym}-{sig}.npz")
        for r in g.itertuples():
            res = leg_stats(z, int(r.ms), r.kind)
            if res is None:
                continue
            top, tb, t, p, other = res
            side = 1.0 if r.kind == "buy" else -1.0
            if len(t) == 0:
                continue
            idx = np.searchsorted(t, tb + TAUS, side="right") - 1
            ok = idx >= 0
            ref = np.where(ok, p[np.clip(idx, 0, None)], np.nan)
            dev = side * (top - ref) / ref * 1e4
            i0 = np.searchsorted(t, tb, side="right") - 1
            ref0 = p[i0] if i0 >= 0 else np.nan
            # tape drift into tb: ref(tb) against ref(tb - 1000)
            ia = np.searchsorted(t, tb - 1000, side="right") - 1
            drift = side * (ref0 - p[ia]) / p[ia] * 1e4 if (ia >= 0 and i0 >= 0) else np.nan
            # same-side prints within +-1 s of tb: is the book top outside their range?
            w = (t >= tb - 1000) & (t <= tb + 1000)
            if w.any():
                lo, hi = p[w].min(), p[w].max()
                outside = (top < lo) if side > 0 else (top > hi)  # the book top is on the cheap side of every print
                above = (top > hi) if side > 0 else (top < lo)
            else:
                outside, above = np.nan, np.nan
            mid = (top + other) / 2 if other == other else np.nan
            recs.append(dict(sym=sym, sig=sig, ms=int(r.ms), cls=r.cls, year=r.day[:4], era=r.era, tb=tb, age=int(r.ms) - tb,
                             dev0=float(dev[np.searchsorted(TAUS, 0)]), drift=drift, spread=r.spread, top=top, ref0=ref0,
                             half_spread_bps=side * (top - mid) / mid * 1e4 if mid == mid else np.nan, above=above, outside=outside, n_t=len(t)))
            curves.append(dev)
    d = pd.DataFrame(recs)
    C = np.array(curves)
    L = []
    P = L.append
    P("# TK-1107 gate — the vendor book against the public tape at the leg (TK-989 gate b), measured on the stored legs and captured books\n")
    P(f"Legs read: {len(d)} (size 500, TK-989 legs.csv ∩ TK-984 captured books); sign: + = the raw book top at tb is worse for us than the last same-side tape print ≤ tb + τ, bps. Median per cell; n beside.\n")
    P("## 1. dev at τ = 0 and the τ that minimises the median |dev| (a clock offset shows as a sharp minimum at τ ≠ 0, the same in every class)\n")
    P("| class | year | n | median dev(0) bps | share |dev(0)| > 20 bps | τ* (ms, min of median |dev|) | median |dev(τ*)| | median |dev(0)| |")
    P("|---|---|---|---|---|---|---|---|---|")
    for key, g in d.groupby(["cls", "year"]):
        cv = C[g.index.values]
        md = np.nanmedian(np.abs(cv), axis=0)
        j = int(np.nanargmin(md))
        P(f"| {key[0]} | {key[1]} | {len(g)} | {g.dev0.median():+.1f} | {(g.dev0.abs() > 20).mean() * 100:.0f} % | {TAUS[j]:+d} | {md[j]:.1f} | {md[np.searchsorted(TAUS, 0)]:.1f} |")
    for cl in ("rt", "e1"):
        P(f"\nmedian |dev(τ)| for class {cl} on the τ grid (ms: bps), both years pooled:")
        g = d[d.cls == cl]
        cv = C[g.index.values]
        md = np.nanmedian(np.abs(cv), axis=0)
        P("  " + " · ".join(f"{int(TAUS[k])}: {md[k]:.1f}" for k in range(0, len(TAUS), 6)))
    P("\n## 2. what the offset rides on (return exits, rt)\n")
    g = d[d.cls == "rt"]
    P("| era | n | median dev(0) | median age A - tb ms | median half-spread bps | median drift of the tape into tb (bps, + = against us) |")
    P("|---|---|---|---|---|---|")
    for e, gg in g.groupby("era"):
        P(f"| {e} | {len(gg)} | {gg.dev0.median():+.1f} | {gg.age.median():.0f} | {gg.half_spread_bps.median():.1f} | {gg.drift.median():+.1f} |")
    P("\nrt legs by the size of dev(0), what the tape did before tb:")
    P("| dev(0) bucket bps | n | share | median drift into tb | median half-spread | share of legs where the book top lies above every same-side print within ±1 s of tb |")
    P("|---|---|---|---|---|---|")
    bins = [(-1e9, 0), (0, 5), (5, 20), (20, 50), (50, 100), (100, 1e9)]
    for lo, hi in bins:
        gg = g[(g.dev0 > lo) & (g.dev0 <= hi)]
        if len(gg):
            P(f"| ({lo:g}, {hi:g}] | {len(gg)} | {len(gg) / len(g) * 100:.0f} % | {gg.drift.median():+.1f} | {gg.half_spread_bps.median():.1f} | {np.nanmean(gg.above.astype(float)) * 100:.0f} % |")
    c = g[["dev0", "drift", "half_spread_bps", "age"]].dropna()
    P(f"\nrt legs: Spearman rank correlation of dev(0) with drift {c.dev0.corr(c.drift, method='spearman'):+.2f}, with half-spread {c.dev0.corr(c.half_spread_bps, method='spearman'):+.2f}, with age {c.dev0.corr(c.age, method='spearman'):+.2f} (n {len(c)})")
    P("\n## 3. entry legs as the control (the same book, the same tape, the sell side)\n")
    for cl in ("e1", "e2", "trail", "stop"):
        gg = d[d.cls == cl]
        if len(gg):
            P(f"- {cl}: n {len(gg)}, median dev(0) {gg.dev0.median():+.1f} bps, share above 20 bps {(gg.dev0 > 20).mean() * 100:.0f} %, median half-spread {gg.half_spread_bps.median():.1f}")
    d.to_csv(out.replace(".md", ".csv"), index=False)
    open(out, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(*sys.argv[1:4])
