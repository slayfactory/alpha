#!/usr/bin/env python3
"""TK-882 part B (static, causes): is «first trade of the coin» a proxy for new listings / quiet coins / the hot hour / one coin?

  python3 static_b.py /data/tk878/batch        (srv; venv python with numpy / pandas)
"""
import sys

import numpy as np
import pandas as pd

import os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib882 as L  # noqa: E402

pd.set_option("display.width", 250)
pd.set_option("display.max_columns", 40)
out = {}
for nm, cell in (("K0", "c0"), ("K5", "c5")):
    main, warm = L.cell_rows(cell)
    L.add_flags(main, warm)
    L.ctx_cols(main)
    d = pd.DataFrame(main)
    d["usd"] = d.pnl
    d["stop"] = d.kind == "stop"
    out[nm] = d
    print(f"\n# {nm}: {len(d)} trades, Σ {d.usd.sum():+.1f}; warm-up trades {len(warm)}; coins {d.sym.nunique()}")

    def g(x):
        a = x[x.usd > 0]
        return pd.Series(dict(n=len(x), usd=x.usd.sum(), per=x.usd.mean(), stops=int(x.stop.sum()), stop_usd=x[x.stop].usd.sum(), win_n=len(a), win_avg=a.usd.mean(),
                              A1=x[x.half == "A1"].usd.sum(), A2=x[x.half == "A2"].usd.sum(), F=x[x.half == "F"].usd.sum(), nA1=int((x.half == "A1").sum()), nA2=int((x.half == "A2").sum())))

    for fl in ("first_0101", "first_inf", "first_30"):
        print(f"\n## {fl}\n")
        print(d.groupby(fl).apply(g, include_groups=False).round(2).to_string())
    d["age_c"] = np.where(d.f0 > 0, np.where(d.age_d < 30, "new<30d", "old>=30d"), "grid-start(>=%dd)" % 14)
    d["nc_t"] = pd.qcut(d.nc24, 3, labels=["nc low", "nc mid", "nc high"])
    d["na_t"] = pd.qcut(d.natr30, 3, labels=["natr low", "natr mid", "natr high"])
    d["h3c"] = np.where(d.h3 == 1, "hot hour", "normal")
    d["gapb"] = pd.cut(d.gap_d, [-1, 1, 7, 30, 1e9], labels=["<1d", "1-7d", "7-30d", ">30d"])
    d["prior"] = np.where(d.prior_usd.isna(), "none", np.where(d.stop & False, "x", np.where(d.prior_usd > 0, "prior win", "prior loss")))
    for fl in ("first_inf", "first_30"):
        print(f"\n## {fl}: composition (share of first vs repeat) and $/trade by stratum\n")
        for col in ("age_c", "nc_t", "na_t", "h3c", "gapb", "prior"):
            t = d.groupby([col, fl], observed=True).usd.agg(["count", "sum", "mean"]).round(2).unstack(fl)
            print(f"-- {col}\n{t.to_string()}\n")
    # coin concentration of repeat trades (first_inf)
    rp = d[~d.first_inf].groupby("sym").usd.agg(["count", "sum"]).sort_values("sum", ascending=False)
    print("## repeat coins (first_inf=False): n coins", len(rp), "top5:", rp.head(5).round(1).to_dict("index"), "Σ without top coin", round(rp["sum"].sum() - rp["sum"].iloc[0], 1), "Σ without top 5", round(rp["sum"].sum() - rp["sum"].head(5).sum(), 1))
    # per-month
    d["mon"] = pd.to_datetime(d.ent, unit="ms").dt.strftime("%Y-%m")
    print(d.groupby(["mon", "first_inf"]).usd.agg(["count", "sum"]).round(1).unstack("first_inf").to_string())
    # repeat-order: n-th trade of the coin
    d = d.sort_values("ent")
    d["nth"] = d.groupby("sym").cumcount() + 1
    print(d.groupby(pd.cut(d.nth, [0, 1, 2, 4, 8, 100])).usd.agg(["count", "sum", "mean"]).round(2).to_string())
