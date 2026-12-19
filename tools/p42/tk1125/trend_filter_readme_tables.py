#!/usr/bin/env python3
"""TK-1125 trend filter: the markdown tables of the README from the files of `trend_filter_tables.py` (counts by part and month, never a bare average). Glue only.
usage: trend_filter_readme_tables.py RUN_DIR > tables.md"""
import sys
import pandas as pd

T = sys.argv[1].rstrip("/") + "/"
bp = pd.read_csv(T + "by-part.csv")
cells = pd.read_csv(T + "cells.csv")
r3 = pd.read_csv(T + "r3.csv")
split = pd.read_csv(T + "split.csv")
picks = list(split.cell)
bp["pos"] = bp.m_obs > 0
bp["above"] = bp.m_obs > bp.bar_p
bp["belowC"] = bp.m_obs < bp.c_lo
bp["ddb"] = bp.dd_obs < bp.base_dd
bp["ddn"] = bp.dd_obs < bp.dd_lo
g = bp.groupby(["cell", "month"]).agg(pos=("pos", "sum"), above=("above", "sum"), belowC=("belowC", "sum"), ddb=("ddb", "sum"), ddn=("ddn", "sum"), unm=("unmatched", "sum"), ref=("refused", "sum"), mmin=("m_obs", "min"), mmed=("m_obs", "median"), mmax=("m_obs", "max")).reset_index()
w = g.pivot(index="cell", columns="month")
w.columns = [f"{a}_{b}" for a, b in w.columns]
w = w.reset_index().merge(cells, on="cell")
base = lambda s: s.split(" ")[0]
w["lab"] = w.label.map(base)
out = []
# 1. per concept
out.append("| concept | cells | empty | T0 | TC | T1–T3 / TX | cells with the money change below the R2 p5 in ≥ 6 of 8 parts, A / B | cells with the money change > 0 in ≥ 6 of 8 parts, A / B | cells with all 8 parts R2-size-matched, A / B | skip share of fills, min – max over cells, A / B |")
out.append("|---|---|---|---|---|---|---|---|---|---|")
for k, d in w.groupby("kind", sort=False):
    f = lambda c: int(c.sum())
    out.append(f"| {k} | {len(d)} | {(d.lab=='empty').sum()} | {(d.lab=='T0').sum()} | {(d.lab=='TC').sum()} | {d.lab.isin(['T1','T2','T3','TX']).sum()} | {f(d.belowC_A>=6)} / {f(d.belowC_B>=6)} | {f(d.pos_A>=6)} / {f(d.pos_B>=6)} | {f(d.unm_A==0)} / {f(d.unm_B==0)} | {d.refused_share_A.min():.3f} – {d.refused_share_A.max():.3f} / {d.refused_share_B.min():.3f} – {d.refused_share_B.max():.3f} |")
t = w
out.append(f"| all | {len(t)} | {(t.lab=='empty').sum()} | {(t.lab=='T0').sum()} | {(t.lab=='TC').sum()} | {t.lab.isin(['T1','T2','T3','TX']).sum()} | {int((t.belowC_A>=6).sum())} / {int((t.belowC_B>=6).sum())} | {int((t.pos_A>=6).sum())} / {int((t.pos_B>=6).sum())} | {int((t.unm_A==0).sum())} / {int((t.unm_B==0).sum())} | |")
out.append("")
# 2. the ten picks
out.append("Month A (14.10 – 13.11.2026), the ten month-B picks (the registered best cell of each concept):\n")
hdr = "| cell | label | refused fills, parts A / B | skip share A / B | parts: m_p > 0 | m_p above the bar (a_M) | m_p below R2 p5 | size-unmatched | drawdown below the base's | …below the nulls' p5 (b_M) | rise / fall coins | R3 parts beaten (R3b) |"
for m, M in (("A", "A"), ("B", "B")):
    out.append(f"**Month {m}** (8 parts; counts of parts of 8)\n")
    out.append("| cell | label | refused fills (sum of parts) | skip share | parts m_p > 0 | parts above the bar (a) | parts below R2 p5 | parts size-unmatched | parts drawdown < base | parts drawdown < nulls' p5 (b) | m_p min / median / max (pp) | rise / fall coins | with / against trend refused | R3 parts beaten | R3b parts beaten |")
    out.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for c in picks:
        r = w[w.cell == c].iloc[0]
        a = r3[(r3.cell == c) & (r3.month == m)]
        g3 = a[a.comparator == "R3"].parts_beating
        g3b = a[a.comparator == "R3b"].parts_beating
        out.append(f"| {c} | {r.label} | {int(r['ref_'+m])} | {r['refused_share_'+m]:.3f} | {int(r['pos_'+m])} | {int(r['above_'+m])} | {int(r['belowC_'+m])} | {int(r['unm_'+m])} | {int(r['ddb_'+m])} | {int(r['ddn_'+m])} | {r['mmin_'+m]:.2f} / {r['mmed_'+m]:.2f} / {r['mmax_'+m]:.2f} | {int(r['r_'+m])} / {int(r['f_'+m])} | {int(r['with_trend_'+m])} / {int(r['against_trend_'+m])} | {int(g3.iloc[0]) if len(g3) else '–'} | {int(g3b.iloc[0]) if len(g3b) else '–'} |")
    out.append("")
sys.stdout.write("\n".join(out) + "\n")
