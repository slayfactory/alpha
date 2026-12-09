#!/usr/bin/env python3
"""Critic TK-975 (fable2): top days, clustering, drawdown of the full-deposit one-position model. python3 crit_x.py <out_dir> <src>"""
import datetime as dt, sys
import numpy as np
sys.path.insert(0, "/data/tk-975/crit3/code")
import crit_an as A

out, src = sys.argv[1], sys.argv[2]
X, S = A.load_mine(out, src)
t0 = (X[:, 2] * 60_000).astype(np.int64)
t1 = (X[:, 3] * 60_000).astype(np.int64)
if src == "m42":
    periods = {"2025": (A.ms_of(2025, 1, 1), A.ms_of(2025, 12, 13)), "2026": (A.ms_of(2025, 12, 13), A.ms_of(2026, 12, 1))}
else:
    periods = {"2024": (A.ms_of(2024, 1, 1), A.ms_of(2024, 12, 12))}
for pn, (a, b) in periods.items():
    for var in (0, 2):
        q = (X[:, 0] == var) & (t0 >= a) & (t0 < b)
        nt = A.net(X[q, 4], X[q, 5])
        d, s, e0, e1, k = X[q, 1], S[q], t0[q], t1[q], X[q, 4].astype(int)
        day = e0 // A.DAY
        ud, inv = np.unique(day, return_inverse=True)
        ds, dc = np.bincount(inv, weights=nt), np.bincount(inv)
        o = np.argsort(-ds)
        print(f"\n== {pn} var {var}: n {len(nt)} mean {nt.mean():+.1f}")
        print("top 10 days: " + " · ".join(
            f"{dt.date(1970,1,1)+dt.timedelta(days=int(ud[i]))} n{dc[i]} L{int(((inv==i)&(d==1)).sum())}/S{int(((inv==i)&(d==-1)).sum())} Σ{ds[i]:+.0f}" for i in o[:10]))
        print("worst 5 days: " + " · ".join(f"{dt.date(1970,1,1)+dt.timedelta(days=int(ud[i]))} n{dc[i]} Σ{ds[i]:+.0f}" for i in o[-5:]))
        # clusters: trades of other coins entered within +-30 min
        srt = np.argsort(e0)
        es = e0[srt]
        lo = np.searchsorted(es, e0 - 1_800_000, "left")
        hi = np.searchsorted(es, e0 + 1_800_000, "right")
        nb = hi - lo - 1
        for lab, m in (("alone (no other trade within 30 min)", nb == 0), ("1-2 others", (nb >= 1) & (nb <= 2)), ("3+ others", nb >= 3)):
            if m.sum() > 4:
                lo_, hi_ = A.boot(day[m], nt[m])
                print(f"  {lab}: n {int(m.sum())} net {nt[m].mean():+.1f} [{lo_:+.1f}; {hi_:+.1f}] takes {int((k[m]==1).sum())} stops {int((k[m]==2).sum())}")
        # first trade of a cluster vs later ones (what a one-position account gets)
        first = (e0 - np.r_[-1e18, es[:-1]][np.argsort(srt)]) > 1_800_000
        print(f"  first of a cluster (no trade in the 30 min before): n {int(first.sum())} net {nt[first].mean():+.1f}; later in a cluster: n {int((~first).sum())} net {nt[~first].mean():+.1f}")
        # hour of day
        hr = (e0 // 3_600_000) % 24
        print("  by UTC 6-h block: " + " · ".join(f"{h0:02d}-{h0+6:02d} n{int(((hr>=h0)&(hr<h0+6)).sum())} {nt[(hr>=h0)&(hr<h0+6)].mean():+.1f}" for h0 in (0, 6, 12, 18)))
        # one position, full deposit, compounding (random tie-break), drawdown
        rng = np.random.default_rng(3)
        res = []
        for _ in range(200):
            order = np.lexsort((rng.random(len(e0)), e0))
            eq, free, peak, mdd, path = 1.0, -1, 1.0, 0.0, []
            for i in order:
                if e0[i] >= free:
                    eq *= 1 + nt[i] / 1e4
                    free = e1[i] + 60_000
                    peak = max(peak, eq)
                    mdd = max(mdd, 1 - eq / peak)
            res.append((eq, mdd))
        res = np.array(res)
        print(f"  one position, full deposit: equity x{np.median(res[:,0]):.3f} (5-95 %: {np.quantile(res[:,0],.05):.3f}-{np.quantile(res[:,0],.95):.3f}), max drawdown median {100*np.median(res[:,1]):.1f} % (worst {100*res[:,1].max():.1f} %)")
        # equity under the CI edges of the mean: shift every trade by a constant
        for sh in (-3.5, -7.0):
            order = np.lexsort((e1, e0)); eq, free = 1.0, -1
            for i in order:
                if e0[i] >= free:
                    eq *= 1 + (nt[i] + sh) / 1e4; free = e1[i] + 60_000
            print(f"  same with every trade {sh:+.1f} bps: x{eq:.3f}")
        # half-year means
        qs = np.quantile(e0, [0, .5, 1])
        # month-block bootstrap of the mean (months as blocks)
        mo = np.array([A.mon(t) for t in e0]); um = sorted(set(mo))
        sm = np.array([nt[mo == m].sum() for m in um]); cm = np.array([(mo == m).sum() for m in um])
        kk = np.random.default_rng(9).integers(0, len(um), (4000, len(um)))
        bm = sm[kk].sum(1) / cm[kk].sum(1)
        print(f"  month-block bootstrap of the mean: [{np.quantile(bm,.025):+.1f}; {np.quantile(bm,.975):+.1f}], P(mean<=0) {(bm<=0).mean():.3f}")
