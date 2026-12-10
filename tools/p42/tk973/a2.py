#!/usr/bin/env python3
"""TK-973 v2 readout of pool.csv: per universe × definition (both directions): reference cell T30/S50/H60 and cross-era picks (F8, F10).
  python3 a2.py <pool.csv>"""
import sys

import pandas as pd

g = pd.read_csv(sys.argv[1])
g = g[g.dir == "B"]
pd.set_option("display.width", 260)
pd.set_option("display.max_rows", 500)
K = ["uni", "def", "T", "S", "H"]
TIERS = ["vip0", "vip0bnb", "vip1", "vip2", "vip3", "vip4", "vip5", "vip6", "vip7", "vip8", "vip9", "vip9bnb", "reb05", "reb10"]


def need(r):
    """first tier (cheapest-first order = VIP 0 upward) with net > 0 and ≥ 2/3 months positive."""
    for t in TIERS:
        if r[f"{t}_bps"] > 0 and r[f"{t}_mpos"] >= 2 * r["months"] / 3:
            return t
    return "-"


C = ["n", "gross_mean", "plc_exc_mean", "plc_exc_lo", "plc_exc_hi", "be_taker_m2", "be_taker_m0", "vip0_mpos", "months", "need"]
for v in ("E5", "RT0", "RT10", "FADE", "bar"):
    x = g[(g.variant == v) & (g["T"] == 30) & (g.S == 50) & (g.H == 60)].copy()
    x["need"] = x.apply(need, axis=1)
    print(f"== {v} T30 S50 H60")
    print(x[["uni", "def"] + [c for c in C if c in x]].round(2).to_string(index=False))
print("== F8: pick the best vip0 cell on one era, read once on the other (bar era corrected by calbar − E5, F10)")
b = g[g.variant == "bar"].set_index(K)
c = g[g.variant == "calbar"].set_index(K)
e = g[g.variant == "E5"].set_index(K)
rows = []
for (u, d), grp in g[g.variant == "bar"].groupby(["uni", "def"]):
    kb = grp.loc[grp.vip0_bps.idxmax()]
    key = (u, d, kb["T"], kb.S, kb.H)
    ge = e.loc[key] if key in e.index else None
    ke = g[(g.variant == "E5") & (g.uni == u) & (g["def"] == d)]
    if ke.empty or ge is None:
        continue
    ke = ke.loc[ke.vip0_bps.idxmax()]
    k2 = (u, d, ke["T"], ke.S, ke.H)
    corr = b.loc[k2].gross_mean - (c.loc[k2].gross_mean - e.loc[k2].gross_mean) if k2 in b.index and k2 in c.index else float("nan")
    rows.append([u, d, f"{kb['T']}/{kb.S}/{kb.H}", kb.gross_mean, ge.gross_mean, ge.n, need(ge),
                 f"{ke['T']}/{ke.S}/{ke.H}", ke.gross_mean, corr, b.loc[k2].n if k2 in b.index else 0])
print(pd.DataFrame(rows, columns=["uni", "def", "bar pick", "bar gross", "→ E5 gross", "E5 n", "E5 need", "E5 pick", "E5 gross",
                                  "→ bar gross corr", "bar n"]).round(2).to_string(index=False))
