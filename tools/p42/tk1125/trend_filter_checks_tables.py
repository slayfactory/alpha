#!/usr/bin/env python3
"""TK-1125 trend filter: the markdown tables of the checks section of the README (E2, E3, E4, E5, E7, r3-short, per-fill table, the R4 reading of amendment A1 / PS-1425, per coin in % of capital). Glue only: every number is read from a CSV that a Rust command wrote.
usage: trend_filter_checks_tables.py RUN_DIR > checks-tables.md      (RUN_DIR = kb/task/TK-1125/trend-filter/run, with the files of `trend_filter_tables.py` and `checks/`)"""
import sys
import pandas as pd

R = sys.argv[1].rstrip("/") + "/"
K = R + "checks/"
lab = pd.read_csv(R + "labels.csv")
split = pd.read_csv(R + "split.csv")
picks = list(split.cell)
out = []


def md(df):
    cols = list(df.columns)
    out.append("| " + " | ".join(cols) + " |")
    out.append("|" + "---|" * len(cols))
    for _, r in df.iterrows():
        out.append("| " + " | ".join("" if (isinstance(v, float) and v != v) else (f"{v:.2f}" if isinstance(v, float) else str(v)) for v in r) + " |")
    out.append("")


def both(name, **kw):
    """the two months of a check file, with a `month` column"""
    fr = []
    for m in "AB":
        d = pd.read_csv(K + f"{name}-{m}.csv", **kw)
        d["month"] = m
        fr.append(d)
    return pd.concat(fr, ignore_index=True)


# E2
try:
    e2 = both("e2")
    out.append("### E2 (lever walk = the same fills dropped from the file and walked plain)")
    g = e2.groupby("month").agg(parts=("part", "count"), fills=("fills", "sum"), refused=("refused", "sum"), rows_equal=("rows_equal", "sum"), m_equal=("m_equal_nonempty_coins", "sum"), cells_equal=("cells_equal", "sum")).reset_index()
    md(g)
except FileNotFoundError:
    out.append("E2: file missing")
# E3
try:
    e3 = both("e3")
    out.append("### E3 (3 R1 draws per part and cell re-walked against the thinned stored rows)")
    g = e3.groupby(["month", "cell"]).agg(part_draws=("part", "count"), coin_parts=("coins", "sum"), removed_fills=("removed_fills", "sum"), money_over_cent=("money_over_cent", "sum"), dd_over_cent=("dd_over_cent", "sum"), money_max_abs=("money_max_abs", "max")).reset_index()
    md(g)
except FileNotFoundError:
    out.append("E3: file missing")
# E4
try:
    e4 = both("e4")
    out.append("### E4 (the picks' kept fills walked as `ctrl-live` and as its `onepos` twin)")
    g = e4.groupby("month").agg(cell_parts=("part", "count"), coins=("coins", "sum"), coins_over_cent=("coins_over_cent", "sum")).reset_index()
    md(g)
except FileNotFoundError:
    out.append("E4: file missing")
# E5 and the labels under both readings
try:
    e5 = both("e5")
    out.append("### E5 (verdict at the print second against the decision second, all 94 cells and 16 parts)")
    pk = e5[e5.cell.isin(picks)].groupby(["month", "cell"]).agg(refused_print=("refused_print", "sum"), refused_decision=("refused_decision", "sum"), print_only=("print_only", "sum"), decision_only=("decision_only", "sum"), fills=("fills", "sum")).reset_index()
    pk["differ_share"] = (pk.print_only + pk.decision_only) / pk.fills
    md(pk)
    tot = e5.agg({"fills": "sum", "refused_print": "sum", "refused_decision": "sum", "print_only": "sum", "decision_only": "sum"})
    out.append(f"All cells: {int(tot.fills)} fill-readings, refused at the print {int(tot.refused_print)}, at the decision {int(tot.refused_decision)}, differ {int(tot.print_only + tot.decision_only)} ({(tot.print_only + tot.decision_only) / tot.fills:.5f} of fills).\n")
    ld = pd.read_csv(R + "checks/labels-dec.csv")
    cmp_ = lab[lab.cell.isin(picks)][["cell", "tier_A", "tier_B", "label"]].merge(ld[["cell", "tier_A", "tier_B", "label"]], on="cell", suffixes=("_print", "_decision"))
    cmp_["same"] = (cmp_.tier_A_print == cmp_.tier_A_decision) & (cmp_.tier_B_print == cmp_.tier_B_decision)
    out.append("Tiers of the ten picks under both readings (the labels of the decision reading carry no best-of-94 / by-chance suffix: only the picks were run):")
    md(cmp_)
except FileNotFoundError as e:
    out.append(f"E5: file missing ({e.filename})")
# E7
try:
    e7 = both("e7")
    out.append("### E7 (share of fills with `S_W >= s` and with `S_W = 0` in C7c / C8 / C8q)")
    g = e7.groupby(["month", "cell"]).agg(fills=("fills", "sum"), unknown=("unknown", "sum"), s_zero=("s_zero", "sum"), s_between=("s_between", "sum"), s_ge=("s_ge", "sum")).reset_index()
    g["share_S0"] = g.s_zero / g.fills
    g["share_S_ge"] = g.s_ge / g.fills
    cs = g[g.cell.isin(picks)]
    md(cs)
    out.append(f"All C7c / C8 / C8q cells: share of fills with S_W = 0 {g.s_zero.sum() / g.fills.sum():.3f}, with S_W >= s {g.s_ge.sum() / g.fills.sum():.3f}, between {g.s_between.sum() / g.fills.sum():.3f}, unknown {g.unknown.sum() / g.fills.sum():.3f}.\n")
except FileNotFoundError:
    out.append("E7: file missing")
# r3-short
try:
    rs = pd.concat([pd.read_csv(K + f"r3short-{m}-{x}.csv").assign(month=m) for m in "AB" for x in ("r3", "r3b")], ignore_index=True)
    out.append("### r3-short (coin-parts where fewer than `n_c` fills have a finite comparator key, so the comparator refused fewer)")
    g = rs.groupby(["mode", "month"]).agg(coin_parts=("coin_parts", "sum"), short=("short", "sum"), missing_fills=("missing_fills", "sum")).reset_index()
    md(g)
except FileNotFoundError:
    out.append("r3-short: file missing")
# per-fill table
try:
    pf = both("perfill")
    out.append("### Per fill: net bps of the REFUSED against the KEPT fills (stored base rows; the picks; both months; spec § 7)")
    pf["ref_bps_sum"] = pf.ref_bps_per_fill.fillna(0) * pf.ref_fills
    pf["kept_bps_sum"] = pf.kept_bps_per_fill.fillna(0) * pf.kept_fills
    g = pf.groupby(["month", "cell"]).agg(coins=("coin", "nunique"), refused=("ref_fills", "sum"), kept=("kept_fills", "sum"), ref_bps=("ref_bps_sum", "sum"), kept_bps=("kept_bps_sum", "sum"), ref_usd=("ref_net_usd", "sum"), kept_usd=("kept_net_usd", "sum")).reset_index()
    g["refused_bps_per_fill"] = g.ref_bps / g.refused
    g["kept_bps_per_fill"] = g.kept_bps / g.kept
    # per coin (pooled over the parts): the coins that have both sets
    c = pf.groupby(["month", "cell", "coin"]).agg(r_n=("ref_fills", "sum"), r_b=("ref_bps_sum", "sum"), k_n=("kept_fills", "sum"), k_b=("kept_bps_sum", "sum")).reset_index()
    c = c[(c.r_n > 0) & (c.k_n > 0)]
    c["diff"] = c.k_b / c.k_n - c.r_b / c.r_n
    h = c.groupby(["month", "cell"]).agg(coins_both=("coin", "count"), kept_richer=("diff", lambda x: int((x > 0).sum())), median_kept_minus_refused_bps=("diff", "median")).reset_index()
    g = g.merge(h, on=["month", "cell"], how="left")
    md(g[["month", "cell", "coins", "refused", "kept", "refused_bps_per_fill", "kept_bps_per_fill", "ref_usd", "kept_usd", "coins_both", "kept_richer", "median_kept_minus_refused_bps"]])
except FileNotFoundError:
    out.append("per-fill: file missing")
# per coin, % of capital, the picks
try:
    out.append("### Per coin, in % of the coin's capital (Δ net, median over the parts of each coin; coins with ≥ 1 refused fill)")
    rows = []
    for m in "AB":
        bc = pd.read_csv(R + f"by-coin-{m}.csv")
        bc = bc[bc.cell.isin(picks) & (bc.refused_sum > 0)]
        for cell, d in bc.groupby("cell"):
            q = d.dnet_pp_med.quantile([0, 0.25, 0.5, 0.75, 1]).round(2).tolist()
            cl = d.coin_class.value_counts()
            rows.append({"cell": cell, "month": m, "coins": len(d), "dnet_pp min / p25 / median / p75 / max": " / ".join(f"{x:+.2f}" for x in q), "rise / fall / mixed": f"{cl.get('rise', 0)} / {cl.get('fall', 0)} / {cl.get('mixed', 0)}", "d_usd": round(d.d_usd_sum.sum())})
    md(pd.DataFrame(rows))
except FileNotFoundError:
    out.append("per coin: file missing")
# R4
try:
    r4 = pd.read_csv(R + "r4.csv")
    m = lab[["cell", "label", "tier_A", "tier_B", "z16_r1", "grid_wide"]].merge(r4, on="cell", suffixes=("", "_r4"))
    out.append("### Amendment A1 (PS-1425): the registered labels read against R4 (size-matched AND clustered)")
    reg = m.label.str.split(" ").str[0]
    out.append(f"Registered labels (PS-1424): {dict(reg.value_counts())}. Labels under R1 + R4 (`L4`): {dict(m.L4.value_counts())}.\n")
    tc = m[reg == "TC"]
    sup = tc.apply(lambda r: "C-R4" if "C-R4" in (r.support_A, r.support_B) else ("C-R1only" if "C-R1only" in (r.support_A, r.support_B) else ("C-R2only" if "C-R2only" in (r.support_A, r.support_B) else "notC")), axis=1)
    tc = tc.assign(support=sup)
    g = tc.groupby(["concept", "support"]).size().unstack(fill_value=0)
    g["TC cells"] = g.sum(axis=1)
    g.loc["all"] = g.sum()
    out.append(f"The {len(tc)} registered TC cells by the support of their C reading (best of the two months: C-R4 > C-R1only > C-R2only):")
    md(g.reset_index())
    cm = m.assign(cm=(m.matched_A >= 6) & (m.c_matched_A >= 6) | (m.matched_B >= 6) & (m.c_matched_B >= 6))
    gm = cm.groupby("concept").agg(cells=("cell", "count"), c_matched_cells=("cm", "sum")).reset_index()
    out.append(f"Matched-only C (≥ 6 matched parts AND m_p below R2 p5 in ≥ 6 of them, in a month): {int(cm.cm.sum())} cells; by concept:")
    md(gm)
    bar1, bar4 = r4.bar94_r1.iloc[0], r4.bar94_r4.iloc[0]
    out.append(f"Best-of-94 bars on the 16-part z: R1 {bar1:.3f} (PS-1424 bar 3.03), R4 {bar4:.3f}.\n")
    up = m[m.above_r1 == True].sort_values("z16_r1", ascending=False)  # noqa: E712
    out.append(f"The {len(up)} cells above the R1 bar, with their R4 z:")
    md(up[["cell", "label", "z16_r1", "z16_r4", "above_r4", "L4"]])
    out.append("The ten picks under R4:")
    pk = m[m.cell.isin(picks)][["cell", "label", "L4", "tier_A", "tier_A_r4", "tier_B", "tier_B_r4", "c_r4_A", "c_r1_A", "c_r2_A", "support_A", "c_r4_B", "c_r1_B", "c_r2_B", "support_B", "z16_r1", "z16_r4", "above_r4"]]
    md(pk)
    ch = m[(reg != m.L4) & (m.L4 != "empty")]
    out.append(f"Cells whose label changes under R1 + R4 ({len(ch)}):")
    md(ch[["cell", "label", "L4"]])
except FileNotFoundError:
    out.append("R4: file missing")
print("\n".join(out))
