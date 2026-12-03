#!/usr/bin/env python3
"""TK-846 extra descriptive tables of the card (PS-1144 item 4/5): picks per day by month for (a'), engine trades by month, costs per trade (gross, fees, funding; position 1 500 $ = net x 3), the gap cap simulation vs engine.
  python3 causes_extra.py -> prints compact tables, stage3_extra.json (srv /data/p42-tk846/)"""
import json, sys
sys.argv = [sys.argv[0], "/data/p42-tk846/engine"]
sys.path.insert(0, "/data/p42-tk846/code")
import numpy as np, pandas as pd
import report as R

M = R.M
dec = np.load("/data/p42-tk846/decisions.npz")
out = {}
test = M.month.isin(["2026-04", "2026-05", "2026-06", "2026-07", "2026-08", "2026-09", "2026-10", "2026-11"]).values
rows = []
for mon, g in M[test].groupby("month"):
    ix = g.row.values
    days = g.day.nunique()
    pk = int(dec["pick_a100"][ix].sum())
    pk5 = int(dec["pick_a5"][ix].sum())
    rows.append({"month": mon, "cand": int(len(ix)), "days": int(days), "picks_a100": pk, "per_day": round(pk / days, 1), "picks_K5": pk5, "per_day_K5": round(pk5 / days, 1), "share": round(pk / len(ix), 3)})
out["picks_by_month"] = rows
print(pd.DataFrame(rows).to_string(index=False))
cells = {k: R.load_cell(k) for k in ("r2_x2", "b_x2", "a_x2", "a5_x2")}
cs = []
for k, t in cells.items():
    n = len(t)
    cs.append({"cell": k, "n": n, "gross_per_trade": round(3 * t.gross.mean(), 3), "fees_per_trade": round(3 * t.fees.mean(), 3), "funding_per_trade": round(3 * t.funding.mean(), 3), "net_per_trade": round(t.usd.mean(), 3),
               "gross_sum": round(3 * t.gross.sum(), 1), "fees_sum": round(3 * t.fees.sum(), 1), "funding_sum": round(3 * t.funding.sum(), 1)})
out["costs"] = cs
print(pd.DataFrame(cs).to_string(index=False))
ta = cells["a_x2"]
ta["month"] = pd.to_datetime(ta.day).dt.strftime("%Y-%m")
bm = ta.groupby("month").usd.agg(["size", "sum"]).round(1).reset_index()
out["engine_a_by_month"] = bm.to_dict("records")
print(bm.to_string(index=False))
bk = ta.groupby("kind").usd.agg(["size", "sum", "mean"]).round(2).reset_index()
print(bk.to_string(index=False))
json.dump(out, open("/data/p42-tk846/stage3_extra.json", "w"), indent=1, default=str)
