import sys
import numpy as np
sys.path.insert(0, "/data/tk-975/crit3/code")
import crit_an as A
X1, S1 = A.load_mine("/data/tk-975/crit3/out", "m42"); X2, S2 = A.load_mine("/data/tk-975/crit3/out24", "k24")
X = np.concatenate([X2, X1]); S = np.concatenate([S2, S1])
t0 = (X[:, 2] * 60_000).astype(np.int64)
ok = t0 < A.ms_of(2026, 12, 1)
for var, nm in ((0, "D1 fill model"), (1, "harsh fills"), (2, "next-minute-open entry + harsh fills")):
    q = ok & (X[:, 0] == var)
    print(A.line(f"POOLED 2024-2026 bars, {nm}", *A.cols(X[q])), end="")
    for dd, dn in ((1, "longs"), (-1, "shorts")):
        print("  " + A.line(dn, *A.cols(X[q & (X[:, 1] == dd)])), end="")
    nt = A.net(X[q, 4], X[q, 5]); e0 = t0[q]; day = e0 // A.DAY
    srt = np.argsort(e0); es = e0[srt]
    nb = np.searchsorted(es, e0 + 1_800_000, "right") - np.searchsorted(es, e0 - 1_800_000, "left") - 1
    for lab, m in (("alone +-30 min", nb == 0), ("with others", nb >= 1)):
        lo, hi = A.boot(day[m], nt[m]); print(f"  {lab}: n {int(m.sum())} net {nt[m].mean():+.1f} [{lo:+.1f}; {hi:+.1f}]")
    yr = np.array([A.mon(t)[:4] for t in e0]); yr[(e0 >= A.ms_of(2025, 12, 13)) & (yr == "2025")] = "2026"
    keep = np.ones(len(nt), bool)
    for y in ("2024", "2025", "2026"):
        m = yr == y; ud, inv = np.unique(day[m], return_inverse=True); ds = np.bincount(inv, weights=nt[m]); top = ud[np.argsort(-ds)[:10]]
        keep &= ~(m & np.isin(day, top))
    lo, hi = A.boot(day[keep], nt[keep]); print(f"  w/o the 10 best days of every year: n {int(keep.sum())} net {nt[keep].mean():+.1f} [{lo:+.1f}; {hi:+.1f}]")
    o = np.argsort(-nt); k5 = int(0.05 * len(nt)); print(f"  w/o top 5 % trades: {nt[o[k5:]].mean():+.1f}; sd per trade {nt.std():.0f}; t (day blocks) see CI")
    hy = [(A.ms_of(y, m, 1), A.ms_of(y + (m == 7), 1 if m == 7 else 7, 1)) for y in (2024, 2025, 2026) for m in (1, 7)]
    print("  half-years: " + " · ".join(f"{A.mon(a)} n{int(((e0>=a)&(e0<b)).sum())} {nt[(e0>=a)&(e0<b)].mean():+.1f}" for a, b in hy))
    qq = np.quantile(X[q, 6], [.25, .5, .75])
    print("  quarters by calendar: " + " · ".join(f"{y}Q{k+1} {nt[(e0>=A.ms_of(y,3*k+1,1))&(e0<(A.ms_of(y,3*k+4,1) if k<3 else A.ms_of(y+1,1,1)))].mean():+.0f}" for y in (2024, 2025, 2026) for k in range(4) if ((e0>=A.ms_of(y,3*k+1,1))&(e0<(A.ms_of(y,3*k+4,1) if k<3 else A.ms_of(y+1,1,1)))).sum() > 10))
