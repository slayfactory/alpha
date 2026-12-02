#!/usr/bin/env python3
"""TK-833 (PS-1130): engine runs of the exit-latency grid (ready binary, keys lat / latx / ew / xs / p) - metrics, pairs, causes.

  runs.py     roots /data/p42-tk822/{base,h8,exec}, /data/p42-tk831/run, /data/p42-tk833/run; tables `runs`, `pairs`, `pairs_kind` in /data/p42-tk833/tk833.sqlite
Pair (ref, var): delta = var - ref, 95 % CI of the daily difference (circular block bootstrap, lib822), split into common / lost / new trades,
common trades split by the exit kind of the ref lot (short-lots.csv). Position 1 500 $, periods by entry day, P&L on the exit day.
Self-check before reading: base +477.52 / +91.90, x0 -402.70 / -102.22, l0 +152.58 / +109.06 $.
"""
import sqlite3
import sys

import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
import h78_eval as H  # noqa: E402
import lib822 as L  # noqa: E402

R822, R831, R833 = "/data/p42-tk822", "/data/p42-tk831/run", "/data/p42-tk833/run"
KEY = ["win", "sym", "sig_ms"]
SRC = {"base": (f"{R822}/base", "r2"), "base_p1": (f"{R822}/h8", "r2"), "elat": (f"{R822}/exec", "elat"), "elat_p1": (R831, "l200p")}
for v in ("l0", "l0p", "x0", "x0p", "l1", "x1", "x2", "x3", "l10", "l20", "l50", "l100", "l10p", "l50p"):
    SRC[v] = (R831, v)
for ln in open("/data/p42-tk833/var.txt"):
    v = ln.split()[0]
    SRC[v if v not in SRC else v + "k"] = (R833, v)
for ln in open("/data/p42-tk833/var-posthoc.txt"):  # post hoc (after the first reading): entry 1 / 2 / 3 ms with the exit on the trigger print
    SRC[ln.split()[0]] = ("/data/p42-tk833/run2", ln.split()[0])
PAIRS = [("x0", "l0"), ("a4x0", "base"), ("a200x0", "elat"), ("a200x0", "a200x50"), ("a200x0", "a200x200"), ("a4x0", "a4x1"), ("a4x0", "a4x2"), ("a4x0", "a4x3"),
         ("a4x0", "a4x10"), ("a4x0", "a4x50"), ("a4x0", "a4x200"), ("a4x0", "a10x0"), ("a10x0", "a20x0"), ("a20x0", "a50x0"), ("a50x0", "a100x0"), ("a100x0", "a200x0"),
         ("a10x0", "a200x0"), ("a4x0", "a200x0"), ("s4x0", "a4x0"), ("s4x4", "base"), ("s4x0", "s4x4"), ("base", "l3"), ("base", "l2"), ("a4x0p", "base_p1"), ("a200x0p", "elat_p1"),
         ("l10", "a10x0"), ("l50", "a50x0"), ("x0", "a1x0"), ("a1x0", "a2x0"), ("a2x0", "a3x0"), ("a3x0", "a4x0"), ("x0", "a4x0"), ("a1x0", "l1"), ("a2x0", "l2"), ("a3x0", "l3")]


def load(tag):
    root, var = SRC[tag]
    t = L.load_trades(root, var)
    t["usd"] = t.net * L.MULT
    fr = []
    for w in L.WIN:
        d = pd.read_csv(f"{root}/{w}/{var}/short-lots.csv", keep_default_na=False)
        d["win"] = w
        fr.append(d)
    lots = pd.concat(fr, ignore_index=True).drop_duplicates(KEY)
    return t, lots


def main():
    data = {tag: load(tag) for tag in SRC}
    bs = {p: float(data["base"][0].query("period == @p").usd.sum()) for p in L.PERIODS}
    rows = []
    for tag, (t, _) in data.items():
        for p in L.PERIODS:
            r = H.row(tag, p, t[t.period == p], bs[p])
            r["keys"] = SRC[tag][1]
            rows.append(r)
    runs = pd.DataFrame(rows)
    prow, krow = [], []
    for ref, var in PAIRS:
        (b, bl), (x, xl) = data[ref], data[var]
        for p in L.PERIODS:
            lo, hi = L.PERIODS[p]
            bp, xp = b[b.period == p], x[x.period == p]
            d = L.daily_series(xp.exit_date, xp.usd, lo, hi) - L.daily_series(bp.exit_date, bp.usd, lo, hi)
            ci = L.block_boot_ci(d.values)
            j = bp[KEY + ["usd"]].merge(xp[KEY + ["usd"]], on=KEY, how="outer", suffixes=("_b", "_v"), indicator=True)
            com, lost, new = j[j._merge == "both"], j[j._merge == "left_only"], j[j._merge == "right_only"]
            prow.append({"ref": ref, "var": var, "period": p, "delta": float(d.sum()), "d_lo": ci[0], "d_hi": ci[1], "common_n": len(com), "common_d": float((com.usd_v - com.usd_b).sum()),
                         "lost_n": len(lost), "lost_usd": float(lost.usd_b.sum()), "new_n": len(new), "new_usd": float(new.usd_v.sum())})
            m = com[KEY].merge(bl, on=KEY).merge(xl, on=KEY, suffixes=("_b", "_v"))
            m["d1"] = (m.net1_v - m.net1_b) * L.MULT
            same2 = (m.lot2_b == 1) & (m.lot2_v == 1) & (m.entry2_ms_b == m.entry2_ms_v)
            m["d2"] = (m.net2_v - m.net2_b) * L.MULT
            g1 = m.groupby("kind1_b").d1.agg(["sum", "count", lambda s: int((s.abs() > 1e-9).sum())])
            g2 = m[same2].groupby("kind2_b").d2.agg(["sum", "count", lambda s: int((s.abs() > 1e-9).sum())])
            for lot, g in (("lot1", g1), ("lot2 same entry", g2)):
                for kind, r in g.iterrows():
                    krow.append({"ref": ref, "var": var, "period": p, "part": lot, "kind_ref": kind, "d_usd": float(r["sum"]), "n": int(r["count"]), "n_changed": int(r.iloc[2])})
            o = m[~same2]
            krow.append({"ref": ref, "var": var, "period": p, "part": "lot2 changed (entry / presence)", "kind_ref": "", "d_usd": float(o.d2.sum()), "n": int(len(o)), "n_changed": int((o.d2.abs() > 1e-9).sum())})
    pairs, kinds = pd.DataFrame(prow), pd.DataFrame(krow)
    con = sqlite3.connect("/data/p42-tk833/tk833.sqlite")
    runs.to_sql("runs", con, if_exists="replace", index=False)
    pairs.to_sql("pairs", con, if_exists="replace", index=False)
    kinds.to_sql("pairs_kind", con, if_exists="replace", index=False)
    con.commit()
    g = runs.set_index(["variant", "period"]).sum_usd
    ok = all(abs(g[k] - v) < 0.01 for k, v in {("base", "A"): 477.52, ("base", "B"): 91.90, ("x0", "A"): -402.70, ("x0", "B"): -102.22, ("l0", "A"): 152.58, ("l0", "B"): 109.06}.items())
    print("SELF-CHECK", "OK" if ok else "FAILED - do not read")
    pd.set_option("display.width", 330)
    pd.set_option("display.max_columns", 60)
    pd.set_option("display.max_rows", 400)
    c = ["variant", "period", "sum_usd", "ci_lo", "ci_hi", "class", "trades", "win_n", "win_avg", "loss_n", "loss_avg", "stop_n", "stop_usd", "sharpe", "mdd_usd", "mdd_pct", "rehigh_longest", "rehigh_mean",
         "rehigh_tail", "compound_pct"]
    print(runs[c].round(2).to_string(index=False))
    print(pairs.round(2).to_string(index=False))
    sel = kinds[kinds.ref.isin(["x0", "a4x0", "a200x0", "s4x0", "s4x4"]) & kinds["var"].isin(["l0", "base", "elat", "a200x200", "a4x200", "a4x0", "s4x4"])]
    print(sel.round(2).to_string(index=False))


if __name__ == "__main__":
    main()
