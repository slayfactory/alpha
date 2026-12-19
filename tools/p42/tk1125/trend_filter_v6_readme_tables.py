#!/usr/bin/env python3
"""TK-1125 trend filter v6: the README tables (SPEC-v8.md § 7 step 5: counts and dollars per cell, per month, per coin; never an average).

Glue only: every label is decided by `alpha-wick regimechoice`; this reads its files and the files of `trend_filter_tables.py`.
usage: trend_filter_v6_readme_tables.py --root /data/tk1125/trend-filter-v6 --out DIR
  reads  ROOT/choice/choice-{cells,parts,z,split,bars}.csv, ROOT/run-tables/{cells.csv,by-coin-A.csv,by-coin-B.csv}, ROOT/twins/twins-{A,B}.csv, ROOT/a3/r4-pair-cells.csv
  writes OUT/cells-v6.csv (one line per cell), OUT/concepts.md, OUT/near.md, OUT/picks-by-coin.md, OUT/twins.md
"""
import argparse
import os

import numpy as np
import pandas as pd


def f(x, d=2):
    return "" if x is None or (isinstance(x, float) and np.isnan(x)) else f"{x:.{d}f}"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    R, O = a.root, a.out
    os.makedirs(O, exist_ok=True)
    cc = pd.read_csv(os.path.join(R, "choice", "choice-cells.csv"))
    pt = pd.read_csv(os.path.join(R, "choice", "choice-parts.csv"))
    z = pd.read_csv(os.path.join(R, "choice", "choice-z.csv"))
    sp = pd.read_csv(os.path.join(R, "choice", "choice-split.csv"))
    ce = pd.read_csv(os.path.join(R, "run-tables", "cells.csv"))
    bc = {m: pd.read_csv(os.path.join(R, "run-tables", f"by-coin-{m}.csv")) for m in "AB"}
    tw = {m: pd.read_csv(os.path.join(R, "twins", f"twins-{m}.csv")) for m in "AB"}
    pr = pd.read_csv(os.path.join(R, "a3", "r4-pair-cells.csv"))

    # per part rows: month from the label
    pt["month"] = pt.part.str[0]
    rows = []
    for cell, g in pt.groupby("cell", sort=False):
        r = {"cell": cell}
        for m in "AB":
            h = g[g.month == m]
            r[f"refused_{m}"] = int(h.refused.sum())
            r[f"parts_money_pos_{m}"] = int((h.m_obs > 0).sum())
            r[f"money_min_{m}"] = h.m_obs.min()
            r[f"money_max_{m}"] = h.m_obs.max()
            r[f"coins_touched_{m}"] = int(h.coins_touched_month.iloc[0])
            r[f"rise_{m}"] = int(h.rise_month.iloc[0])
            r[f"fall_{m}"] = int(h.fall_month.iloc[0])
            r[f"mixed_{m}"] = int(h.mixed_month.iloc[0])
        rows.append(r)
    pm = pd.DataFrame(rows)
    # $ by coin class (by-coin files): sum of the dollar change of the rising / falling / mixed coins
    usd = []
    for m in "AB":
        b = bc[m]
        g = b.groupby(["cell", "coin_class"]).d_usd_sum.sum().unstack(fill_value=0.0)
        for c in ["rise", "fall", "mixed", "untouched"]:
            if c not in g:
                g[c] = 0.0
        g = g.rename(columns={c: f"usd_{c}_{m}" for c in g.columns})
        usd.append(g)
    ud = pd.concat(usd, axis=1).reset_index()
    # z over the choices: the max and the count above zero, per control
    zz = z.groupby("cell", sort=False).agg(z_r1_max=("z_r1", "max"), z_r4_max=("z_r4", "max"), choices_z_r1_pos=("z_r1", lambda s: int((s > 0).sum())), choices_z_r4_pos=("z_r4", lambda s: int((s > 0).sum()))).reset_index()
    # twins: v5 twin of a cell in either month (J >= 0.8, no empty set)
    def twin_of(m):
        t = tw[m]
        t = t[(t.jaccard >= 0.8) & (~t["empty"].astype(bool))]
        return t.sort_values(["v6_cell", "jaccard"], ascending=[True, False]).groupby("v6_cell").first()[["v5_cell", "jaccard"]]
    ta, tb = twin_of("A"), twin_of("B")
    twin = {}
    for c in cc.cell:
        best = None
        for m, t in (("A", ta), ("B", tb)):
            if c in t.index and (best is None or t.loc[c, "jaccard"] > best[1]):
                best = (t.loc[c, "v5_cell"], t.loc[c, "jaccard"], m)
        twin[c] = f"{best[0]} (J {best[1]:.2f}, month {best[2]})" if best else ""
    cc["twin_of_v5"] = cc.cell.map(twin)
    out = (
        cc.merge(ce[["cell", "fills_A", "fills_B", "unknown_A", "unknown_B", "refused_share_A", "refused_share_B"]], on="cell")
        .merge(pm, on="cell")
        .merge(ud, on="cell", how="left")
        .merge(zz, on="cell")
        .merge(pr[["cell", "n_above_r1", "n_above_r4", "n_both"]], on="cell", how="left")
    )
    out.round(4).to_csv(os.path.join(O, "cells-v6.csv"), index=False)

    # concepts: per concept the cells counted and the labels, the pick of month B and its numbers
    L = []
    L.append("| concept | cells | V1 | VC | V0 | empty | VU | choices above both bars (max over cells) | pick (month B) | k B / k A | above in A | money A / B (pp, pooled) |")
    L.append("|---|---:|---:|---:|---:|---:|---:|---:|---|---|---:|---|")
    for con, g in out.groupby("concept", sort=False):
        p = sp[sp.concept == con]
        pk = p.iloc[0] if len(p) else None
        n = lambda l: int((g.l4 == l).sum())
        L.append(
            f"| {con} | {len(g)} | {n('V1')} | {n('VC')} | {n('V0')} | {n('empty')} | {n('VU')} | {int(g.above_87.max())} | "
            + (f"`{pk.pick}` | {int(pk.k_B)} / {int(pk.k_A)} | {int(pk.above_A)} | {f(pk.money_A_pp)} / {f(pk.money_B_pp)} |" if pk is not None else " | | | |")
        )
    open(os.path.join(O, "concepts.md"), "w", encoding="utf-8").write("\n".join(L) + "\n")

    # the nearest cells: by the largest z over the choices (R1 and R4), with the money counts of the 8 parts per month
    near = out.assign(zmin=np.minimum(out.z_r1_max, out.z_r4_max)).sort_values("zmin", ascending=False).head(10)
    L = ["| cell | max z R1 / R4 over the 8 choices (bars 3.2 - 3.9) | choices with z > 0 R1 / R4 | refused fills A / B | refused share A / B | parts with money > 0 A / B (of 8) | money min .. max per part A (pp) | B (pp) | label |", "|---|---|---|---|---|---|---|---|---|"]
    for _, r in near.iterrows():
        L.append(
            f"| `{r.cell}` | {f(r.z_r1_max)} / {f(r.z_r4_max)} | {int(r.choices_z_r1_pos)} / {int(r.choices_z_r4_pos)} | {int(r.refused_A)} / {int(r.refused_B)} | {f(r.refused_share_A, 3)} / {f(r.refused_share_B, 3)} | "
            f"{int(r.parts_money_pos_A)} / {int(r.parts_money_pos_B)} | {f(r.money_min_A)} .. {f(r.money_max_A)} | {f(r.money_min_B)} .. {f(r.money_max_B)} | {r.l4} |"
        )
    open(os.path.join(O, "near.md"), "w", encoding="utf-8").write("\n".join(L) + "\n")

    # per coin, for the picks: the coin classes with counts and the dollar change; top coins by dollars each way
    L = []
    picks = list(sp.pick)
    for p in picks:
        c = cc[cc.cell == p].iloc[0]
        o = out[out.cell == p].iloc[0]
        L.append(f"### `{p}` ({c.concept}; label {c.l4}; k {int(c.k)}; choices above both bars {int(c.above_87)})\n")
        L.append("| month | fills | refused (share) | unknown | coins touched | rise / fall / mixed coins | $ of rising coins | $ of falling coins | $ of mixed coins |")
        L.append("|---|---:|---:|---:|---:|---|---:|---:|---:|")
        for m in "AB":
            L.append(
                f"| {m} | {int(o[f'fills_{m}'])} | {int(o[f'refused_{m}'])} ({f(o[f'refused_share_{m}'], 3)}) | {int(o[f'unknown_{m}'])} | {int(o[f'coins_touched_{m}'])} | "
                f"{int(o[f'rise_{m}'])} / {int(o[f'fall_{m}'])} / {int(o[f'mixed_{m}'])} | {f(o[f'usd_rise_{m}'])} | {f(o[f'usd_fall_{m}'])} | {f(o[f'usd_mixed_{m}'])} |"
            )
        L.append("")
        for m in "AB":
            b = bc[m][bc[m].cell == p]
            b = b[b.refused_sum > 0]
            top = b.sort_values("d_usd_sum", ascending=False)
            L.append(f"Month {m}, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — " + "; ".join(f"{r.sym} {r.d_usd_sum:+.1f} $ ({int(r.fills_sum)} / {int(r.refused_sum)}, {r.coin_class})" for _, r in top.head(3).iterrows()) + "; worst 3 — " + "; ".join(f"{r.sym} {r.d_usd_sum:+.1f} $ ({int(r.fills_sum)} / {int(r.refused_sum)}, {r.coin_class})" for _, r in top.tail(3).iloc[::-1].iterrows()) + ".\n")
    open(os.path.join(O, "picks-by-coin.md"), "w", encoding="utf-8").write("\n".join(L) + "\n")

    # twins
    L = ["| v6 cell | v5 twin (largest J) | month |", "|---|---|---|"]
    for c, t in twin.items():
        if t:
            L.append(f"| `{c}` | {t} | |")
    open(os.path.join(O, "twins.md"), "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("cells", len(out), "twins", sum(1 for t in twin.values() if t))


if __name__ == "__main__":
    main()
