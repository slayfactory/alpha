#!/usr/bin/env python3
"""TK-831 (PS-1126, amends PS-1117): entry latency curve of R2, 0 ... 200 ms, against the base run (4 ms).

  latc_eval.py           roots /data/p42-tk822/{base,h8,exec} (ready: 4 ms, 4 ms p=1, 200 ms) and /data/p42-tk831/run (new points);
                         writes table latc into /data/p42-tk831/tk831.sqlite
Self-check before reading: base = +477.52 / +91.90 $, ELAT = +148.69 / +101.32 $, Beyond rejections of lot 1 = 57 / 130.
Position 1 500 $, percentages of the 500 $ margin, periods by entry day, P&L on the exit day (lib822).
"""
import json
import os
import sqlite3
import sys

import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk822"))
import h78_eval as H  # noqa: E402
import lib822 as L  # noqa: E402

R822, R831 = "/data/p42-tk822", "/data/p42-tk831"
KEY = ["win", "sym", "sig_ms"]
LATS = [0, 1, 2, 3, 4, 10, 20, 50, 100, 200]


def src(fam, lat):
    """(root, variant id) of a point: fam 'l' entry latency p=3, 'lp' p=1, 'x' whole latency p=3, 'xp' p=1."""
    if lat == 4:
        return (f"{R822}/h8" if fam.endswith("p") else f"{R822}/base", "r2")
    if lat == 200 and fam == "l":
        return f"{R822}/exec", "elat"
    return f"{R831}/run", f"{fam[0]}{lat}{'p' if fam.endswith('p') else ''}"


def load(root, var):
    t = L.load_trades(root, var)
    t["usd"] = t.net * L.MULT
    return t


def rej(root, var):
    """Entry rejections of lot 1 and outcomes of lot 2, summed over the 10 window files."""
    o = {"beyond": 0, "stale": 0, "lot2_later": 0, "lot2_cancelled": 0, "lot2_rejected": 0}
    for w in L.WIN:
        m = json.load(open(f"{root}/{w}/{var}/meta.json"))["short"]
        b, s = m["entry_rej_[beyond,stale]"]
        _, lt, cn, rj = m["lot2_[now,later,cancelled,rejected]"]
        o["beyond"] += b
        o["stale"] += s
        o["lot2_later"] += lt
        o["lot2_cancelled"] += cn
        o["lot2_rejected"] += rj
    return o


def main():
    base = {"l": load(*src("l", 4)), "lp": load(*src("lp", 4))}
    base["x"], base["xp"] = base["l"], base["lp"]
    rows = []
    for fam, lats in (("l", LATS), ("lp", LATS), ("x", [0, 1, 2, 3, 4]), ("xp", [0, 1, 2, 3, 4])):
        b = base[fam]
        for lat in lats:
            root, var = src(fam, lat)
            x = load(root, var)
            rj = rej(root, var)
            for p in L.PERIODS:
                lo, hi = L.PERIODS[p]
                bp, xp = b[b.period == p], x[x.period == p]
                r = H.row(f"{fam}{lat}", p, xp, float(bp.usd.sum()))
                d = L.daily_series(xp.exit_date, xp.usd, lo, hi) - L.daily_series(bp.exit_date, bp.usd, lo, hi)
                r["d_lo"], r["d_hi"] = L.block_boot_ci(d.values) if lat != 4 else (0.0, 0.0)
                j = bp[KEY + ["usd"]].merge(xp[KEY + ["usd"]], on=KEY, how="outer", suffixes=("_b", "_v"), indicator=True)
                com, lost, new = j[j._merge == "both"], j[j._merge == "left_only"], j[j._merge == "right_only"]
                r.update({"fam": fam, "lat": lat, "common_n": len(com), "common_d": float((com.usd_v - com.usd_b).sum()), "lost_n": len(lost), "lost_usd": float(lost.usd_b.sum()),
                          "new_n": len(new), "new_usd": float(new.usd_v.sum()), **rj})
                rows.append(r)
    df = pd.DataFrame(rows)
    con = sqlite3.connect(f"{R831}/tk831.sqlite")
    df.to_sql("latc", con, if_exists="replace", index=False)
    con.commit()
    g = df.set_index(["fam", "lat", "period"])
    ok = (abs(g.loc[("l", 4, "A"), "sum_usd"] - 477.52) < 0.01 and abs(g.loc[("l", 4, "B"), "sum_usd"] - 91.90) < 0.01 and abs(g.loc[("l", 200, "A"), "sum_usd"] - 148.69) < 0.01
          and abs(g.loc[("l", 200, "B"), "sum_usd"] - 101.32) < 0.01 and g.loc[("l", 4, "A"), "beyond"] == 57 and g.loc[("l", 200, "A"), "beyond"] == 130)
    print("SELF-CHECK", "OK" if ok else "FAILED - do not read the points")
    pd.set_option("display.width", 320)
    pd.set_option("display.max_columns", 60)
    pd.set_option("display.max_rows", 200)
    c1 = ["fam", "lat", "period", "sum_usd", "delta_usd", "d_lo", "d_hi", "class", "trades", "win_n", "win_avg", "loss_n", "loss_avg", "stop_n", "stop_usd"]
    c2 = ["fam", "lat", "period", "sharpe", "mdd_usd", "mdd_pct", "rehigh_longest", "rehigh_mean", "rehigh_tail", "compound_pct", "ci_lo", "ci_hi"]
    c3 = ["fam", "lat", "period", "common_n", "common_d", "lost_n", "lost_usd", "new_n", "new_usd", "beyond", "stale", "lot2_later", "lot2_cancelled", "lot2_rejected"]
    for c in (c1, c2, c3):
        print(df[c].round(2).to_string(index=False))


if __name__ == "__main__":
    main()
