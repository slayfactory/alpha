#!/usr/bin/env python3
"""TK-882 part A (static): tables of the touch study from static_touch.py output.

  python3 static_a.py <touch.csv>        (srv; venv python with pandas)

Classes: stop = kind stop; win = non-stop with usd > 0; loss = non-stop with usd <= 0. T-set U_T = trades still open at T whose level was not touched by T (touch_min NaN or > T).
$ estimate of a timer at T = k x (entry - mark_T) / entry in %, k = 14.6 $ per 1 % (model: the mean stop loss / the 2.5 % nominal stop; engine cells replace it).
"""
import sys

import numpy as np
import pandas as pd

d = pd.read_csv(sys.argv[1])
d["cls"] = np.where(d.kind == "stop", "stop", np.where(d.usd > 0, "win", "loss"))
d["dur"] = (d.ext - d.ent) / 60000
d["touched"] = d.touch_min.notna()
K = 14.6
print(f"rows {len(d)}, Σ {d.usd.sum():+.1f}, stops {int((d.cls == 'stop').sum())} Σ {d[d.cls == 'stop'].usd.sum():+.1f}, mean stop {d[d.cls == 'stop'].usd.mean():+.2f}")
print("\n## touch by class (touch_min among touched; min)\n")
q = d.groupby("cls").apply(lambda g: pd.Series(dict(n=len(g), touched=int(g.touched.sum()), untouched=int((~g.touched).sum()), usd=round(g.usd.sum(), 1), p50=g.touch_min.quantile(.5), p75=g.touch_min.quantile(.75),
                                                     p90=g.touch_min.quantile(.9), p95=g.touch_min.quantile(.95), p99=g.touch_min.quantile(.99), mx=g.touch_min.max(), dur_p50=g.dur.median(), dur_p90=g.dur.quantile(.9))), include_groups=False)
print(q.round(2).to_string())
print("\n## duration of untouched trades by class (min): p10 / p50 / p90\n")
print(d[~d.touched].groupby("cls").dur.describe(percentiles=[.1, .5, .9]).round(1).to_string())
print("\n## the untouched non-stops\n")
u = d[(~d.touched) & (d.cls != "stop")].sort_values("ent")
print(u[["sym", "day", "kind", "usd", "dur", "half"]].round(2).to_string(index=False))
print(f"n {len(u)}, Σ {u.usd.sum():+.1f}, by kind: {u.kind.value_counts().to_dict()}")
print("\n## timer sets U_T (open at T, level not touched by T)\n")
rows = []
for T in (2, 5, 10, 20):
    o = d[(d.dur > T) & ((~d.touched) | (d.touch_min > T))].copy()
    o["ret"] = (o.entry_px - o[f"px{T}"]) / o.entry_px * 100
    o["est"] = K * o.ret
    for c in ("stop", "win", "loss"):
        g = o[o.cls == c]
        late = g[g.touched]
        rows.append(dict(T=T, cls=c, n=len(g), never_touched=int((~g.touched).sum()), touched_later=len(late), final_usd=round(g.usd.sum(), 1), mark_ret_mean=round(g.ret.mean(), 3) if len(g) else np.nan,
                         est_usd_at_T=round(g.est.sum(), 1), delta=round(g.est.sum() - g.usd.sum(), 1)))
    tot = o
    rows.append(dict(T=T, cls="ALL", n=len(tot), never_touched=int((~tot.touched).sum()), touched_later=int(tot.touched.sum()), final_usd=round(tot.usd.sum(), 1), mark_ret_mean=round(tot.ret.mean(), 3),
                     est_usd_at_T=round(tot.est.sum(), 1), delta=round(tot.est.sum() - tot.usd.sum(), 1)))
print(pd.DataFrame(rows).to_string(index=False))
print("\n## stops: open at T and not yet touched: how many of the 35 stops are still alive at T\n")
s = d[d.cls == "stop"]
print({T: int((s.dur > T).sum()) for T in (2, 5, 10, 20)}, "stop duration min p10/p50/p90:", s.dur.quantile([.1, .5, .9]).round(1).tolist())
print("\n## halves: stops / winners untouched-at-T per half\n")
for T in (2, 5, 10, 20):
    o = d[(d.dur > T) & ((~d.touched) | (d.touch_min > T))]
    print(T, o.groupby(["half", "cls"]).usd.agg(["count", "sum"]).round(1).to_dict("index"))
