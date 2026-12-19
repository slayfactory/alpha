#!/usr/bin/env python3
"""TK-1125 trend filter: the table fragments of the final README (labels under R1 + R4, the two T1 cells with their coins, C8 / C8q against the controls, the 11 cells above the R1 bar, the C4 split, the per-fill table, the checks). Glue only: every number is read from the stored files of `run/` and `run/checks/`; nothing is walked, no average is printed (counts, medians with their parts, min / max).
usage: trend_filter_final_tables.py RUN_DIR > readme-fragments.md      (fragments start with a line `@@name`)"""
import sys
import pandas as pd

R = sys.argv[1].rstrip("/") + "/"
K = R + "checks/"
lab = pd.read_csv(R + "labels.csv")
r4 = pd.read_csv(R + "r4.csv")
bp = pd.read_csv(R + "by-part.csv")
bq = pd.read_csv(R + "r4-by-part.csv")
cells = pd.read_csv(R + "cells.csv")
split = pd.read_csv(R + "split.csv")
r3 = pd.read_csv(R + "r3.csv")
coin = {m: pd.read_csv(R + f"by-coin-{m}.csv") for m in "AB"}
T1 = ["c4-w240-y90-e50", "c4-w240-y80-e50"]
out = []


def frag(name):
    out.append(f"@@{name}")


def md(rows, cols):
    out.append("| " + " | ".join(cols) + " |")
    out.append("|" + "---|" * len(cols))
    for r in rows:
        out.append("| " + " | ".join(str(r[c]) for c in cols) + " |")
    out.append("")


def sgn(x, d=2):
    return f"{x:+.{d}f}"


def usd(x):
    return f"{x:+,.0f}".replace(",", " ")


# part-level table: the observed money change, the three controls, the unmatched flag
p = bp.merge(bq[["cell", "part", "r4_p5", "r4_p95", "r1_p5"]], on=["cell", "part"])
p["pos"] = p.m_obs > 0
p["a_r1"] = p.m_obs > p.r1_p95
p["a_r4"] = p.m_obs > p.r4_p95
p["a_both"] = p.m_obs > p[["r1_p95", "r4_p95"]].max(axis=1)
p["b_r4"] = p.m_obs < p.r4_p5
p["b_r1"] = p.m_obs < p.r1_p5
p["b_r2"] = p.m_obs < p.c_lo

# 1. the labels by concept, registered against R1 + R4, with the support of the registered TC cells
frag("labels_by_concept")
j = lab[["cell", "concept", "label"]].merge(r4[["cell", "L4", "support_A", "support_B"]], on="cell")
j["reg"] = j.label.str.split(" ").str[0]
rank = {"C-R4": 3, "C-R1only": 2, "C-R2only": 1, "notC": 0}
j["sup"] = [max((a, b), key=lambda s: rank[s]) for a, b in zip(j.support_A, j.support_B)]
rows = []
for c, d in j.groupby("concept", sort=False):
    tc = d[d.reg == "TC"]
    rows.append({"concept": c, "cells": len(d),
                 "registered T0 / TC / empty": f"{(d.reg == 'T0').sum()} / {(d.reg == 'TC').sum()} / {(d.reg == 'empty').sum()}",
                 "under R1 + R4: T0 / TC / T1 / empty": f"{(d.L4 == 'T0').sum()} / {(d.L4 == 'TC').sum()} / {(d.L4 == 'T1').sum()} / {(d.L4 == 'empty').sum()}",
                 "support of the registered TC cells: C-R4 / C-R1 only / C-R2 only": f"{(tc.sup == 'C-R4').sum()} / {(tc.sup == 'C-R1only').sum()} / {(tc.sup == 'C-R2only').sum()}"})
d = j
tc = d[d.reg == "TC"]
rows.append({"concept": "all", "cells": len(d),
             "registered T0 / TC / empty": f"{(d.reg == 'T0').sum()} / {(d.reg == 'TC').sum()} / {(d.reg == 'empty').sum()}",
             "under R1 + R4: T0 / TC / T1 / empty": f"{(d.L4 == 'T0').sum()} / {(d.L4 == 'TC').sum()} / {(d.L4 == 'T1').sum()} / {(d.L4 == 'empty').sum()}",
             "support of the registered TC cells: C-R4 / C-R1 only / C-R2 only": f"{(tc.sup == 'C-R4').sum()} / {(tc.sup == 'C-R1only').sum()} / {(tc.sup == 'C-R2only').sum()}"})
md(rows, list(rows[0]))
chg = j[(j.reg != j.L4)]
out.append(f"Cells whose label differs: {len(chg)} ({', '.join(f'{a} → {b}: {n}' for (a, b), n in chg.groupby(['reg', 'L4']).size().items())}).\n")

# 2. why: the tails of the three controls against the observed money change, per cell-part with >= 1 refused fill
frag("control_tails")
q = p[p.refused > 0]
n = len(q)
rows = [
    {"control": "R2 (registered: the cell's own regime runs re-placed at random starts)", "cell-parts where R2's refused-fill p50 < half the cell's count": f"{int(q.unmatched.sum())} of {n}", "cell-parts with the control's p95 of m_p < 0": f"{int((q.r2_p95 < 0).sum())} of {n}", "cell-parts with m_p below the control's p5": f"{int(q.b_r2.sum())} of {n}"},
    {"control": "R1 (same count, fill by fill)", "cell-parts where R2's refused-fill p50 < half the cell's count": "0 (count kept)", "cell-parts with the control's p95 of m_p < 0": f"{int((q.r1_p95 < 0).sum())} of {n}", "cell-parts with m_p below the control's p5": f"{int(q.b_r1.sum())} of {n}"},
    {"control": "R4 (same count, circular shift in the coin's fill order)", "cell-parts where R2's refused-fill p50 < half the cell's count": "0 (count kept)", "cell-parts with the control's p95 of m_p < 0": f"{int((q.r4_p95 < 0).sum())} of {n}", "cell-parts with m_p below the control's p5": f"{int(q.b_r4.sum())} of {n}"},
]
md(rows, list(rows[0]))

# 2b. the cells that stay TC under R1 + R4
frag("tc12")
t = r4[r4.L4 == "TC"]
rows = []
for _, r in t.iterrows():
    cc = cells[cells.cell == r.cell].iloc[0]
    rows.append({"cell": r.cell, "skip share A / B": f"{cc.refused_share_A:.2f} / {cc.refused_share_B:.2f}", "z16 R1 / R4": f"{r.z16_r1:.2f} / {r.z16_r4:.2f}",
                 "A: parts below R1 / R4 / R2 p5": f"{int(r.c_r1_A)} / {int(r.c_r4_A)} / {int(r.c_r2_A)}", "A support": r.support_A,
                 "B: parts below R1 / R4 / R2 p5": f"{int(r.c_r1_B)} / {int(r.c_r4_B)} / {int(r.c_r2_B)}", "B support": r.support_B})
md(rows, list(rows[0]))

# 3. the two T1 cells: per month, counts of parts
frag("t1_cells")
rows = []
for c in T1:
    for m in "AB":
        d = p[(p.cell == c) & (p.month == m)]
        bc = coin[m]
        bc = bc[(bc.cell == c) & (bc.refused_sum > 0)]
        cl = bc.coin_class.value_counts()
        rr = r4[r4.cell == c].iloc[0]
        assert int(d.a_both.sum()) == int(rr[f"a_{m}"]), (c, m)
        assert cl.get("rise", 0) == int(rr[f"r_{m}"]) and cl.get("fall", 0) == int(rr[f"f_{m}"]), (c, m)
        cc = cells[cells.cell == c].iloc[0]
        rows.append({"cell": c, "month": m, "refused fills (sum of 8 parts)": int(d.refused.sum()), "skip share": f"{cc[f'refused_share_{m}']:.3f}",
                     "coins touched": len(bc), "rise / fall / mixed coins": f"{cl.get('rise', 0)} / {cl.get('fall', 0)} / {cl.get('mixed', 0)}",
                     "parts m_p > 0": int(d.pos.sum()), "parts above R1 p95": int(d.a_r1.sum()), "parts above R4 p95": int(d.a_r4.sum()),
                     "parts above both (a_M)": int(d.a_both.sum()), "parts below R4 p5": int(d.b_r4.sum()), "parts R2-unmatched": int(d.unmatched.sum()),
                     "distinct m_p values in the 8 parts": d.m_obs.round(6).nunique(),
                     "m_p min / median / max (pp)": f"{sgn(d.m_obs.min())} / {sgn(d.m_obs.median())} / {sgn(d.m_obs.max())}",
                     "tier under R1 + R4": rr[f"tier_{m}"]})
md(rows, list(rows[0]))
rows = []
for c in T1:
    rr = r4[r4.cell == c].iloc[0]
    d = p[p.cell == c]
    rows.append({"cell": c, "label registered": lab[lab.cell == c].label.iloc[0], "label under R1 + R4": rr.L4, "z16 on R1": f"{rr.z16_r1:.2f}", "z16 on R4": f"{rr.z16_r4:.2f}",
                 "best-of-94 bar R1 / R4": f"{rr.bar94_r1:.2f} / {rr.bar94_r4:.2f}", "R2's refused-fill p50 = 0 in parts": f"{int((d.r2_ref_p50 == 0).sum())} of 16", "R2-unmatched parts": f"{int(d.unmatched.sum())} of 16"})
md(rows, list(rows[0]))

# 4. the two T1 cells: per coin in % of the coin's capital
for c in T1:
    for m in "AB":
        frag(f"t1_coins_{c}_{m}")
        bc = coin[m]
        bc = bc[(bc.cell == c) & (bc.refused_sum > 0)].sort_values("d_usd_sum", ascending=False)
        rows = []
        for _, r in bc.iterrows():
            rows.append({"coin": r.sym, "parts with a refusal": f"{int(r.parts_refused)} of {int(r.parts)}", "refused fills (sum of parts)": int(r.refused_sum),
                         "base net % (median of parts)": f"{r.base_net_pct_med:+.2f}", "cell net %": f"{r.cell_net_pct_med:+.2f}",
                         "Δ net pp min / median / max": f"{sgn(r.dnet_pp_min)} / {sgn(r.dnet_pp_med)} / {sgn(r.dnet_pp_max)}",
                         "parts up ≥ 1 pp / down ≤ −1 pp": f"{int(r.parts_up)} / {int(r.parts_down)}", "class": r.coin_class, "Δ$ (sum of parts)": usd(r.d_usd_sum)})
        md(rows, list(rows[0]))

frag("t1_carry")
rows = []
for c in T1:
    for m in "AB":
        bc = coin[m]
        bc = bc[(bc.cell == c) & (bc.refused_sum > 0)].sort_values("d_usd_sum", ascending=False)
        tot = bc.d_usd_sum.sum()
        top = bc.head(2)
        rows.append({"cell": c, "month": m, "coins touched": len(bc), "coins with Δ$ > 0 / < 0 / = 0": f"{(bc.d_usd_sum > 0).sum()} / {(bc.d_usd_sum < 0).sum()} / {(bc.d_usd_sum == 0).sum()}",
                     "Δ$ of the coins above zero / below zero": f"{usd(bc[bc.d_usd_sum > 0].d_usd_sum.sum())} / {usd(bc[bc.d_usd_sum < 0].d_usd_sum.sum())}",
                     "Δ$ all coins": usd(tot), "the two largest coins": f"{', '.join(top.sym)}: {usd(top.d_usd_sum.sum())}",
                     "refused fills of the two largest / all (sum of 8 parts)": f"{int(top.refused_sum.sum())} / {int(bc.refused_sum.sum())}"})
md(rows, list(rows[0]))

frag("t1_qb")
qb = pd.read_csv(R + "t1-qusdt-b2usdt-by-part.csv")
md([{"part": r.part, "QUSDT fills / refused": f"{r.qusdt_fills} / {r.qusdt_refused}", "B2USDT fills / refused": f"{r.b2usdt_fills} / {r.b2usdt_refused}"} for r in qb.itertuples()], ["part", "QUSDT fills / refused", "B2USDT fills / refused"])
r2 = qb[qb.part.str.contains("r2")]
out.append(f"QUSDT: {int(qb.qusdt_refused.min())} – {int(qb.qusdt_refused.max())} refused fills in each part, sum of the 8 parts {int(qb.qusdt_refused.sum())}, sum of the four R2-base phases {int(r2.qusdt_refused.sum())} (the R3-base parts lie inside them, so at most {int(r2.qusdt_refused.sum())} distinct fills); B2USDT: {int(qb.b2usdt_refused.min())} – {int(qb.b2usdt_refused.max())} per part, sum {int(qb.b2usdt_refused.sum())}, at most {int(r2.b2usdt_refused.sum())} distinct. The same counts stand for y80 and y90 (`regime-B/<part>/gate-<cell>.csv` on srv).\n")

# 5. C8 / C8q, the owner's keep set, against the controls
frag("c8_cells")
rows = []
for _, r in r4[r4.concept.isin(["C8", "C8q"])].iterrows():
    cc = cells[cells.cell == r.cell].iloc[0]
    d = p[p.cell == r.cell]
    rows.append({"cell": r.cell, "skip share A / B": f"{cc.refused_share_A:.2f} / {cc.refused_share_B:.2f}",
                 "z16 R1": f"{r.z16_r1:.2f}", "z16 R4": f"{r.z16_r4:.2f}",
                 "A: parts below R1 / R4 / R2 p5": f"{int(r.c_r1_A)} / {int(r.c_r4_A)} / {int(r.c_r2_A)}", "A support": r.support_A,
                 "B: parts below R1 / R4 / R2 p5": f"{int(r.c_r1_B)} / {int(r.c_r4_B)} / {int(r.c_r2_B)}", "B support": r.support_B,
                 "R2 matched parts A / B (of 8)": f"{int(r.matched_A)} / {int(r.matched_B)}",
                 "parts m_p > 0 A / B": f"{int(d[d.month == 'A'].pos.sum())} / {int(d[d.month == 'B'].pos.sum())}"})
md(rows, list(rows[0]))
cc8 = r4[r4.concept.isin(["C8", "C8q"])]
out.append(f"Counts over the 16 cells: z16 on R1 below −3.03 in {int((cc8.z16_r1 < -3.028235).sum())}, on R4 below −3.35 in {int((cc8.z16_r4 < -3.346161).sum())}; cell-months C-R4: A {int((cc8.support_A == 'C-R4').sum())}, B {int((cc8.support_B == 'C-R4').sum())}; C-R1 only: A {int((cc8.support_A == 'C-R1only').sum())}, B {int((cc8.support_B == 'C-R1only').sum())}; C-R2 only: A {int((cc8.support_A == 'C-R2only').sum())}, B {int((cc8.support_B == 'C-R2only').sum())}; not C: A {int((cc8.support_A == 'notC').sum())}, B {int((cc8.support_B == 'notC').sum())}; cells with z16 on R1 inside ±1: {int((cc8.z16_r1.abs() < 1).sum())}.\n")

frag("c8_picks")
pf = pd.concat([pd.read_csv(K + f"perfill-{m}.csv").assign(month=m) for m in "AB"], ignore_index=True)
pf["ref_bps_sum"] = pf.ref_bps_per_fill.fillna(0) * pf.ref_fills
pf["kept_bps_sum"] = pf.kept_bps_per_fill.fillna(0) * pf.kept_fills
rows = []
for c in ["c8-w240-q70-s1", "c8q-w240-q70-s1"]:
    rr = r4[r4.cell == c].iloc[0]
    row = {"pick": c, "z16 R1 / R4": f"{rr.z16_r1:.2f} / {rr.z16_r4:.2f}"}
    for m in "AB":
        d = p[(p.cell == c) & (p.month == m)]
        t = r3[(r3.cell == c) & (r3.month == m) & (r3.comparator == "R3")].iloc[0]
        row[f"{m}: parts m_p > 0 / above both bars / below R4 p5"] = f"{int(d.pos.sum())} / {int(d.a_both.sum())} / {int(d.b_r4.sum())}"
        row[f"{m}: R3 beaten"] = f"{int(t.parts_beating)} of {int(t.parts_compared)}"
    rows.append(row)
md(rows, list(rows[0]))

# 6. the 11 cells above the R1 best-of-94 bar
frag("above_r1_bar")
a = r4[r4.above_r1 & (r4.L4 != "empty")].sort_values("z16_r1", ascending=False)
rows = []
for _, r in a.iterrows():
    cc = cells[cells.cell == r.cell].iloc[0]
    d = p[p.cell == r.cell]
    word = "above both size-matched bars: a direction, not an effect" if r.above_r4 else "not decided (above the R1 bar, not above the R4 bar)"
    rows.append({"cell": r.cell, "label registered": lab[lab.cell == r.cell].label.iloc[0], "L4": r.L4, "z16 R1": f"{r.z16_r1:.2f}", "z16 R4": f"{r.z16_r4:.2f}", "reading (PS-1425 item 4)": word,
                 "skip share A / B": f"{cc.refused_share_A:.3f} / {cc.refused_share_B:.3f}",
                 "refused fills A / B (sum of parts)": f"{int(d[d.month == 'A'].refused.sum())} / {int(d[d.month == 'B'].refused.sum())}",
                 "parts m_p > 0 A / B": f"{int(d[d.month == 'A'].pos.sum())} / {int(d[d.month == 'B'].pos.sum())}",
                 "m_p median A / B (pp)": f"{sgn(d[d.month == 'A'].m_obs.median())} / {sgn(d[d.month == 'B'].m_obs.median())}"})
md(rows, list(rows[0]))
out.append(f"Cells above the R1 bar 3.03: {len(a)}; above the R4 bar 3.35 as well: {int(a.above_r4.sum())}.\n")

# 7. the C4 split
frag("split")
rows = []
for _, r in split.iterrows():
    rows.append({"concept": r.concept, "pick (month B)": r.cell, "z_B R1 / R2": f"{r.z_B_r1:.2f} / {r.z_B_r2:.2f}", "z_A R1 / R2": f"{r.z_A_r1:.2f} / {r.z_A_r2:.2f}",
                 "best-of-10 bar R1 / R2": f"{r.bar_A_r1:.2f} / {r.bar_A_r2:.2f}", "sign of m equal A and B": r.m_A_sign_equals_m_B, "passes": r.passes})
md(rows, list(rows[0]))

# 8. per fill
frag("perfill")
g = pf.groupby(["month", "cell"]).agg(coins=("coin", "nunique"), refused=("ref_fills", "sum"), kept=("kept_fills", "sum"), ref_bps=("ref_bps_sum", "sum"), kept_bps=("kept_bps_sum", "sum"), ref_usd=("ref_net_usd", "sum"), kept_usd=("kept_net_usd", "sum")).reset_index()
c = pf.groupby(["month", "cell", "coin"]).agg(r_n=("ref_fills", "sum"), r_b=("ref_bps_sum", "sum"), k_n=("kept_fills", "sum"), k_b=("kept_bps_sum", "sum")).reset_index()
c = c[(c.r_n > 0) & (c.k_n > 0)]
c["diff"] = c.k_b / c.k_n - c.r_b / c.r_n
h = c.groupby(["month", "cell"]).agg(both=("coin", "count"), richer=("diff", lambda x: int((x > 0).sum())), med=("diff", "median")).reset_index()
g = g.merge(h, on=["month", "cell"])
order = {x: i for i, x in enumerate(split.cell)}
g["o"] = g.cell.map(order)
g = g.sort_values(["month", "o"])
rows = []
for _, r in g.iterrows():
    rows.append({"month": r.month, "cell": r.cell, "refused / kept fills (sum of 8 parts)": f"{int(r.refused)} / {int(r.kept)}",
                 "net bps per refused / kept fill": f"{r.ref_bps / r.refused:+.1f} / {r.kept_bps / r.kept:+.1f}",
                 "coins with both sets": int(r.both), "coins where kept is richer": f"{int(r.richer)} of {int(r.both)}",
                 "kept − refused per coin, median (bps)": f"{r.med:+.1f}", "net $ of the refused / kept fills": f"{usd(r.ref_usd)} / {usd(r.kept_usd)}"})
md(rows, list(rows[0]))

# 9. the checks, from the stored outputs
frag("checks")
rows = []
for m in "AB":
    e2 = pd.read_csv(K + f"e2-{m}.csv")
    rows.append({"check": f"E2 {m}", "counts": f"{len(e2)} parts: rows equal {int(e2.rows_equal.sum())}, cells equal {int(e2.cells_equal.sum())}, `m.f64` of the non-empty coins equal {int(e2.m_equal_nonempty_coins.sum())}; {int(e2.fills.sum())} fills, {int(e2.refused.sum())} refused at the 25th-percentile `natf` floor"})
for m in "AB":
    e3 = pd.read_csv(K + f"e3-{m}.csv")
    rows.append({"check": f"E3 {m}", "counts": f"{len(e3)} part-draws (3 picks × 3 R1 draws × 8 parts), {int(e3.coins.sum())} coin-parts, {int(e3.removed_fills.sum())} removed fills: money over a cent {int(e3.money_over_cent.sum())}, drawdown over a cent {int(e3.dd_over_cent.sum())}"})
for m in "AB":
    e4 = pd.read_csv(K + f"e4-{m}.csv")
    rows.append({"check": f"E4 {m}", "counts": f"{len(e4)} cell-parts (10 picks × 8), {int(e4.coins.sum())} coin-cells over a cent: {int(e4.coins_over_cent.sum())}"})
e5 = pd.concat([pd.read_csv(K + f"e5-{m}.csv") for m in "AB"], ignore_index=True)
ld = pd.read_csv(K + "labels-dec.csv")
pk = lab[lab.cell.isin(split.cell)][["cell", "tier_A", "tier_B"]].merge(ld[["cell", "tier_A", "tier_B"]], on="cell", suffixes=("_p", "_d"))
same = int(((pk.tier_A_p == pk.tier_A_d) & (pk.tier_B_p == pk.tier_B_d)).sum())
rows.append({"check": "E5 (both months)", "counts": f"{int(e5.fills.sum())} fill-readings (94 cells × 16 parts): refused at the print second {int(e5.refused_print.sum())}, at the decision second {int(e5.refused_decision.sum())}, print only {int(e5.print_only.sum())}, decision only {int(e5.decision_only.sum())}: differ {int(e5.print_only.sum() + e5.decision_only.sum())} ({(e5.print_only.sum() + e5.decision_only.sum()) / e5.fills.sum():.5f}); tiers of the picks equal in {same} of {len(pk)}"})
e7 = pd.concat([pd.read_csv(K + f"e7-{m}.csv") for m in "AB"], ignore_index=True)
e7 = e7[e7.cell.isin(["c7c-w240-q30", "c8-w240-q70-s1", "c8q-w240-q70-s1"])]
rows.append({"check": "E7 (C7c / C8 / C8q picks, both months)", "counts": f"{int(e7.fills.sum())} fill-readings: S_W = 0 in {int(e7.s_zero.sum())} ({e7.s_zero.sum() / e7.fills.sum():.3f}), S_W ≥ s in {int(e7.s_ge.sum())} ({e7.s_ge.sum() / e7.fills.sum():.3f}), between {int(e7.s_between.sum())}, unknown {int(e7.unknown.sum())} ({e7.unknown.sum() / e7.fills.sum():.3f})"})
e7all = pd.concat([pd.read_csv(K + f"e7-{m}.csv") for m in "AB"], ignore_index=True)
e7all = e7all[e7all.cell.str.startswith(("c7c-", "c8-", "c8q-"))]
rows.append({"check": "E7 (all 22 C7c / C8 / C8q cells, both months)", "counts": f"{int(e7all.fills.sum())} cell-fill readings: S_W = 0 in {e7all.s_zero.sum() / e7all.fills.sum():.3f}, S_W ≥ s in {e7all.s_ge.sum() / e7all.fills.sum():.3f}, between {e7all.s_between.sum() / e7all.fills.sum():.3f}, unknown {e7all.unknown.sum() / e7all.fills.sum():.3f} (the W = 240, s = 1 picks alone are in the row above)"})
rs = pd.concat([pd.read_csv(K + f"r3short-{m}-{x}.csv").assign(mode=x, month=m) for m in "AB" for x in ("r3", "r3b")], ignore_index=True)
rows.append({"check": "r3-short", "counts": f"{int(rs.coin_parts.sum())} coin-parts with a refusal (r3 A {int(rs[(rs['mode'] == 'r3') & (rs.month == 'A')].coin_parts.sum())}, B {int(rs[(rs['mode'] == 'r3') & (rs.month == 'B')].coin_parts.sum())}; r3b A {int(rs[(rs['mode'] == 'r3b') & (rs.month == 'A')].coin_parts.sum())}, B {int(rs[(rs['mode'] == 'r3b') & (rs.month == 'B')].coin_parts.sum())}): short {int(rs.short.sum())}, missing fills {int(rs.missing_fills.sum())}"})
md(rows, ["check", "counts"])

print("\n".join(out))
