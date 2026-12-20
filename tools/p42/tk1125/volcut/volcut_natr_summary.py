#!/usr/bin/env python3
"""TK-1125 volatility cut-off study: compact README tables from the natr-scan files (glue only).

usage: volcut_natr_summary.py <scan dir> <out dir> [class ...]
Per class and centre: (1) table 1 compact (his four edges and the six bands between them): per form, the three months side by side (Oct . Nov . Dec 1-18) - positions kept / thrown, net $ kept / thrown,
win rate % kept / thrown, month drawdown $ whole / kept (reset to 0 at each month start), S = net $ the cut saves per 30 days in % of D0 = 10 000 $ (median of the 4 phases; negative = the cut loses money);
(2) how many of the 44 forms have S > 0 in 0 / 1 / 2 / 3 months (median phase), the best forms by Z, and the re-deal null (the largest Z of a re-deal, % of D0 per 30 days: median, 95th percentile, maximum of the 1 000 draws).
"""
import csv
import os
import statistics as st
import sys

scan, out = sys.argv[1].rstrip("/"), sys.argv[2].rstrip("/")
CLASSES = sys.argv[3:] or ["i", "open"]
os.makedirs(out, exist_ok=True)
D0 = 10000.0
MON = ["2026-10", "2026-11", "2026-12"]
T1 = [">0.5", ">1", ">1.5", ">2", "<0.5", "<1", "<1.5", "<2", "0.5-1", "0.5-1.5", "0.5-2", "1-1.5", "1-2", "1.5-2"]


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


def pct(v, q):
    v = sorted(v)
    return v[min(len(v) - 1, int(q * len(v)))] if v else float("nan")


for cls in CLASSES:
    det = rd(f"{scan}/forms-detail-{cls}.tsv")
    fm = rd(f"{scan}/forms-{cls}.tsv")
    nl = rd(f"{scan}/null-{cls}.tsv")
    md = []
    for c in sorted({r["centre"] for r in det}):
        md.append(f"\n#### centre {c}, window set {cls}\n")
        md.append("| form | positions kept / thrown (Oct . Nov . Dec) | net $ kept / thrown | win rate % kept / thrown | month drawdown $ whole / kept | S % of D0 per 30 d |")
        md.append("|---|---|---|---|---|---|")
        rows = {}
        for r in det:
            if r["centre"] == c:
                rows.setdefault((r["form"], r["month"]), []).append(r)
        for form in T1:
            col = {k: [] for k in ("pos", "net", "wr", "dd", "s")}
            for m in MON:
                sel = rows.get((form, m), [])
                g = lambda k: med([num(r[k]) for r in sel])
                col["pos"].append(f"{f0(g('kept_n'))} / {f0(g('thrown_n'))}")
                col["net"].append(f"{f0(g('kept_net'))} / {f0(g('thrown_net'))}")
                col["wr"].append(f"{f0(g('kept_wr'))} / {f0(g('thrown_wr'))}")
                col["dd"].append(f"{f0(g('dd_whole'))} / {f0(g('dd_kept'))}")
                col["s"].append(f2(g("S_per30d") / D0 * 100))
            md.append(f"| {form} | {' . '.join(col['pos'])} | {' . '.join(col['net'])} | {' . '.join(col['wr'])} | {' . '.join(col['dd'])} | {' . '.join(col['s'])} |")
        # forms: months with S > 0
        allf = sorted({r["form"] for r in det if r["centre"] == c})
        npos = {}
        for form in allf:
            k = 0
            for m in MON:
                v = med([num(r["S_per30d"]) for r in rows.get((form, m), [])])
                k += int(v > 0)
            npos[form] = k
        dist = [sum(1 for f in allf if npos[f] == k) for k in range(4)]
        fr = [r for r in fm if r["centre"] == c]
        top = sorted(fr, key=lambda r: -num(r["z_med"]))[:5]
        nz = [num(r["null_z"]) / D0 * 100 for r in nl if r["centre"] == c]
        nzp = [num(r["null_zp"]) for r in nl if r["centre"] == c]
        md.append(f"\nForms with S > 0 (median phase) in 0 / 1 / 2 / 3 of the 3 months: {dist[0]} / {dist[1]} / {dist[2]} / {dist[3]} of {len(allf)}. Forms with Z > 0 in all 4 phases: {sum(1 for r in fr if r['a'] == 'true')}. Best by median-phase Z (% of D0 per 30 d): " + "; ".join(f"{r['form']} {f2(num(r['z_med']) / D0 * 100)} (re-deals beaten {r['beat_z_of']} of {len(nz)})" for r in top) + f". Re-deal null of Z (largest over the 44 forms, % of D0 per 30 d): median {f2(st.median(nz))}, 95th percentile {f2(pct(nz, 0.95))}, maximum {f2(max(nz))}; null of Z' (net / drawdown difference): median {f2(st.median(nzp))}, 95th {f2(pct(nzp, 0.95))}.")
        labs = {}
        for r in fr:
            labs[(r["label_loss"], r["label_dd"])] = labs.get((r["label_loss"], r["label_dd"]), 0) + 1
        md.append("Label words (loss / drawdown): " + "; ".join(f"{a} / {b}: {n}" for (a, b), n in labs.items()) + ".")
    with open(f"{out}/summary-{cls}.md", "w", encoding="utf-8", newline="") as f:
        f.write(f"### Window set {cls}\n" + "\n".join(md) + "\n")
    print("summary for", cls)
