#!/usr/bin/env python3
"""TK-1125 levers item 1: the vessel split of the per-coin fit's -7 155 $ (coin_fit run, stored tables only, no tape): every FILL of the chosen variant of every traded burst window, by vessel x class x rung x exit kind.
Vessels (written before the split, in the vocabulary of VESSELS.md): wins = a position that closed above zero; small minuses = a loss of at most 1 % of the position (5 $ at 500 $); tails = a loss of more than 1 % of the position.
Class = the class of the window's burst (ex post: A pin / B break / C slow, none = the 83 bursts whose extreme lies on the wrong side of the centre). Rung = the depth quantile rung 1 (15 %) .. 5 (85 %). Exit kind = how the position closed.
usage: python vessels.py <attrs.npz> <coin-fit s2 dir> <bursts-traded.csv> <out dir>"""
import os
import sys

import numpy as np
import pandas as pd

import coin_fit as cf
import coin_fit_agg as ag

HOW = {0: "maker at the target", 1: "taker at arming", 2: "time-out taker (600 s)", 3: "end of tape"}
CLS = {0: "A", 1: "B", 2: "C"}
POS = cf.POS


def main(attrs, s2, btr, outd):
    os.makedirs(outd, exist_ok=True)
    A, W, T = ag.load(attrs, s2)
    B = pd.read_csv(btr)
    B = B[(B["kind"] == 0) & (B["fit"] >= 0)].copy()
    fit = B.set_index("w")["fit"]
    cls = B.set_index("w")["cls"]
    sym = B.set_index("w")["sym"]
    w = T[:, 0].astype(int)
    v = T[:, 1].astype(int)
    keep = np.array([(x in fit.index) and (fit[x] == y) for x, y in zip(w, v)])
    F = pd.DataFrame(T[keep], columns=["w", "vid", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre"])
    F["w"] = F["w"].astype(int)
    F["usd"] = F["net"] * POS / 1e4
    F["cls"] = F["w"].map(cls).map(lambda c: CLS.get(int(c), "none") if c == c else "none")
    F["sym"] = F["w"].map(sym)
    F["rung"] = F["rung"].astype(int) + 1
    F["how"] = F["how"].astype(int).map(HOW)
    F["vessel"] = np.where(F["usd"] > 0, "win", np.where(F["usd"] >= -5.0, "small minus", "tail"))
    tot = F["usd"].sum()
    lines = [f"# Vessel split of the per-coin fit (coin_fit run, seen data 12.12.2025 - 13.11.2026; stored tables, measured)\n",
             f"Fills of the chosen variant of the traded burst windows: **{len(F)} fills, {tot:,.0f} $** at 500 $ a position, fees in (the stored fit total is -7 155 $ on 6 856 fills). "
             "Vessels: win = closed above zero; small minus = a loss of at most 1 % of the position (5 $); tail = a loss of more than 1 % of the position.\n"]

    def tab(g, title, idx, cols=None):
        pv = F.pivot_table(index=idx, columns="vessel", values="usd", aggfunc=["count", "sum"], fill_value=0)
        rows = []
        for key in pv.index:
            r = {"": key if isinstance(key, str) else (f"rung {key}" if isinstance(key, (int, np.integer)) else " ".join(map(str, key)))}
            for vs in ("win", "small minus", "tail"):
                r[f"{vs} n"] = int(pv["count"][vs].get(key, 0)) if vs in pv["count"].columns else 0
                r[f"{vs} $"] = float(pv["sum"][vs].get(key, 0)) if vs in pv["sum"].columns else 0.0
            r["all n"] = r["win n"] + r["small minus n"] + r["tail n"]
            r["all $"] = r["win $"] + r["small minus $"] + r["tail $"]
            rows.append(r)
        D = pd.DataFrame(rows)
        tot_row = {"": "all"}
        for c in D.columns[1:]:
            tot_row[c] = D[c].sum()
        D = pd.concat([D, pd.DataFrame([tot_row])], ignore_index=True)
        lines.append(f"\n## {title}\n")
        lines.append(ag.md(D, 0))
        D.to_csv(f"{outd}/{title.split(':')[0].lower().replace(' ', '-')}.csv", index=False)

    tab(F, "T1 by exit kind", "how")
    tab(F, "T2 by class of the burst", "cls")
    tab(F, "T3 by rung depth", "rung")
    F["cls_how"] = F["cls"] + " / " + F["how"]
    tab(F, "T4 class x exit kind", "cls_how")
    F["cls_rung"] = F["cls"] + " / rung " + F["rung"].astype(str)
    tab(F, "T5 class x rung", "cls_rung")
    # windows (the turbo-critic's unit) for reference
    Wg = F.groupby("w").agg(usd=("usd", "sum"), n=("usd", "size"), to=("how", lambda x: int((x == HOW[2]).sum())), cls=("cls", "first"), sym=("sym", "first"))
    Wg["kind"] = np.where(Wg["usd"] > 0, "won window", np.where(Wg["usd"] >= -50, "small window (0 to -50 $)", "tail window (below -50 $)"))
    pv = Wg.groupby(["kind", "cls"]).agg(windows=("usd", "size"), usd=("usd", "sum"), with_timeout=("to", lambda x: int((x > 0).sum()))).reset_index()
    tk = Wg.groupby("kind").agg(windows=("usd", "size"), usd=("usd", "sum"), with_timeout=("to", lambda x: int((x > 0).sum()))).reset_index()
    lines.append("\n## T6 by traded window (a window = one burst's grid, the unit of the turbo-critic count)\n")
    lines.append(ag.md(tk, 0))
    lines.append("\nBy class of the burst:\n")
    lines.append(ag.md(pv, 0))
    tk.to_csv(f"{outd}/t6-windows.csv", index=False)
    pv.to_csv(f"{outd}/t6-windows-by-class.csv", index=False)
    # concentration of each vessel in coins
    cc = []
    for vs in ("win", "small minus", "tail"):
        g = F[F["vessel"] == vs].groupby("sym")["usd"].sum().sort_values(ascending=(vs != "win"))
        cc.append(dict(vessel=vs, coins=len(g), usd=float(g.sum()), best3=", ".join(f"{k} {x:,.0f}" for k, x in g.head(3).items()), best3_share=float(g.head(3).sum() / g.sum()) if g.sum() else np.nan))
    CC = pd.DataFrame(cc)
    lines.append("\n## T7 coins in each vessel (the three coins with the largest $ of the vessel)\n")
    lines.append(ag.md(CC, 2))
    CC.to_csv(f"{outd}/t7-coins.csv", index=False)
    open(f"{outd}/vessels.md", "w", encoding="utf-8").write("\n".join(lines) + "\n")
    F.to_csv(f"{outd}/fills-chosen.csv", index=False)
    print("\n".join(lines))


if __name__ == "__main__":
    main(*sys.argv[1:5])
