#!/usr/bin/env python3
"""TK-973 v2 per-coin readout (E5, both directions, T30/S50/H60): gross, placebo excess + day-bootstrap CI, break-even taker, tick in bps.
  python3 a3.py <grid dir> <npz dir> <defs comma>"""
import glob
import os
import sys

import numpy as np
import pandas as pd

pd.set_option("display.width", 250)
pd.set_option("display.max_rows", 500)
rows = []
for f in sorted(glob.glob(f"{sys.argv[1]}/*.csv")):
    sym = os.path.basename(f)[:-4]
    if os.path.getsize(f) == 0:
        continue
    g = pd.read_csv(f)
    g = g[(g.dir == "B") & (g.variant == "E5") & (g["T"] == 30) & (g.S == 50) & (g.H == 60)]
    if g.empty:
        continue
    z = np.load(f"{sys.argv[2]}/{sym}.npz")
    tk = z["ev_tick"][z["ev_era"] == 1] / np.maximum(z["ev_e5"][z["ev_era"] == 1], 1) * 1e4
    tb = float(np.median(tk)) if len(tk) else np.nan
    for _, r in g[g["def"].isin(sys.argv[3].split(","))].iterrows():
        rows.append([sym, r["def"], r.n, tb, r.gross_mean, r.plc_exc_mean, r.plc_exc_lo, r.plc_exc_hi, r.be_taker_m2, r.be_taker_m0,
                     r.vip0_mpos, r.vip9_mpos, r.months])
d = pd.DataFrame(rows, columns=["sym", "def", "n", "tick_bps", "gross", "exc", "exc_lo", "exc_hi", "be_t_m2", "be_t_m0", "vip0_mpos",
                                "vip9_mpos", "months"])
for dn, x in d.groupby("def"):
    x = x[x.n >= 20].sort_values("exc_lo", ascending=False)
    print(f"== {dn}: coins {len(x)}, exc_lo > 0: {(x.exc_lo > 0).sum()}, gross > 0: {(x.gross > 0).sum()}, be_t_m2 > 1.7: {(x.be_t_m2 > 1.7).sum()}")
    print(x.head(12).round(2).to_string(index=False))
print("== tick size vs placebo gross (all defs pooled, per coin): corr tick_bps ~ (gross − exc)")
y = d.groupby("sym").agg(tick=("tick_bps", "first"), plc=("gross", "mean"), exc=("exc", "mean"))
y["plc"] = y.plc - y.exc
print(y[["tick", "plc"]].corr().round(2).to_string(), "\n", y.sort_values("tick").round(2).iloc[::12].to_string())
