#!/usr/bin/env python3
"""TK-1125 volatility cut-off study: markdown tables 1 and 3 from the files `alpha-wickentry retune natr-scan` wrote (glue only, no engine arithmetic).

usage: volcut_natr_tables.py <scan dir with forms-detail-<class>.tsv, forms-<class>.tsv, floor-<class>.tsv, null-<class>.tsv, engine-<class>.tsv> <out dir> [class ...]
Table 1 (always): the owner's four edges 0.5 / 1 / 1.5 / 2 % of the price, the forms «>e», «<e» and the six bands between them, per centre, class and calendar month (month figures start at 0):
positions kept / thrown, net $ kept / thrown, win rate kept / thrown (%), month drawdown whole / kept ($), S = money the cut saves, per 30 days, in % of D0 = 10 000 $ (median phase, lowest .. highest phase).
Table 3: the 44 forms a centre: Z (lowest month of S, % of D0 per 30 days) per phase, median phase, Z' median, re-deal count (of 1 000), neighbours, rules a - f, the label words, «below ruler resolution».
"""
import csv
import os
import statistics as st
import sys

scan, out = sys.argv[1].rstrip("/"), sys.argv[2].rstrip("/")
CLASSES = sys.argv[3:] or ["i", "open", "ii", "iii", "iv"]
os.makedirs(out, exist_ok=True)
D0 = 10000.0
MN = {"2026-10": "Oct", "2026-11": "Nov", "2026-12": "Dec 1-18"}
EDGES4 = ["0.5", "1", "1.5", "2"]
T1 = [f">{e}" for e in EDGES4] + [f"<{e}" for e in EDGES4] + ["0.5-1", "0.5-1.5", "0.5-2", "1-1.5", "1-2", "1.5-2"]


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader((l for l in f if not l.startswith("#")), delimiter="\t"))


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return float("nan")


def med(v):
    v = [x for x in v if x == x]
    return st.median(v) if v else float("nan")


def f0(x):
    return "" if x != x else f"{x:.0f}"


def f1(x):
    return "" if x != x else f"{x:.1f}"


def f2(x):
    return "" if x != x else f"{x:.2f}"


def table1(cls):
    rows = rd(f"{scan}/forms-detail-{cls}.tsv")
    centres = sorted({r["centre"] for r in rows})
    md = [f"## Table 1, class {cls}: his edges 0.5 / 1 / 1.5 / 2 % of the price (NATR3 at the first fill)\n",
          "Units: % of the price; positions = counts; net in $ (D0 = 10 000 $); win rate in % of positions; month drawdown in $ from 0 at each month start; S = $ the cut saves per 30 days, in % of D0, median phase (lowest .. highest phase). Medians over the 4 phases for counts and $.\n"]
    for c in centres:
        md.append(f"\n### centre {c}, class {cls}\n")
        md.append("| form | month | positions kept / thrown | net $ kept / thrown | win rate % kept / thrown | month dd $ whole / kept | S % of D0 per 30 d (low .. high phase) |")
        md.append("|---|---|---|---|---|---|---|")
        for form in T1:
            for m in MN:
                sel = [r for r in rows if r["centre"] == c and r["form"] == form and r["month"] == m]
                if not sel:
                    continue
                g = lambda k: med([num(r[k]) for r in sel])
                s = [num(r["S_per30d"]) / D0 * 100 for r in sel]
                md.append(f"| {form} | {MN[m]} | {f0(g('kept_n'))} / {f0(g('thrown_n'))} | {f0(g('kept_net'))} / {f0(g('thrown_net'))} | {f1(g('kept_wr'))} / {f1(g('thrown_wr'))} | {f0(g('dd_whole'))} / {f0(g('dd_kept'))} | {f2(med(s))} ({f2(min(s))} .. {f2(max(s))}) |")
    open(f"{out}/table1-{cls}.md", "w", encoding="utf-8").write("\n".join(md) + "\n")


def table3(cls):
    rows = rd(f"{scan}/forms-{cls}.tsv")
    md = [f"## Table 3, class {cls}: the 44 forms (Z = the lowest month of S, % of D0 per 30 days; re-deal count = re-deals of 1 000 whose largest median-phase Z is below the form's)\n",
          "Label words are given on class i and the open set only (PS-1434 W); letters a - f are the read rule of PS-1433 Part 1 (a: Z > 0 in 4 of 4 phases; b: re-deal count >= 975; c: one-step neighbours Z > 0; d: >= 2 of 3 centres; e: leave one month out; f: engine cell). `-` = no label on this window set.\n"]
    for c in sorted({r["centre"] for r in rows}):
        md.append(f"\n### centre {c}, class {cls}\n")
        md.append("| form | Z per phase (% of D0 / 30 d) | Z median | Z' median | re-deal Z / Z' (of 1 000) | nbr min Z | a b c d e f | label (loss) | label (drawdown) | ruler |")
        md.append("|---|---|---|---|---|---|---|---|---|---|")
        for r in rows:
            if r["centre"] != c:
                continue
            zs = " / ".join(f2(num(r[f"z_ph{i}"]) / D0 * 100) for i in range(4))
            md.append(f"| {r['form']} | {zs} | {f2(num(r['z_med']) / D0 * 100)} | {f2(num(r['zp_med']))} | {r['beat_z_of']} / {r['beat_zp_of']} | {f2(num(r['nbr_min_z']) / D0 * 100)} | {r['a']} {r['b']} {r['c']} {r['d']} {r['e']} {r['f']} | {r['label_loss']} | {r['label_dd']} | {r.get('below_ruler_resolution', '')} |")
    open(f"{out}/table3-{cls}.md", "w", encoding="utf-8").write("\n".join(md) + "\n")


for c in CLASSES:
    if os.path.exists(f"{scan}/forms-detail-{c}.tsv"):
        table1(c)
        table3(c)
        print("tables for class", c)
