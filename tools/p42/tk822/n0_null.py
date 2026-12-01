#!/usr/bin/env python3
"""TK-822 T6 N0 (PS-1117): every R2 lot as a plain short - entry at the lot's price and time, exit at the first buyer-aggressor
print at or after the last exit of the trade + 1 bp, taker on both legs (no takes, no stop, no trail, no return rule).
Metric: share of the R2 sum $ that N0 gives, per period. Funding = the engine funding of the trade (kept as is).
Writes tables n0 (per period) and n0_trades into /data/p42-tk822/tk822.sqlite.
"""
import os
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(__file__))
import lib822 as L
import lots as LT
import replica as R

DB = "/data/p42-tk822/tk822.sqlite"
BASE = "/data/p42-tk822/base"
DAY = 86_400_000
TAKER = 3.15


def main():
    trades = L.load_trades(BASE)
    fr = []
    for w in L.WIN:
        df = pd.read_csv(f"{BASE}/{w}/r2/short-orders.csv", keep_default_na=False)
        df["win"] = w
        fr.append(df)
    lots = LT.build_lots(trades, pd.concat(fr, ignore_index=True), LT.load_setup(BASE))
    last_exit = {(r.win, r.sym, r.sig_ms): int(r.exit_ms_ep) for r in trades.itertuples()}
    lots.sort(key=lambda x: (x["sym"], x["entry_abs"]))
    tapes = R.Tapes()
    rows = []
    for lt in lots:
        k = (lt["win"], lt["sym"], lt["sig_ms"])
        x_abs = last_exit[k]
        days = 1
        hit = None
        while hit is None and days <= 9:
            t, px, _, bm = tapes.span(lt["sym"], x_abs, (x_abs // DAY + days) * DAY - 1)
            i = np.flatnonzero(~bm)
            if len(i):
                hit = (int(t[i[0]]), int(px[i[0]]))
            days += 4
        if hit is None:
            raise SystemExit(f"no buyer print after exit: {k}")
        xp = hit[1] + hit[1] // 10_000
        n0 = lt["size_u"] / 1e6
        e = lt["e"]
        gross = n0 * -1.0 * (xp - e) / e
        fees = n0 * TAKER / 1e4 + n0 * (xp / e) * TAKER / 1e4
        rows.append((*k, lt["lot"], gross - fees, hit[0], hit[0] - x_abs))
    df = pd.DataFrame(rows, columns=["win", "sym", "sig_ms", "lot", "net", "exit_abs", "wait_ms"])
    g = df.groupby(["win", "sym", "sig_ms"]).agg(net=("net", "sum"), exit_abs=("exit_abs", "max"), wait_ms=("wait_ms", "max")).reset_index()
    g = g.merge(trades[["win", "sym", "sig_ms", "funding", "period", "net", "kind"]].rename(columns={"net": "net_r2"}), on=["win", "sym", "sig_ms"])
    g["usd"] = (g.net + g.funding) * L.MULT
    g["usd_r2"] = g.net_r2 * L.MULT
    g["exit_date"] = pd.to_datetime(g.exit_abs, unit="ms").dt.date
    out = []
    for p, (lo, hi) in L.PERIODS.items():
        x = g[g.period == p]
        daily = L.daily_series(x.exit_date, x.usd, lo, hi)
        m = L.metrics(daily, x.usd.values)
        ci = L.block_boot_ci(daily.values)
        r2 = float(x.usd_r2.sum())
        d = L.daily_series(x.exit_date, x.usd_r2 - x.usd, lo, hi)
        dci = L.block_boot_ci(d.values)
        by_kind = x.groupby("kind").agg(n=("usd", "size"), n0=("usd", "sum"), r2=("usd_r2", "sum")).round(2).to_dict("index")
        out.append({"period": p, "n0_usd": m["sum_usd"], "r2_usd": r2, "share_of_r2": m["sum_usd"] / r2 if r2 else float("nan"), "ci95_lo": ci[0], "ci95_hi": ci[1],
                    "r2_minus_n0": r2 - m["sum_usd"], "diff_ci95_lo": dci[0], "diff_ci95_hi": dci[1], "n_trades": len(x), "sharpe_day": m["sharpe_day"], "mdd_usd": m["mdd_usd"],
                    "mdd_pct": m["mdd_pct_margin"], "rehigh_longest_d": m["rehigh_longest_d"], "rehigh_mean_d": m["rehigh_mean_d"], "rehigh_tail_d": m["rehigh_tail_d"],
                    "compound_pct": m["compound_pct"], "win_n": m["win_n"], "win_avg": m["win_avg"], "loss_n": m["loss_n"], "loss_avg": m["loss_avg"],
                    "wait_ms_median": float(x.wait_ms.median()), "wait_ms_max": float(x.wait_ms.max()), "by_kind": str(by_kind)})
    s = pd.DataFrame(out)
    con = sqlite3.connect(DB)
    s.to_sql("n0", con, if_exists="replace", index=False)
    g.drop(columns=["exit_date"]).to_sql("n0_trades", con, if_exists="replace", index=False)
    con.commit()
    pd.set_option("display.width", 250)
    print(s.round(3).T.to_string())


if __name__ == "__main__":
    main()
