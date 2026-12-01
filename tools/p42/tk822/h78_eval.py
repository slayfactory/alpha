#!/usr/bin/env python3
"""TK-822 PS-1123: runs H7 (full month lists on m01..m06; wa / wb / wc / n1 = base) and H8 (p=1) against the base R2 run.

  h78_eval.py            roots /data/p42-tk822/{base,h7,h8}; writes table h78 into tk822.sqlite
Classes of PS-1117: breaks - sum $ <= 0 in a read period; changes the number - |delta| >= 23.88 $ (A) / 4.60 $ (B). H7 is read on A only.
Position 1 500 $, percentages of the 500 $ margin, periods by entry day, P&L on the exit day.
"""
import json
import os
import sqlite3
import sys

import pandas as pd

sys.path.insert(0, os.path.dirname(__file__))
import lib822 as L

R = "/data/p42-tk822"
KEY = ["win", "sym", "sig_ms"]
THR = {"A": 23.88, "B": 4.60}


def rd(p):
    t = open(p).read().strip()
    return json.loads(t) if t.startswith("[") else t.replace(",", " ").split()


def row(tag, p, x, base_sum):
    lo, hi = L.PERIODS[p]
    d = L.daily_series(x.exit_date, x.usd, lo, hi)
    m = L.metrics(d, x.usd.values)
    ci = L.block_boot_ci(d.values)
    st = x[x.kind == "stop"]
    ns = x[(x.usd <= 0) & (x.kind != "stop")]
    dl = m["sum_usd"] - base_sum
    cls = "breaks" if m["sum_usd"] <= 0 else ("changes the number" if abs(dl) >= THR[p] else "held")
    return {"variant": tag, "period": p, "sum_usd": m["sum_usd"], "sum_pct": m["sum_pct_margin"], "delta_usd": dl, "class": cls, "ci_lo": ci[0], "ci_hi": ci[1], "trades": len(x),
            "win_n": m["win_n"], "win_avg": m["win_avg"], "loss_n": m["loss_n"], "loss_avg": m["loss_avg"], "stop_n": len(st), "stop_usd": float(st.usd.sum()),
            "nostop_loss_n": len(ns), "nostop_loss_avg": float(ns.usd.mean()) if len(ns) else 0.0, "sharpe": m["sharpe_day"], "mdd_usd": m["mdd_usd"], "mdd_pct": m["mdd_pct_margin"],
            "rehigh_longest": m["rehigh_longest_d"], "rehigh_mean": m["rehigh_mean_d"], "rehigh_tail": m["rehigh_tail_d"], "compound_pct": m["compound_pct"]}


def split(tag, b, x):
    j = b[KEY + ["usd", "kind"]].merge(x[KEY + ["usd", "kind"]], on=KEY, how="outer", suffixes=("_b", "_v"), indicator=True)
    com, lost, new = j[j._merge == "both"], j[j._merge == "left_only"], j[j._merge == "right_only"]
    print(f"  {tag}: common {len(com)} (d $ {float((com.usd_v - com.usd_b).sum()):+.2f}); lost {len(lost)} sum $ {float(lost.usd_b.sum()):+.2f}; new {len(new)} sum $ {float(new.usd_v.sum()):+.2f}")
    return com, lost, new


def desc(tag, x):
    w, l, s = x[x.usd > 0], x[x.usd <= 0], x[x.kind == "stop"]
    print(f"  {tag}: trades {len(x)} sum $ {x.usd.sum():+.2f}; plus {len(w)} avg {w.usd.mean() if len(w) else 0:+.2f}; minus {len(l)} avg {l.usd.mean() if len(l) else 0:+.2f}; stops {len(s)} sum $ {s.usd.sum():+.2f}; "
          f"kinds {x.kind.value_counts().to_dict()}")


def main():
    for w in ("wa", "wb", "wc", "n1"):
        if not os.path.exists(f"{R}/h7/{w}"):
            os.symlink(f"{R}/base/{w}", f"{R}/h7/{w}")
    base = L.load_trades(f"{R}/base")
    h7 = L.load_trades(f"{R}/h7")
    h8 = L.load_trades(f"{R}/h8")
    for d in (base, h7, h8):
        d["usd"] = d.net * L.MULT
    bs = {p: float(base[base.period == p].usd.sum()) for p in L.PERIODS}
    rows = [row("base", p, base[base.period == p], bs[p]) for p in L.PERIODS]
    rows.append(row("h7", "A", h7[h7.period == "A"], bs["A"]))
    rows += [row("h8", p, h8[h8.period == p], bs[p]) for p in L.PERIODS]
    df = pd.DataFrame(rows)
    con = sqlite3.connect(f"{R}/tk822.sqlite")
    df.to_sql("h78", con, if_exists="replace", index=False)
    con.commit()
    pd.set_option("display.width", 250)
    pd.set_option("display.max_columns", 40)
    print(df.round(2).T.to_string())
    c539 = set(rd("/data/p42-tk621/universe/symbols-crypto.txt"))
    print("H7, period A:")
    a7, ab = h7[h7.period == "A"], base[base.period == "A"]
    out = a7[~a7.sym.isin(c539)]
    desc("trades on contracts outside c539", out)
    print("   by window:", out.groupby("win").usd.agg(["size", "sum"]).round(2).to_dict("index"))
    print("   by contract (top by |$|):", out.groupby("sym").usd.agg(["size", "sum"]).round(2).sort_values("sum").head(6).to_dict("index"), out.groupby("sym").usd.agg(["size", "sum"]).round(2).sort_values("sum").tail(4).to_dict("index"))
    com, lost, new = split("c539 contracts, base vs h7", ab, a7[a7.sym.isin(c539)])
    print("   lost:", lost[["win", "sym", "usd_b", "kind_b"]].round(2).values.tolist()[:12])
    print("   new:", new[["win", "sym", "usd_v", "kind_v"]].round(2).values.tolist()[:12])
    rej = {}
    for root in ("base", "h7", "h8"):
        tot = [0] * 6
        for w in L.WIN:
            m = json.load(open(f"{R}/{root}/{w}/r2/meta.json"))["short"]
            for k, v in m.items():
                if k.startswith("rej_[consumed"):
                    tot = [a + b for a, b in zip(tot, v)]
        rej[root] = tot
    print("rej [consumed, busy, coin_pause, global_pause, cap, no_outcome] over the 10 window files:", rej)
    print("H8:")
    for p in L.PERIODS:
        b, x = base[base.period == p], h8[h8.period == p]
        com, lost, new = split(f"period {p}, base vs h8", b, x)
        # base trades entered while another one of the window was open
        ov = set()
        for w, g in b.groupby("win"):
            g = g.sort_values("entry_ms")
            v = g[["entry_ms", "exit_ms"] + KEY].values
            for i in range(len(v)):
                if any(v[k][0] <= v[i][0] < v[k][1] for k in range(i)):
                    ov.add(tuple(v[i][2:]))
        lk = set(map(tuple, lost[KEY].values))
        print(f"   base trades entered while another is open: {len(ov)}, of them absent in h8: {len(ov & lk)}; lost not of this kind: {len(lk - ov)}")
        if len(lost):
            print("   lost:", lost[["win", "sym", "usd_b", "kind_b"]].round(2).values.tolist()[:30])
        if len(new):
            print("   new:", new[["win", "sym", "usd_v", "kind_v"]].round(2).values.tolist()[:30])


if __name__ == "__main__":
    main()
