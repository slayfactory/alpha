#!/usr/bin/env python3
"""TK-822 bracket (PS-1117 «Вилка»): top = engine base R2, low = EPESS lots repriced with the T2 set «все» (+ lump sums).

Reads t2_takes_trades (base) and bracket_low_trades (all) from /data/p42-tk822/tk822.sqlite; prints and stores table `bracket`:
sum $, 95 % CI, one-sided bootstrap p of «sum > 0» (share of block-bootstrap sums <= 0), drawdown, rehigh, Sharpe, compound,
average win / loss with counts, stop trades split. Lump sums of the low: min(0, funding delta T3) and the TK-816 sweep add-on
(A4 - A2 = -59.5 / -9.1 $, not recomputed) - added to the point estimate only.
"""
import math
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, __import__("os").path.dirname(__file__))
import lib822 as L

DB = "/data/p42-tk822/tk822.sqlite"
SWEEP = {"A": -59.5, "B": -9.1}
FUND = {"A": 0.0, "B": 0.0}  # T3: model effect of the missing funding rows is a credit (+1.1 $ / 0) -> min(0, .) = 0


def boot_p(v, n_boot=10000, seed=822):
    v = np.asarray(v, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    starts = rng.integers(0, n, size=(n_boot, k))
    idx = (starts[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)
    return float((sums <= 0).mean())


def main():
    con = sqlite3.connect(DB)
    rows = []
    for name, table, var in (("top (engine base)", "t2_takes_trades", "base"), ("low (EPESS + takes «все»)", "bracket_low_trades", "all"), ("EPESS engine only", "bracket_low_trades", "base")):
        g = pd.read_sql(f"select * from {table} where variant = ?", con, params=(var,))
        g["exit_date"] = pd.to_datetime(g.exit_abs, unit="ms").dt.date
        for p, (lo, hi) in L.PERIODS.items():
            x = g[g.period == p]
            daily = L.daily_series(x.exit_date, x.usd, lo, hi)
            m = L.metrics(daily, x.usd.values)
            ci = L.block_boot_ci(daily.values)
            st, ns = x[x.stop == 1], x[x.stop == 0]
            lump = (SWEEP[p] + FUND[p]) if name.startswith("low") else 0.0
            rows.append({"line": name, "period": p, "sum_usd": m["sum_usd"], "lump_usd": lump, "sum_with_lump": m["sum_usd"] + lump, "pct_margin": (m["sum_usd"] + lump) / 5.0,
                         "ci95_lo": ci[0], "ci95_hi": ci[1], "p_boot_le0": boot_p(daily.values), "n_trades": len(x), "sharpe_day": m["sharpe_day"], "mdd_usd": m["mdd_usd"],
                         "mdd_pct": m["mdd_pct_margin"], "rehigh_longest_d": m["rehigh_longest_d"], "rehigh_mean_d": m["rehigh_mean_d"], "rehigh_p90_d": m["rehigh_p90_d"],
                         "rehigh_tail_d": m["rehigh_tail_d"], "underwater": m["underwater_share"], "compound_pct": m["compound_pct"], "win_n": m["win_n"], "win_avg": m["win_avg"],
                         "loss_n": m["loss_n"], "loss_avg": m["loss_avg"], "stop_n": len(st), "stop_usd": float(st.usd.sum()), "stop_avg": float(st.usd.mean()) if len(st) else 0.0,
                         "nostop_win_n": int((ns.usd > 0).sum()), "nostop_win_avg": float(ns.usd[ns.usd > 0].mean()) if (ns.usd > 0).any() else 0.0,
                         "nostop_loss_n": int((ns.usd <= 0).sum()), "nostop_loss_avg": float(ns.usd[ns.usd <= 0].mean()) if (ns.usd <= 0).any() else 0.0})
    df = pd.DataFrame(rows)
    df.to_sql("bracket", con, if_exists="replace", index=False)
    con.commit()
    pd.set_option("display.width", 250)
    pd.set_option("display.max_columns", 40)
    print(df.round(3).T.to_string())


if __name__ == "__main__":
    main()
