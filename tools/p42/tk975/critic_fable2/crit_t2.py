import glob, sys, datetime as dt
import numpy as np
sys.path.insert(0, "/data/tk-975/crit3/code")
import crit_an as A
j = 35
K = {k: [] for k in ("li", "d", "t0", "m60", "rank", "te", "kind", "g", "off")}; SY = []
for f in sorted(glob.glob("/data/tk-975/v2b/ev/*.npz")):
    a = np.load(f)
    if "li" not in a.files: continue
    for k in K: K[k].append(a[k])
    SY += [str(a["sym"])] * len(a["li"])
K = {k: np.concatenate(v) for k, v in K.items()}; SY = np.array(SY)
q = (K["li"] == 1) & (K["rank"] <= 100) & (K["kind"][:, j] >= 1)
e0 = K["te"][q].astype(np.int64); e1 = e0 + K["off"][q, j].astype(np.int64); k = K["kind"][q, j].astype(int); g = K["g"][q, j].astype(float); d = K["d"][q]
nt = A.net(k, g); day = e0 // A.DAY
srt = np.argsort(e0); es = e0[srt]
nb = np.searchsorted(es, e0 + 1_800_000, "right") - np.searchsorted(es, e0 - 1_800_000, "left") - 1
prev = np.searchsorted(es, e0, "left") - np.searchsorted(es, e0 - 1_800_000, "left")
for lab, m in (("alone +-30 min", nb == 0), ("1-2 others", (nb >= 1) & (nb <= 2)), ("3+ others", nb >= 3), ("no trade in the 30 min before (causal)", prev == 0), ("1+ trade in the 30 min before (causal)", prev >= 1), ("2+ before (causal)", prev >= 2)):
    lo, hi = A.boot(day[m], nt[m])
    print(f"TICK {lab}: n {int(m.sum())} net {nt[m].mean():+.1f} [{lo:+.1f}; {hi:+.1f}] takes {int((k[m]==1).sum())} stops {int((k[m]==2).sum())} L {int((d[m]==1).sum())} S {int((d[m]==-1).sum())}")
ud, inv = np.unique(day, return_inverse=True); ds = np.bincount(inv, weights=nt); dc = np.bincount(inv); o = np.argsort(-ds)
print("top 10 days: " + " · ".join(f"{dt.date(1970,1,1)+dt.timedelta(days=int(ud[i]))} n{dc[i]} L{int(((inv==i)&(d==1)).sum())}/S{int(((inv==i)&(d==-1)).sum())} Σ{ds[i]:+.0f}" for i in o[:10]))
order = np.lexsort((e1, e0)); eq, free, peak, mdd = 1.0, -1, 1.0, 0.0
for i in order:
    if e0[i] >= free:
        eq *= 1 + nt[i] / 1e4; free = e1[i]; peak = max(peak, eq); mdd = max(mdd, 1 - eq / peak)
print(f"one position full deposit: x{eq:.3f}, max drawdown {100*mdd:.1f} %")
for sh in (-3.5, -7.0):
    eq, free = 1.0, -1
    for i in order:
        if e0[i] >= free:
            eq *= 1 + (nt[i] + sh) / 1e4; free = e1[i]
    print(f"  every trade {sh:+.1f} bps: x{eq:.3f}")
mo = np.array([A.mon(t) for t in e0]); um = sorted(set(mo))
sm = np.array([nt[mo == m].sum() for m in um]); cm = np.array([(mo == m).sum() for m in um])
kk = np.random.default_rng(9).integers(0, len(um), (4000, len(um))); bm = sm[kk].sum(1) / cm[kk].sum(1)
print(f"month-block bootstrap: [{np.quantile(bm,.025):+.1f}; {np.quantile(bm,.975):+.1f}] P(<=0) {(bm<=0).mean():.3f}")
print("exit kinds: takes", int((k==1).sum()), "mean", round(float(nt[k==1].mean()),1), "| stops", int((k==2).sum()), round(float(nt[k==2].mean()),1), "| time", int((k==3).sum()), round(float(nt[k==3].mean()),1), "time>0", int(((k==3)&(nt>0)).sum()), "sd of trade net", round(float(nt.std()),1))
