#!/usr/bin/env python3
"""TK-822 T2 (PS-1117): take fills under pessimistic rules, Python replica, lot entries as in the engine.

  t2_takes.py [orders-root trades-root variant-id table]   (defaults: base R2 run -> table t2_takes)
Variants: k1/k3/k10 (volume through the take price >= k order sizes), r8/r200/r1000 (ladder rests from entry + R ms), tick (take
paid at the tick-grid price on the worse side), nopend (no take fills after the exit trigger), all = k3 + r200 + tick + nopend.
Writes <table> (per variant and period) and <table>_trades (per trade, variants base and all) into /data/p42-tk822/tk822.sqlite.
"""
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, __import__("os").path.dirname(__file__))
import lib822 as L
import lots as LT
import replica as R

DB = "/data/p42-tk822/tk822.sqlite"
VARIANTS = {
    "base": {},
    "k1": {"kvol": 1.0}, "k3": {"kvol": 3.0}, "k10": {"kvol": 10.0},
    "r8": {"rest_ms": 8}, "r200": {"rest_ms": 200}, "r1000": {"rest_ms": 1000},
    "tick": {"tick": True}, "nopend": {"pend_takes": False},
    "all": {"kvol": 3.0, "rest_ms": 200, "tick": True, "pend_takes": False},
}


def recover_p0(e):
    c = [p for p in range(e * 10_000 // 9_999 - 2, e * 10_000 // 9_999 + 3) if p - p // 10_000 == e]
    return c[0]


def tick_up(px, tick):
    return px if tick <= 0 or px % tick == 0 else (px // tick + 1) * tick


def price_lots(lots, tapes, variants):
    """-> DataFrame per (trade key, variant): net on the engine notional (no funding), last exit ms, takes, stop flag."""
    rows = []
    for lt in lots:
        p0 = lt["p0"] if lt["p0"] is not None else recover_p0(lt["e"])
        for name, kn in variants.items():
            kn = dict(kn)
            pay = [tick_up(x, lt["tick_e8"]) for x in lt["takes"]] if kn.pop("tick", False) else None
            r = R.run_lot(tapes, lt["sym"], lt["sig_abs"], lt["entry_abs"], p0, lt["e"], lt["takes"], lt["stop"], lt["lp"], lt["size_u"], take_pay=pay, **kn)
            rows.append((lt["win"], lt["sym"], lt["sig_ms"], lt["lot"], name, r["net"], r["exit_ms"], r["takes"], r["kind"]))
    return pd.DataFrame(rows, columns=["win", "sym", "sig_ms", "lot", "variant", "net", "exit_abs", "takes", "kind"])


def per_trade(df, trades):
    g = df.groupby(["win", "sym", "sig_ms", "variant"]).agg(net=("net", "sum"), exit_abs=("exit_abs", "max"), takes=("takes", "sum"), stop=("kind", lambda s: int((s == "stop").any()))).reset_index()
    g = g.merge(trades[["win", "sym", "sig_ms", "funding", "period"]], on=["win", "sym", "sig_ms"])
    g["usd"] = (g.net + g.funding) * L.MULT
    g["exit_date"] = pd.to_datetime(g.exit_abs, unit="ms").dt.date
    return g


def summarize(g):
    rows = []
    for (v, p), x in g.groupby(["variant", "period"]):
        lo, hi = L.PERIODS[p]
        daily = L.daily_series(x.exit_date, x.usd, lo, hi)
        m = L.metrics(daily, x.usd.values)
        ci = L.block_boot_ci(daily.values)
        rows.append({"variant": v, "period": p, "sum_usd": m["sum_usd"], "ci95_lo": ci[0], "ci95_hi": ci[1], "n_trades": len(x), "takes": int(x.takes.sum()), "stop_trades": int(x.stop.sum()),
                     "sharpe_day": m["sharpe_day"], "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"], "rehigh_longest_d": m["rehigh_longest_d"], "rehigh_mean_d": m["rehigh_mean_d"],
                     "rehigh_p90_d": m["rehigh_p90_d"], "rehigh_tail_d": m["rehigh_tail_d"], "underwater": m["underwater_share"], "compound_pct": m["compound_pct"],
                     "win_n": m["win_n"], "win_avg": m["win_avg"], "loss_n": m["loss_n"], "loss_avg": m["loss_avg"]})
    df = pd.DataFrame(rows)
    b = df[df.variant == "base"].set_index("period").sum_usd
    df["delta_usd"] = df.sum_usd - df.period.map(b)
    return df


def main():
    a = sys.argv[1:]
    if a:
        orders_root, trades_root, vid, table = a[0], a[1], a[2], a[3]
        trades = L.load_trades(trades_root, vid)
        fr = []
        for w in L.WIN:
            df = pd.read_csv(f"{orders_root}/{w}/{vid}/short-orders.csv", keep_default_na=False)
            df["win"] = w
            fr.append(df)
        orders = pd.concat(fr, ignore_index=True)
        fs = []
        for w in L.WIN:
            df = pd.read_csv(f"{orders_root}/{w}/{vid}/short-setup.csv", keep_default_na=False)
            df["win"] = w
            fs.append(df)
        setup = pd.concat(fs, ignore_index=True)
        variants = {k: VARIANTS[k] for k in ("base", "all")}
    else:
        trades, orders, setup, table = L.load_trades(), L.load_orders(), LT.load_setup(), "t2_takes"
        variants = VARIANTS
    lots = LT.build_lots(trades, orders, setup)
    lots.sort(key=lambda x: (x["sym"], x["entry_abs"]))
    df = price_lots(lots, R.Tapes(), variants)
    g = per_trade(df, trades)
    # replica base must equal the engine net of the same run
    chk = g[g.variant == "base"].merge(trades[["win", "sym", "sig_ms", "net"]], on=["win", "sym", "sig_ms"], suffixes=("", "_eng"))
    print("replica base vs engine: max |d net| =", float((chk.usd / L.MULT - chk.net_eng).abs().max()), "trades", len(chk))
    s = summarize(g)
    con = sqlite3.connect(DB)
    s.to_sql(table, con, if_exists="replace", index=False)
    g[g.variant.isin(["base", "all"])].drop(columns=["exit_date"]).to_sql(table + "_trades", con, if_exists="replace", index=False)
    con.commit()
    pd.set_option("display.width", 250)
    print(s.round(2).to_string(index=False))


if __name__ == "__main__":
    main()
