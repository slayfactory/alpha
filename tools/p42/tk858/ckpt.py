#!/usr/bin/env python3
"""TK-858 dissection, time-in-trade checkpoints (causal): state of each a / b trade at entry + T and at D + T (D = first trade ≥ lot-1 entry +1,5 %).
  python3 ckpt.py -> /data/p42-tk858/dis/ckpt.md
State at time x (only trades / bars ≤ x): open (no exit fill of lot 1 yet), against now % (last trade / e1 − 1), max against so far, minutes since the last
new max, share of time since D spent above the D price, taker-buy share of the last 5 min, touched L so far."""
import sys
import numpy as np
import pandas as pd
sys.path.insert(0, "/data/p42-tk858/code")
sys.path.insert(0, "/data/p42-tk816/code")
import lib858 as L  # noqa: E402
import tape as TP  # noqa: E402

d = pd.read_csv("/data/p42-tk858/dis/features.csv").set_index("i")
T = {tr.i: tr for tr in L.load()}
rows = []
for i, f in d[d.g.isin(["a", "b"])].iterrows():
    tr = T[i]
    t, p = tr.t, tr.p
    tD = int(f.tD)
    X1 = min(x[0] for x in tr.exits if x[3] == 0)  # first lot-1 exit (stop / rt / take)
    Tt, P, Q, BM = TP.Tape(tr.sym, keep=4).span(tr.entry_ms, tr.last_ms)
    for ref, base in (("E", tr.entry_ms), ("D", tD)):
        for m in (5, 10, 15, 20, 30, 45, 60, 90):
            x = base + m * 60000
            k = np.searchsorted(t, x, "right")
            if k == 0:
                continue
            open_ = x < X1
            seg = p[:k]
            mx = seg.max()
            kmx = int(np.argmax(seg))
            j0, j1 = np.searchsorted(Tt, x - 300000), np.searchsorted(Tt, x)
            v = Q[j0:j1] * P[j0:j1]
            kd = np.searchsorted(t, tD)
            sD = p[kd:k]
            rows.append(dict(g=f.g, i=i, ref=ref, m=m, open=open_, now=(seg[-1] / tr.e1 - 1) * 100, mx=(mx / tr.e1 - 1) * 100,
                             since_hi=(x - t[kmx]) / 60000, above_D=float((sD >= tr.e1 * 1.015).mean()) if len(sD) else np.nan,
                             buy5=float(v[~BM[j0:j1]].sum() / v.sum()) if v.sum() > 0 else np.nan, touched=bool((seg <= tr.L).any())))
c = pd.DataFrame(rows)
out = ["| checkpoint | a open n / 18 | b open n / 42 | a: now ≥ 1,5 % n | b: now ≥ 1,5 % n | a: new high in last 5 min n | b: new high in last 5 min n | a: now ≥ 1,5 % AND new high ≤ 5 min | b: same | a med above-D share | b med above-D share | a med buy5 | b med buy5 |",
       "|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
for (ref, m), g in c.groupby(["ref", "m"]):
    a, b = g[(g.g == "a") & g.open], g[(g.g == "b") & g.open]
    q = lambda z, cond: int(cond(z).sum())  # noqa: E731
    out.append(f"| {ref}+{m} min | {len(a)} | {len(b)} | {q(a, lambda z: z.now >= 1.5)} | {q(b, lambda z: z.now >= 1.5)} | {q(a, lambda z: z.since_hi <= 5)} | {q(b, lambda z: z.since_hi <= 5)} | "
               f"{q(a, lambda z: (z.now >= 1.5) & (z.since_hi <= 5))} | {q(b, lambda z: (z.now >= 1.5) & (z.since_hi <= 5))} | {a.above_D.median():.2f} | {b.above_D.median():.2f} | {a.buy5.median():.2f} | {b.buy5.median():.2f} |")
c.to_csv("/data/p42-tk858/dis/ckpt.csv", index=False)
open("/data/p42-tk858/dis/ckpt.md", "w").write("\n".join(out) + "\n")
print("\n".join(out))
