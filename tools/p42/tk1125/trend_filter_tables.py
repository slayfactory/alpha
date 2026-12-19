#!/usr/bin/env python3
"""TK-1125 trend filter: the per-coin and per-cell tables of SPEC.md § 7 from the files of `alpha-wickfit regime`, `alpha-wick regimenull` and `alpha-wick regimelabels`.

Glue only: no statistic is decided here (the labels are `regimelabels`); this reads the stored files, converts dollars to % of each coin's own capital (В-337) and prints counts, never a bare average.

usage: trend_filter_tables.py --root /data/tk1125/trend-filter --out kb/task/TK-1125/trend-filter/run
  reads  ROOT/null/<part>/obs.csv (variant,sym,cap,fills,n_ref,net,dd), ROOT/regime-{A,B}/cells.tsv, ROOT/regime-{A,B}/<part>/gate-<cell>.csv, ROOT/labels/*.csv
  writes OUT/by-coin-A.csv, OUT/by-coin-B.csv (cell x coin: per-part Delta net in pp of the coin's capital as min / median / max, parts rising / falling, drawdown pp, refused fills; $ last),
         OUT/cells.csv (cell x month: refused share, refused / unknown / with-trend / against-trend counts, then the label columns), OUT/curves.md (per concept the titration curve)
"""
import argparse
import csv
import os
import shutil
import sys

import numpy as np
import pandas as pd

PP = 1.0  # a coin rises / falls in a part by at least this many pp of its capital (regimelabels.rs `PP`)
NEED = 6  # parts of a month that must agree


def months(root):
    parts = sorted(d for d in os.listdir(os.path.join(root, "null")) if os.path.isfile(os.path.join(root, "null", d, "obs.csv")))
    return {"A": [p for p in parts if p.startswith("A-")], "B": [p for p in parts if p.startswith("B-")]}


def load_cells(root):
    for m in "AB":
        p = os.path.join(root, f"regime-{m}", "cells.tsv")
        if os.path.isfile(p):
            return pd.read_csv(p, sep="\t").rename(columns={"#name": "cell"})
    sys.exit("no cells.tsv")


def by_coin(root, parts, cells):
    """One row per cell x coin, from the observed side of every part of the month."""
    frames = []
    for p in parts:
        o = pd.read_csv(os.path.join(root, "null", p, "obs.csv"))
        o["part"] = p
        frames.append(o)
    o = pd.concat(frames, ignore_index=True)
    base = o[o.variant == "base"].set_index(["part", "sym"])
    out = []
    for cell in cells:
        c = o[o.variant == cell].set_index(["part", "sym"])
        if c.empty:
            continue
        j = c.join(base[["net", "dd", "fills"]], rsuffix="_b", how="inner")
        j["cap"] = j["cap"].astype(float)
        j["dnet_pp"] = (j["net"] - j["net_b"]) / j["cap"] * 100.0
        j["net_pct"] = j["net"] / j["cap"] * 100.0
        j["base_net_pct"] = j["net_b"] / j["cap"] * 100.0
        j["dd_pct"] = j["dd"] / j["cap"] * 100.0
        j["base_dd_pct"] = j["dd_b"] / j["cap"] * 100.0 if "dd_b" in j else j["dd"] / j["cap"] * 100.0
        j["ddd_pp"] = j["dd_pct"] - j["base_dd_pct"]
        j["d_usd"] = j["net"] - j["net_b"]
        g = j.reset_index().groupby("sym")
        t = pd.DataFrame(
            {
                "parts": g.size(),
                "parts_refused": g["n_ref"].apply(lambda s: int((s > 0).sum())),
                "fills_sum": g["fills"].sum(),
                "refused_sum": g["n_ref"].sum(),
                "base_net_pct_med": g["base_net_pct"].median(),
                "cell_net_pct_med": g["net_pct"].median(),
                "dnet_pp_min": g["dnet_pp"].min(),
                "dnet_pp_med": g["dnet_pp"].median(),
                "dnet_pp_max": g["dnet_pp"].max(),
                "parts_up": g["dnet_pp"].apply(lambda s: int((s >= PP).sum())),
                "parts_down": g["dnet_pp"].apply(lambda s: int((s <= -PP).sum())),
                "base_dd_pct_med": g["base_dd_pct"].median(),
                "cell_dd_pct_med": g["dd_pct"].median(),
                "ddd_pp_med": g["ddd_pp"].median(),
                "d_usd_sum": g["d_usd"].sum(),
            }
        ).reset_index()
        # the coin's class in the month (the rule of regimelabels: >= NEED parts agree)
        t["coin_class"] = np.where(t.parts_up >= NEED, "rise", np.where(t.parts_down >= NEED, "fall", np.where(t.refused_sum == 0, "untouched", "mixed")))
        t.insert(0, "cell", cell)
        out.append(t)
    return pd.concat(out, ignore_index=True) if out else pd.DataFrame()


def gate_counts(root, m, parts, cells):
    """Per cell: refused / unknown / with-trend / against-trend / fills over the parts of the month (the gate files)."""
    rows = []
    for cell in cells:
        tot = dict(fills=0, refused=0, unknown=0, with_trend=0, against_trend=0, no_dir=0)
        for p in parts:
            f = os.path.join(root, f"regime-{m}", p, f"gate-{cell}.csv")
            if not os.path.isfile(f):
                continue
            d = pd.read_csv(f)
            for k in tot:
                tot[k] += int(d[k].sum())
        rows.append({"cell": cell, "month": m, **tot})
    return pd.DataFrame(rows)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    cells = load_cells(a.root)
    names = list(cells["cell"])
    mp = months(a.root)
    gc = []
    for m in "AB":
        if not mp[m]:
            continue
        t = by_coin(a.root, mp[m], names)
        t.round(4).to_csv(os.path.join(a.out, f"by-coin-{m}.csv"), index=False)
        gc.append(gate_counts(a.root, m, mp[m], names))
        cls = t.groupby(["cell", "coin_class"]).size().unstack(fill_value=0)
        cls.to_csv(os.path.join(a.out, f"coin-classes-{m}.csv"))
        print(f"month {m}: {len(mp[m])} parts, by-coin rows {len(t)}")
    g = pd.concat(gc, ignore_index=True)
    g["refused_share"] = (g.refused / g.fills.where(g.fills > 0)).round(4)
    lab = pd.read_csv(os.path.join(a.root, "labels", "labels.csv"))
    wide = g.pivot(index="cell", columns="month")
    wide.columns = [f"{c}_{m}" for c, m in wide.columns]
    wide = wide.reset_index()
    cc = cells.merge(wide, on="cell", how="left").merge(lab.drop(columns=["concept"], errors="ignore"), on="cell", how="left")
    cc.to_csv(os.path.join(a.out, "cells.csv"), index=False)
    for f in ["labels.csv", "by-part.csv", "chance.csv", "split.csv", "r3.csv", "labels.md"]:
        s = os.path.join(a.root, "labels", f)
        if os.path.isfile(s):
            shutil.copy(s, os.path.join(a.out, f))
    for f in ["overlap.csv", "common.csv", "spearman.csv", "e1.txt", "wall.txt"]:
        for m in "AB":
            s = os.path.join(a.root, f"regime-{m}", f)
            if os.path.isfile(s):
                shutil.copy(s, os.path.join(a.out, f"{os.path.splitext(f)[0]}-{m}{os.path.splitext(f)[1]}"))
    # the titration curve: per concept the cells in grid order
    with open(os.path.join(a.out, "curves.md"), "w", encoding="utf-8") as fh:
        fh.write("# TK-1125 trend filter: titration curves (counts per cell and month; a direction, not a verdict)\n\n")
        for kind, d in cc.groupby("kind", sort=False):
            fh.write(f"## {kind}\n\n| cell | skip share A | skip share B | refused A | refused B | unknown A | unknown B | parts a A / b A | parts a B / b B | rise / fall coins A | rise / fall coins B | tier A / B | label |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|\n")
            for _, r in d.iterrows():
                def v(c):
                    x = r.get(c)
                    return "" if x is None or (isinstance(x, float) and np.isnan(x)) else (f"{x:.4f}" if isinstance(x, float) else str(int(x)) if isinstance(x, (np.integer,)) else str(x))
                fh.write(
                    f"| {r['cell']} | {v('refused_share_A')} | {v('refused_share_B')} | {v('refused_A')} | {v('refused_B')} | {v('unknown_A')} | {v('unknown_B')} | {v('a_A')} / {v('b_A')} | {v('a_B')} / {v('b_B')} | {v('r_A')} / {v('f_A')} | {v('r_B')} / {v('f_B')} | {v('tier_A')} / {v('tier_B')} | {v('label')} |\n"
                )
            fh.write("\n")
    print("wrote", a.out)


if __name__ == "__main__":
    main()
