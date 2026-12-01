#!/usr/bin/env python3
"""TK-824 step 1-2: tables of the decomposition (reads `lots`, `trades`, `lot_path` of tk824.sqlite; seconds, no tape).

  python3 tables.py            -> tables t_trade_kind, t_lot_kind, t_capture, t_post, t_stops, t_touch, t_tu (+ print)

Money: $ on the 1 500 $ position (lot 750 $). Periods A / B separately. Intervals: circular block bootstrap by days
(day = UTC date of the trade's lot-1 entry), 10 000 draws, seed 824. Average win and loss separately with counts.
`t_tu` is a tape description of lots that have not touched the level T minutes after the entry (what closing them at
that minute would have paid against what R2 got) - a look at 6 values of T, counted in the trial counter.
"""
import numpy as np
import pandas as pd

import lib824 as G

PERS = ("A", "B")
TAKER = 3.15e-4


def ci(df, col, p):
    lo, hi, p0 = G.boot(G.daily(pd.to_datetime(df.day).dt.date, df[col], p))
    return lo, hi


def main():
    c = G.db()
    lots = pd.read_sql("select * from lots", c)
    tr = pd.read_sql("select * from trades", c)
    path = pd.read_sql("select * from lot_path", c)
    c.close()
    lots["gross"] = lots.gross_take + lots.gross_exit
    lots["touched"] = (lots.touch_min >= 0).astype(int)

    # 1. trade level, by exit kind of the trade
    rows = []
    for p in PERS:
        for k in ("rt", "trail", "stop", "all"):
            d = tr[(tr.period == p) & ((tr.kind == k) | (k == "all"))]
            lo, hi = ci(d, "usd", p)
            rows.append({"period": p, "kind": k, **G.win_loss(d.usd), "ci_lo": lo, "ci_hi": hi, "takes": int(d.takes.sum()),
                         "no_take_n": int((d.takes == 0).sum()), "no_take_sum": float(d[d.takes == 0].usd.sum())})
    t1 = pd.DataFrame(rows)
    G.put("t_trade_kind", t1)

    # 2. lot level: entry part x exit kind
    rows = []
    for p in PERS:
        for lot in (1, 2, 0):
            for k in ("rt", "trail", "stop", "all"):
                d = lots[(lots.period == p) & ((lots.lot == lot) | (lot == 0)) & ((lots.kind == k) | (k == "all"))]
                if d.empty:
                    continue
                lo, hi = ci(d, "net", p)
                rows.append({"period": p, "lot": lot or "1+2", "kind": k, **G.win_loss(d.net), "ci_lo": lo, "ci_hi": hi,
                             "gross_take": float(d.gross_take.sum()), "gross_exit": float(d.gross_exit.sum()), "fees": float(d.fees.sum()),
                             "takes": int(d.n_takes.sum()), "hold_med_min": float(d.hold_min.median())})
    t2 = pd.DataFrame(rows)
    G.put("t_lot_kind", t2)

    # 3. capture: favourable move available during the lot life against what the exit took
    rows = []
    for p in PERS:
        for k in ("rt", "trail", "stop", "all"):
            d = lots[(lots.period == p) & ((lots.kind == k) | (k == "all"))]
            if d.empty:
                continue
            rows.append({"period": p, "kind": k, "lots": len(d), "avail_usd": float(d.mfe_lot.sum()), "taken_gross": float(d.gross.sum()),
                         "left_usd": float((d.mfe_lot - d.gross).sum()), "taken_share": float(d.gross.sum() / d.mfe_lot.sum()),
                         "avail_med_natr": float((d.mfe_lot / d.size_usd * 100 / d.natr_pct).median()), "adverse_usd": float(d.mae_lot.sum()),
                         "fees": float(d.fees.sum()), "net": float(d.net.sum())})
    t3 = pd.DataFrame(rows)
    G.put("t_capture", t3)

    # 4. after the lot's final exit: trough / peak / price at the end of the window, on the remainder closed by the exit
    rows = []
    for p in PERS:
        for k in ("rt", "trail", "stop", "all"):
            d = lots[(lots.period == p) & ((lots.kind == k) | (k == "all"))]
            if d.empty:
                continue
            for w in (15, 30, 60):
                lo, hi = ci(d, f"drift{w}", p)
                rows.append({"period": p, "kind": k, "window_min": w, "lots": len(d), "rem_usd": float(d.rem_usd.sum()),
                             "fav_usd": float(d[f"fav{w}"].sum()), "adv_usd": float(d[f"adv{w}"].sum()), "drift_usd": float(d[f"drift{w}"].sum()),
                             "drift_lo": lo, "drift_hi": hi, "drift_pos_n": int((d[f"drift{w}"] > 0).sum()), "newlow_usd": float(d[f"ext{w}"].sum())})
    t4 = pd.DataFrame(rows)
    G.put("t_post", t4)

    # 5. stops: one row per stopped lot
    st = lots[lots.kind == "stop"].copy()
    st["mfe_bp"] = st.mfe_lot / st.size_usd * 1e4
    t5 = st[["period", "day", "sym", "lot", "net", "hold_min", "touched", "mfe_bp", "natr_pct", "e_lvl_pct", "drift15", "drift60", "adv60"]].sort_values(["period", "day"])
    G.put("t_stops", t5)

    # 6. touched / never touched
    rows = []
    for p in PERS:
        for tch in (1, 0):
            d = lots[(lots.period == p) & (lots.touched == tch)]
            lo, hi = ci(d, "net", p)
            rows.append({"period": p, "touched": tch, **G.win_loss(d.net), "ci_lo": lo, "ci_hi": hi, "stops": int((d.kind == "stop").sum()),
                         "touch_med_min": float(d.touch_min.median()) if tch else -1.0, "touch_p90_min": float(d.touch_min.quantile(0.9)) if tch else -1.0})
    t6 = pd.DataFrame(rows)
    G.put("t_touch", t6)

    # 7. lots open and untouched T minutes after the entry: R2 result against closing at the price of that minute
    pp = path.merge(lots[G.KEY + ["lot", "period", "day", "e", "size_usd", "net", "kind", "touch_min", "hold_min", "fees"]], on=G.KEY + ["lot"])
    rows = []
    for p in PERS:
        for T in (5, 15, 30, 60, 120, 240):
            d = pp[(pp.period == p) & (pp.min_after == T) & (pp.hold_min > T) & ((pp.touch_min < 0) | (pp.touch_min > T))].copy()
            if d.empty:
                rows.append({"period": p, "T_min": T, "lots": 0})
                continue
            xp = d.px * (1 + 1e-4)
            d["alt"] = d.size_usd * (d.e - xp) / d.e - d.size_usd * TAKER * (1 + xp / d.e)
            d["delta"] = d.alt - d.net
            lo, hi = ci(d, "delta", p)
            w = d[d.kind != "stop"]
            rows.append({"period": p, "T_min": T, "lots": len(d), "stops_in": int((d.kind == "stop").sum()), "r2_net": float(d.net.sum()),
                         "alt_net": float(d.alt.sum()), "delta": float(d.delta.sum()), "ci_lo": lo, "ci_hi": hi,
                         "stop_lots_delta": float(d[d.kind == "stop"].delta.sum()), "other_lots": len(w), "other_delta": float(w.delta.sum()),
                         "other_r2_win_n": int((w.net > 0).sum()), "other_r2_win_sum": float(w[w.net > 0].net.sum())})
    t7 = pd.DataFrame(rows)
    G.put("t_tu", t7)

    pd.set_option("display.width", 250, "display.max_columns", 40, "display.float_format", "{:.2f}".format)
    for n, t in (("t_trade_kind", t1), ("t_lot_kind", t2), ("t_capture", t3), ("t_post", t4), ("t_touch", t6), ("t_tu", t7), ("t_stops", t5)):
        print("==", n)
        print(t.to_string(index=False))


if __name__ == "__main__":
    main()
