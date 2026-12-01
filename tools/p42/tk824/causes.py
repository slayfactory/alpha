#!/usr/bin/env python3
"""TK-824 step 2: causes - tape descriptions behind the weak and strong places (reads tk824.sqlite; seconds).

  python3 causes.py     -> tables t_stop_dist, t_lot2, t_entry_gap, t_post_med, t_days (+ print)

t_stop_dist  what a hard stop at s' % from the entry would have done on the same lots (adverse move before the exit from
             the tape): lots stopped earlier, their R2 result lost, money saved on the R2 stops. 7 values of s' - a look,
             not an engine run (portfolio pauses and the changed set of later trades are not modelled).
t_lot2       lot 2 by exit kind against lot 1 of the same trades; distance entry - level and the fixed loss of a return.
t_entry_gap  price improvement of the early lot-1 entry (entry above the level) against the cost of never-touched lots.
t_post_med   after the final exit: medians and shares per lot (the sums of t_post are driven by a few large moves).
t_days       R2 by day: the days that make the drawdown, with the exit kinds inside them.
"""
import numpy as np
import pandas as pd

import lib824 as G

PERS = ("A", "B")
TAKER = 3.15e-4


def main():
    c = G.db()
    lots = pd.read_sql("select * from lots", c)
    tr = pd.read_sql("select * from trades", c)
    c.close()
    lots["gross"] = lots.gross_take + lots.gross_exit
    lots["mae_pct"] = lots.mae_lot / lots.size_usd * 100
    lots["dday"] = pd.to_datetime(lots.day).dt.date

    rows = []
    for p in PERS:
        d = lots[lots.period == p]
        for s in (0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 4.0):
            hit = d[d.mae_pct >= s].copy()
            # stopped at entry * (1 + s %) plus 1 bp slip, taker both sides
            hit["alt"] = -hit.size_usd * (s / 100 + 1e-4 * (1 + s / 100)) - hit.size_usd * TAKER * (2 + s / 100)
            hit["delta"] = hit.alt - hit.net
            lo, hi, _ = G.boot(G.daily(hit.dday, hit.delta, p))
            st, ot = hit[hit.kind == "stop"], hit[hit.kind != "stop"]
            rows.append({"period": p, "s_pct": s, "lots_hit": len(hit), "r2_stops_hit": len(st), "saved_on_stops": float(st.delta.sum()),
                         "other_hit": len(ot), "other_r2_net": float(ot.net.sum()), "other_r2_win_n": int((ot.net > 0).sum()),
                         "other_delta": float(ot.delta.sum()), "delta": float(hit.delta.sum()), "ci_lo": lo, "ci_hi": hi,
                         "loss_per_stop": float(hit.alt.mean()) if len(hit) else 0.0})
    t1 = pd.DataFrame(rows)
    G.put("t_stop_dist", t1)

    rows = []
    for p in PERS:
        d = lots[lots.period == p]
        has2 = set(map(tuple, d[d.lot == 2][G.KEY].values))
        d1 = d[d.lot == 1]
        d1w = d1[[k in has2 for k in map(tuple, d1[G.KEY].values)]]
        d1o = d1[[k not in has2 for k in map(tuple, d1[G.KEY].values)]]
        for name, x in (("lot 2", d[d.lot == 2]), ("lot 1, trades with lot 2", d1w), ("lot 1, trades without lot 2", d1o)):
            for k in ("rt", "trail", "stop"):
                y = x[x.kind == k]
                if y.empty:
                    continue
                nt = y[y.n_takes == 0]
                rows.append({"period": p, "part": name, "kind": k, **G.win_loss(y.net), "e_lvl_med_pct": float(y.e_lvl_pct.median()),
                             "no_take_n": len(nt), "no_take_sum": float(nt.net.sum()), "no_take_avg": float(nt.net.mean()) if len(nt) else 0.0,
                             "fees": float(y.fees.sum()), "hold_med_s": float(y.hold_min.median() * 60)})
    t2 = pd.DataFrame(rows)
    G.put("t_lot2", t2)

    rows = []
    for p in PERS:
        d = lots[(lots.period == p) & (lots.lot == 1)]
        tch = d[d.touch_min >= 0]
        nv = d[d.touch_min < 0]
        gain = float((tch.size_usd * tch.e_lvl_pct / 100).sum())
        rows.append({"period": p, "lot1_touched": len(tch), "e_lvl_med_pct": float(tch.e_lvl_pct.median()), "price_gain_vs_level_usd": gain,
                     "lot1_never_touched": len(nv), "never_touched_net": float(nv.net.sum()), "balance_usd": gain + float(nv.net.sum()),
                     "touch_le_1s": int((tch.touch_min * 60 <= 1).sum()), "touch_le_60s": int((tch.touch_min <= 1).sum()),
                     "touch_gt_10min": int((tch.touch_min > 10).sum())})
    t3 = pd.DataFrame(rows)
    G.put("t_entry_gap", t3)

    rows = []
    for p in PERS:
        for k in ("rt", "trail", "stop"):
            d = lots[(lots.period == p) & (lots.kind == k)]
            if d.empty:
                continue
            for w in (15, 60):
                f, a, dr = d[f"fav{w}"] / d.rem_usd * 100, d[f"adv{w}"] / d.rem_usd * 100, d[f"drift{w}"] / d.rem_usd * 100
                nl = d[f"ext{w}"] > 0
                rows.append({"period": p, "kind": k, "window_min": w, "lots": len(d), "fav_med_pct": float(f.median()), "adv_med_pct": float(a.median()),
                             "drift_med_pct": float(dr.median()), "newlow_n": int(nl.sum()), "newlow_share": float(nl.mean()),
                             "newlow_med_natr": float((d[nl][f"ext{w}"] / d[nl].size_usd * 100 / d[nl].natr_pct).median()) if nl.any() else 0.0,
                             "fav_ge_2natr_n": int((f >= 2 * d.natr_pct).sum()), "adv_ge_2natr_n": int((a >= 2 * d.natr_pct).sum())})
    t4 = pd.DataFrame(rows)
    G.put("t_post_med", t4)

    tr["dday"] = pd.to_datetime(tr.day).dt.date
    rows = []
    for p in PERS:
        d = tr[tr.period == p]
        g = d.groupby("day").agg(usd=("usd", "sum"), n=("usd", "size"), stops=("kind", lambda x: int((x == "stop").sum())),
                                 stop_usd=("usd", lambda x: 0.0)).reset_index()
        su = d[d.kind == "stop"].groupby("day").usd.sum()
        g["stop_usd"] = g.day.map(su).fillna(0.0)
        g["period"] = p
        rows.append(g.sort_values("usd").head(8))
        v = G.daily(d.dday, d.usd, p)
        v2 = G.daily(d[d.kind != "stop"].dday, d[d.kind != "stop"].usd, p)
        print(p, "R2 dd/rehigh", G.dd_rehigh(v), "| without stop trades: sum %.1f dd/rehigh" % v2.sum(), G.dd_rehigh(v2),
              "| stop days", int((g.stops > 0).sum()), "of", len(g), "trading days;", "loss days", int((v < 0).sum()),
              "sum of loss days %.1f" % v[v < 0].sum(), "of which days with a stop %.1f" % sum(v[i] for i, dd in enumerate(G.PER_DAYS[p]) if v[i] < 0 and str(dd) in set(su.index)))
    t5 = pd.concat(rows)
    G.put("t_days", t5)

    pd.set_option("display.width", 250, "display.max_columns", 40, "display.float_format", "{:.2f}".format)
    for n, t in (("t_stop_dist", t1), ("t_lot2", t2), ("t_entry_gap", t3), ("t_post_med", t4), ("t_days", t5)):
        print("==", n)
        print(t.to_string(index=False))


if __name__ == "__main__":
    main()
