#!/usr/bin/env python3
"""TK-869 follow-up checks on the pickles of tk869_an.py (read-only on features): big-step x holey setups, non-breakers vs breakers, the finest-step plateau, hypotheses statics.
  python tk869_an2.py <resdir>
"""
import sys

import numpy as np
import pandas as pd
from scipy.stats import mannwhitneyu

R = sys.argv[1]
S = pd.read_pickle(f"{R}/S.pkl")
tr = pd.read_pickle(f"{R}/tr.pkl")
RNG = np.random.default_rng(870)
out = []


def boot(df, a, b, val, n=3000):
    d = df.assign(a=a, b=b)
    days = d["day"].unique()
    g = {k: v for k, v in d.groupby("day")}
    sa = np.array([[v[val][v.a].sum(), v.a.sum(), v[val][v.b].sum(), v.b.sum()] for v in (g[k] for k in days)])
    o = []
    for _ in range(n):
        s = sa[RNG.integers(0, len(days), len(days))].sum(0)
        if s[1] > 0 and s[3] > 0:
            o.append(s[0] / s[1] - s[2] / s[3])
    return np.percentile(o, [2.5, 97.5])


# (1) big step (tertile T3 of setups) x holey: hole T3 vs hole T1/T2
st = S[S.st == "T3"].copy()
st["holeT3"] = st.ht == "T3"
rows = []
for sc, d in (("all", st), ("A1", st[st.period == "A1"]), ("A2", st[st.period == "A2"]), ("NATR<=3", st[st.hi_nat == "<=3"]), ("NATR>3", st[st.hi_nat == ">3"]),
              ("A1 NATR<=3", st[(st.period == "A1") & (st.hi_nat == "<=3")]), ("A1 NATR>3", st[(st.period == "A1") & (st.hi_nat == ">3")]),
              ("A2 NATR<=3", st[(st.period == "A2") & (st.hi_nat == "<=3")]), ("A2 NATR>3", st[(st.period == "A2") & (st.hi_nat == ">3")])):
    d = d.dropna(subset=["b_tk60", "ht"])
    a, b = d[d.holeT3], d[~d.holeT3]
    for oc in ("b_tk60", "b_thr60"):
        lo, hi = boot(d, d.holeT3, ~d.holeT3, oc) if len(a) >= 8 and len(b) >= 8 else (np.nan, np.nan)
        rows.append({"scope": sc, "outcome": oc, "n_holey": len(a), "holey": a[oc].mean() * 100, "n_rest": len(b), "rest": b[oc].mean() * 100, "delta": (a[oc].mean() - b[oc].mean()) * 100, "lo": lo * 100, "hi": hi * 100})
pd.DataFrame(rows).to_csv(f"{R}/bigstep_holey.csv", index=False)

# (2) non-breakers vs breakers among the big-step setups (>= 2.8 bps)
big = S[S.step_pct * 100 >= 2.8].dropna(subset=["b_tk60"])
rows = []
for c in ("natr30", "nc24", "n60", "qv24", "h5_any_24", "h5_empty_24", "h_gapp_24", "step_natr", "dist_ticks", "step_pct"):
    a, b = big[big.b_tk60 == 1][c].dropna(), big[big.b_tk60 == 0][c].dropna()
    p = mannwhitneyu(a, b).pvalue if len(a) > 3 and len(b) > 3 else np.nan
    rows.append({"feature": c, "n_break": len(a), "med_break": a.median(), "n_no": len(b), "med_no": b.median(), "mwu_p": p})
pd.DataFrame(rows).to_csv(f"{R}/bigstep_break_vs_no.csv", index=False)

# (3) the finest-step plateau: skip step < c (bps)
rows = []
for c in (0.2, 0.3, 0.42, 0.55, 0.7, 0.85, 1.0, 1.2):
    x = tr[tr.step_bps < c]
    r = {"cut_bps": c, "n": len(x), "sum": x.usd.sum(), "A1_n": int((x.period == "A1").sum()), "A1": x[x.period == "A1"].usd.sum(), "A2_n": int((x.period == "A2").sum()), "A2": x[x.period == "A2"].usd.sum(),
         "F": x[x.period == "F"].usd.sum(), "stops": int((x.kind3 == "stop").sum()), "stops_sum": x[x.kind3 == "stop"].usd.sum(), "wins": int((x.kind3 == "win").sum()), "wins_sum": x[x.kind3 == "win"].usd.sum(),
         "wo_best": x.usd.sum() - (x.usd.max() if len(x) else 0)}
    for hn in ("<=3", ">3"):
        y = x[x.hi_nat == hn]
        r[f"nat{hn}_n"], r[f"nat{hn}"] = len(y), y.usd.sum()
        for p in ("A1", "A2"):
            r[f"nat{hn}_{p}"] = y[y.period == p].usd.sum()
    rows.append(r)
pd.DataFrame(rows).to_csv(f"{R}/finest_plateau.csv", index=False)

# (4) holey-tertile of the TRADES with big step: P&L (T3 step x hole T3) vs other T3
t3 = tr[tr.st == "T3"].dropna(subset=["ht"])
t3 = t3.assign(h3=t3.ht == "T3")
rows = []
for sc, d in (("all", t3), ("A1", t3[t3.period == "A1"]), ("A2", t3[t3.period == "A2"])):
    a, b = d[d.h3], d[~d.h3]
    lo, hi = boot(d, d.h3, ~d.h3, "usd") if len(a) >= 8 and len(b) >= 8 else (np.nan, np.nan)
    rows.append({"scope": sc, "n_hole": len(a), "sum_hole": a.usd.sum(), "mean_hole": a.usd.mean(), "n_rest": len(b), "sum_rest": b.usd.sum(), "mean_rest": b.usd.mean(), "delta": a.usd.mean() - b.usd.mean(), "lo": lo, "hi": hi})
pd.DataFrame(rows).to_csv(f"{R}/bigstep_holey_pnl.csv", index=False)
print("ok")
