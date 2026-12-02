#!/usr/bin/env python3
"""TK-833 (PS-1130): reading of tables `exits` / `entries` (exits.py) - exit-delay credit by kind and cause, TX(W) totals, entry proxy.

Cause of the credit of one exit (net_d4 - net_t0, $ on the 1 500 $ position):
  side       the trigger print is a seller print (T0 waits for a buyer print)
  bounce     D4 price within 2 ticks of the T0 price
  reversion  D4 price better by more than 2 ticks; `spike` >= 50 bp; `late` = the filling print came > 100 ms after the order arrival
  adverse    D4 price worse by more than 2 ticks
Writes tables `credit_cause`, `tx_totals`, `entry_proxy` into /data/p42-tk833/tk833.sqlite.
"""
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
import lib822 as L  # noqa: E402

import os  # noqa: E402

DB = "/data/p42-tk833/tk833.sqlite"
ROOT, VAR, TAG = os.environ.get("TK833_ROOT", "/data/p42-tk822/base"), os.environ.get("TK833_VAR", "r2"), os.environ.get("TK833_TAG", "")
LATV = int(os.environ.get("TK833_LAT", "4"))


def main():
    con = sqlite3.connect(DB)
    x = pd.read_sql(f"select * from exits{TAG}", con)
    en = pd.read_sql(f"select * from entries{TAG}", con)
    x["credit"] = x.net_d4 - x.net_t0
    x["dpx"] = x.t0_px - x.d4_px
    x["dbp"] = x.dpx / x.t0_px * 1e4
    x["wait"] = x.d4_ms - (x.trig_ms + 4)
    tk = x.tick_e8.where(x.tick_e8 > 0, np.nan)
    x["trig_bm"] = x.trig_bm.astype(bool)
    x["dticks"] = x.dpx / tk
    x["cause"] = np.select([x.trig_bm.astype(bool).values, (x.dticks.abs() <= 2).values, (x.dticks > 2).values], ["side", "bounce", "reversion"], "adverse")
    x["spike"] = (x.cause == "reversion") & (x.dbp >= 50)
    x["late"] = x.wait > 100
    pd.set_option("display.width", 250)
    pd.set_option("display.max_columns", 40)
    print("exits", len(x), "tick unknown", int(tk.isna().sum()), "| seller-side trigger", int(x.trig_bm.sum()), "| D4 fill print != T0 print", int((x.d4_ms != x.t0_ms).sum()),
          "| takes filled in the wait (lots)", int((x.d4_takes > x.t0_takes).sum()))
    rows = []
    for p in ("A", "B"):
        xp = x[x.period == p]
        tot = xp.credit.sum()
        print(f"\n== period {p}: exits {len(xp)}, credit D4 - T0 = {tot:+.2f} $ (engine pair a4x0 -> base in `pairs`)")
        print(xp.groupby("kind").agg(n=("credit", "size"), credit=("credit", "sum"), mean_bp=("dbp", "mean"), med_bp=("dbp", "median"), p90_bp=("dbp", lambda s: s.quantile(0.9)),
                                     wait_med=("wait", "median"), wait_p90=("wait", lambda s: s.quantile(0.9)), late=("late", "sum")).round(2).to_string())
        g = xp.groupby(["kind", "cause"]).agg(n=("credit", "size"), credit=("credit", "sum"), spike_n=("spike", "sum"), late_n=("late", "sum")).round(2)
        print(g.to_string())
        for (kind, cause), r in g.iterrows():
            rows.append({"period": p, "kind": kind, "cause": cause, **r.to_dict()})
        c = xp.groupby("cause").credit.agg(["size", "sum"]).round(2)
        print(c.to_string())
        sp, lt = xp[xp.spike], xp[xp.late]
        print(f"spikes (>= 50 bp better): n {len(sp)} credit {sp.credit.sum():+.2f}; late fills (> 100 ms after arrival): n {len(lt)} credit {lt.credit.sum():+.2f}; "
              f"fills within 100 ms: n {len(xp) - len(lt)} credit {xp[~xp.late].credit.sum():+.2f}; wait > 1 s: n {int((xp.wait > 1000).sum())} credit {xp[xp.wait > 1000].credit.sum():+.2f}")
        s = xp.credit.sort_values(ascending=False)
        k = int(np.ceil(len(s) * 0.10))
        print(f"concentration: top 10 % exits ({k}) give {s.iloc[:k].sum():+.2f} $ = {s.iloc[:k].sum() / tot * 100:.0f} % of the credit; top 30 exits {s.iloc[:30].sum():+.2f}; "
              f"exits with credit > 0: {int((s > 1e-9).sum())} sum {s[s > 0].sum():+.2f}; < 0: {int((s < -1e-9).sum())} sum {s[s < 0].sum():+.2f}; = 0: {int((s.abs() <= 1e-9).sum())}")
        bins = pd.cut(xp.wait, [-10, 0, 4, 20, 100, 1000, 10 ** 10])
        print(xp.groupby(bins, observed=True).agg(n=("credit", "size"), credit=("credit", "sum"), mean_bp=("dbp", "mean")).round(2).to_string())
    pd.DataFrame(rows).to_sql("credit_cause" + TAG, con, if_exists="replace", index=False)
    # totals under T0 / TX(W) with the base composition: base sum + repricing of the lots; CI by the block bootstrap over exit days
    trades = L.load_trades(ROOT, VAR)
    trades["usd"] = trades.net * L.MULT
    tr = []
    for p in ("A", "B"):
        lo, hi = L.PERIODS[p]
        bp = trades[trades.period == p]
        xp = x[x.period == p]
        for m in ("d4", "t0", "tx0", "tx4", "tx50", "tx200", "lb4", "lb50", "lb200", "d50", "d200"):
            d = xp.groupby(["win", "sym", "sig_ms"])[f"net_{m}"].sum() - xp.groupby(["win", "sym", "sig_ms"]).net_d4.sum()
            t = bp.merge(d.rename("adj").reset_index(), on=["win", "sym", "sig_ms"], how="left").fillna({"adj": 0.0})
            v = t.usd + t.adj
            day = L.daily_series(t.exit_date, v, lo, hi)
            ci = L.block_boot_ci(day.values)
            mt = L.metrics(day, v.values)
            tr.append({"model": m, "period": p, "sum_usd": float(v.sum()), "ci_lo": ci[0], "ci_hi": ci[1], "delta_to_base": float(t.adj.sum()), "sharpe": mt["sharpe_day"], "mdd_usd": mt["mdd_usd"],
                       "mdd_pct": mt["mdd_pct_margin"], "rehigh_longest": mt["rehigh_longest_d"], "rehigh_mean": mt["rehigh_mean_d"], "rehigh_tail": mt["rehigh_tail_d"], "compound_pct": mt["compound_pct"],
                       "win_n": mt["win_n"], "win_avg": mt["win_avg"], "loss_n": mt["loss_n"], "loss_avg": mt["loss_avg"]})
    tx = pd.DataFrame(tr)
    tx.to_sql("tx_totals" + TAG, con, if_exists="replace", index=False)
    print("\n== totals, base composition (473 / 74 trades), exits repriced by the replica")
    print(tx.round(2).to_string(index=False))
    # entry proxy: the engine sells lot 1 at the last seller print <= signal + 4 ms not older than 5 ms
    en = en[en.note == "ew proxy price"] if "ew proxy price" in set(en.note) else en
    en["usd"] = en.size_u / 1e6 * L.MULT
    en["pre"] = en.proxy_dt < 0
    en["d_fs"] = en.usd * (en.proxy_px - en.fs_px) / en.proxy_px
    en["d_fa"] = en.usd * (en.proxy_px - en.fa_px) / en.proxy_px
    er = []
    for p in ("A", "B"):
        e = en[en.period == p]
        pre = e[e.pre]
        er.append({"period": p, "entries": len(e), "proxy_before_signal_n": len(pre), "proxy_dt_counts": str(e.proxy_dt.value_counts().sort_index().to_dict()),
                   "credit_vs_first_seller_at_signal_all": float(e.d_fs.sum()), "credit_vs_first_seller_at_signal_pre": float(pre.d_fs.sum()),
                   "credit_vs_first_seller_at_arrival_all": float(e.d_fa.sum()), "fa_wait_med_ms": float((e.fa_dt - LATV).median()), "fa_wait_p90_ms": float((e.fa_dt - LATV).quantile(0.9)),
                   "fa_better_n": int((e.d_fa < 0).sum()), "fa_worse_n": int((e.d_fa > 0).sum())})
    ep = pd.DataFrame(er)
    ep.to_sql("entry_proxy" + TAG, con, if_exists="replace", index=False)
    con.commit()
    print("\n== entry proxy (lot 1)")
    print(ep.round(2).T.to_string())


if __name__ == "__main__":
    main()
