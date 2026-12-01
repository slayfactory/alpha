#!/usr/bin/env python3
"""TK-822 phase A (PS-1115 §1.1): own numbers of R2 from raw engine trades, before reading any verdict.

Input: out-fix1 short-trades.csv per window (owned entry days). Output: table `phase_a` in /data/p42-tk822/tk822.sqlite
and a text dump. Money on the 1 500 $ position; P&L of a trade booked on the UTC day of its last exit.
"""
import json
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, __import__("os").path.dirname(__file__))
import lib822 as L

DB = "/data/p42-tk822/tk822.sqlite"


def main():
    t = L.load_trades()
    t["usd"] = t.net * L.MULT
    rows = []
    for p, (lo, hi) in L.PERIODS.items():
        x = t[t.period == p]
        daily = L.daily_series(x.exit_date, x.usd, lo, hi)
        m = L.metrics(daily, x.usd.values)
        ci = L.block_boot_ci(daily.values)
        stops = x[x.kind == "stop"]
        by_kind = x.groupby("kind").usd.agg(["count", "sum"]).round(2).to_dict("index")
        top_days = daily.sort_values(ascending=False).head(5)
        by_coin = x.groupby("sym").usd.sum().sort_values(ascending=False)
        month = pd.Series(x.usd.values, index=pd.to_datetime(x.exit_ms_ep, unit="ms").dt.strftime("%Y-%m").values).groupby(level=0).sum().round(2).to_dict()
        m.update({
            "period": p, "lo": lo, "hi": hi,
            "ci95_lo": ci[0], "ci95_hi": ci[1],
            "stops_n": int(len(stops)), "stops_usd": float(stops.usd.sum()),
            "gross_usd": float(x.gross.sum() * L.MULT), "fees_usd": float(x.fees.sum() * L.MULT), "funding_usd": float(x.funding.sum() * L.MULT),
            "top5_days_usd": float(top_days.sum()), "top5_days_share": float(top_days.sum() / daily.sum()) if daily.sum() else float("nan"),
            "top3_coins_usd": float(by_coin.head(3).sum()), "top3_coins_share": float(by_coin.head(3).sum() / by_coin.sum()) if by_coin.sum() else float("nan"),
            "top3_coins": ",".join(by_coin.head(3).index), "worst3_coins_usd": float(by_coin.tail(3).sum()),
            "n_coins": int(x.sym.nunique()), "days_with_trades": int(x.exit_date.nunique()),
            "by_kind": json.dumps(by_kind, ensure_ascii=False), "by_month": json.dumps(month),
            "takes_filled": int(x.takes.sum()),
        })
        rows.append(m)
    df = pd.DataFrame(rows)
    con = sqlite3.connect(DB)
    df.to_sql("phase_a", con, if_exists="replace", index=False)
    con.commit()
    for r in rows:
        print(json.dumps(r, ensure_ascii=False, default=float))


if __name__ == "__main__":
    main()
