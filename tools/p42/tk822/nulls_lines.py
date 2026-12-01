#!/usr/bin/env python3
"""TK-822 T6: every null entry file as one line (table nulls_entries of nulls_eval.py) - sum $, Sharpe, drawdown, days between highs,
wins and losses separately, stops; N1 by shift, N2 by draw number (range), N3. Writes table nulls_lines. Position 1 500 $."""
import os
import sqlite3
import sys

import pandas as pd

sys.path.insert(0, os.path.dirname(__file__))
import lib822 as L

SHIFTS = [-60, -30, -15, 15, 30, 60]
con = sqlite3.connect("/data/p42-tk822/tk822.sqlite")
e = pd.read_sql("select * from nulls_entries", con)
rows = []
for (null, slot, p), g in e.groupby(["null", "slot", "period"]):
    lo, hi = L.PERIODS[p]
    x = g[g.traded == 1]
    d = L.daily_series(pd.to_datetime(x.exit_abs, unit="ms").dt.date, x.usd, lo, hi)
    m = L.metrics(d, x.usd.values)
    st = x[x.kind == "stop"]
    rows.append({"null": null, "slot": int(slot), "shift_min": SHIFTS[int(slot)] if null == "n1" else None, "period": p, "entries": len(g), "trades": len(x),
                 "sum_usd": m["sum_usd"], "sharpe": m["sharpe_day"], "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"], "rehigh_longest_d": m["rehigh_longest_d"],
                 "win_n": m["win_n"], "win_avg": m["win_avg"], "loss_n": m["loss_n"], "loss_avg": m["loss_avg"], "stop_n": len(st), "stop_usd": float(st.usd.sum()),
                 "nostop_loss_avg": float(x.usd[(x.usd <= 0) & (x.kind != "stop")].mean()) if ((x.usd <= 0) & (x.kind != "stop")).any() else 0.0})
df = pd.DataFrame(rows)
df.to_sql("nulls_lines", con, if_exists="replace", index=False)
con.commit()
pd.set_option("display.width", 250)
pd.set_option("display.max_columns", 40)
print(df[df.null != "n2"].round(2).to_string(index=False))
n2 = df[df.null == "n2"]
print(n2.groupby("period")[["sum_usd", "sharpe", "mdd_usd", "trades", "stop_n", "stop_usd"]].agg(["min", "median", "max"]).round(2).to_string())
