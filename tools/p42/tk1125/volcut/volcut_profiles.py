#!/usr/bin/env python3
"""TK-1125 volatility cut-off study, part 3: the one-axis profiles S-A (hour rank N), S-B (1-s range gate, sigma), S-K5 (sigma floor) per centre and window class (glue over the books of `retune run`).

usage: volcut_profiles.py <run root with p-<class>/book.tsv> <levels.tsv> <out dir> [class ...]
Per (class, centre, axis, level): per calendar month (Oct, Nov, Dec 1-18; every figure of a month starts at 0 = the reset) over the 4 phases: positions, net $, win rate, realised drawdown $, and m = the book's
`net_pct30` (% of D0 = 10 000 $ per 30 days); the lowest and the highest phase of m are kept (the band).
What a level throws away against the WIDEST level of its axis (S-A: all = 1000; S-B: gate off; S-K5: 0.01 %): positions, net $ and the win rate of the difference (the levels do not nest: arming changes the fills,
so this is the difference of two books, not a list of removed trades), the worst month (lowest phase of m) and the worst month's drawdown.
Read rules (written before the numbers, design record § 4): a level L «beats» its neighbour N when in 3 of 3 months the LOWEST phase of m(L) is above the HIGHEST phase of m(N); «works better» = beats every
neighbour it has, the curve of the 3-month total (median phase) is single-peaked, the same level in >= 2 of 3 centres, and leave-one-month-out: the level picked on two months (highest sum of the lowest-phase m)
stays in the best third of the levels on the third month, in 3 of 3 folds; D1 (marked drawdown) is `pending run I`. Else «not distinguishable at this step», the widest level stays.
"""
import csv
import math
import os
import statistics as st
import sys

root, levels_path, out = sys.argv[1].rstrip("/"), sys.argv[2], sys.argv[3].rstrip("/")
CLASSES = sys.argv[4:] or ["i", "ii", "iii", "iv", "open"]
os.makedirs(out, exist_ok=True)
MONTHS = ["2026-10", "2026-11", "2026-12"]
MN = {"2026-10": "Oct", "2026-11": "Nov", "2026-12": "Dec 1-18"}
PHASES = ["0", "250", "500", "750"]
D0 = 10000.0
AXN = {"S-A": "hour rank N (top-N by the 3-h NATR; 1000 = all)", "S-B": "1-s range gate, sigma (0 = off)", "S-K5": "sigma floor, share of the price (0.0001 = 0.01 %)"}
WIDEST = {"S-A": "1000", "S-B": "0", "S-K5": "0.0001"}
LEVEL_ORDER = {
    "S-A": ["5", "10", "15", "20", "25", "30", "40", "60", "1000"],
    "S-B": ["0", "1", "1.25", "1.5", "1.75", "2", "2.5", "3", "4"],
    "S-K5": ["0.0001", "0.0002", "0.0004", "0.0008"],
}
CN = {"i": "(i) kept by the stored rules", "ii": "(ii) dropped by the selector only", "iii": "(iii) fewer than 6 known bursts", "iv": "(iv) floor from 2-4 bursts", "open": "the whole open set"}


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader((l for l in f if not l.startswith("#")), delimiter="\t"))


levels = rd(levels_path)
centres = []
for r in levels:
    if r["centre"] not in centres:
        centres.append(r["centre"])
level_cell = {(r["centre"], r["axis"], r["level"]): r["cell"] for r in levels if r["axis"] != "centre"}
centre_cell = {r["centre"]: r["cell"] for r in levels if r["axis"] == "centre"}


def fnum(x):
    return float(x)


def month_stats(book, cell, m):
    v = [book[(cell, ph, m)] for ph in PHASES if (cell, ph, m) in book]
    if len(v) != len(PHASES):
        return None
    mm = [fnum(r["net_pct30"]) for r in v]
    return {
        "n": st.median(int(r["n_pos"]) for r in v),
        "net": st.median(fnum(r["net"]) for r in v),
        "win": st.median(int(r["n_win"]) for r in v),
        "wr": st.median(fnum(r["wr"]) for r in v if r["wr"] != "nan") if any(r["wr"] != "nan" for r in v) else float("nan"),
        "dd": st.median(fnum(r["dd"]) for r in v),
        "ddmax": max(fnum(r["dd"]) for r in v),
        "m_lo": min(mm),
        "m_hi": max(mm),
        "m_med": st.median(mm),
    }


def level_stats(book, cell):
    ms = {m: month_stats(book, cell, m) for m in MONTHS}
    if any(v is None for v in ms.values()):
        return None
    n = sum(v["n"] for v in ms.values())
    return {"m": ms, "n": n, "net": sum(v["net"] for v in ms.values()), "win": sum(v["win"] for v in ms.values()), "tot_med": sum(v["m_med"] for v in ms.values())}


def beats(a, b):
    return all(a["m"][m]["m_lo"] > b["m"][m]["m_hi"] for m in MONTHS)


def single_peaked(curve):
    k = max(range(len(curve)), key=lambda i: curve[i])
    up = all(curve[i] <= curve[i + 1] for i in range(k))
    dn = all(curve[i] >= curve[i + 1] for i in range(k, len(curve) - 1))
    return up and dn


def lomo_ok(lv, order, pick):
    """leave one month out: the level picked on two months must be in the best third of the levels on the third, for each of the 3 folds"""
    third = math.ceil(len(order) / 3)
    for out_m in MONTHS:
        two = [m for m in MONTHS if m != out_m]
        sc = {x: sum(lv[x]["m"][m]["m_lo"] for m in two) for x in order}
        if max(sc, key=lambda x: sc[x]) != pick:
            return False
        rk = sorted(order, key=lambda x: -lv[x]["m"][out_m]["m_lo"])
        if pick not in rk[:third]:
            return False
    return True


def f(x, fmt="{:.1f}"):
    return "" if x != x else fmt.format(x)


md_all = {}
sumrows = []
label_rows = []
for c in CLASSES:
    bp = f"{root}/p-{c}/book.tsv"
    if not os.path.exists(bp):
        continue
    book = {(r["cell"], r["part"], r["block"]): r for r in rd(bp)}
    for ax, order in LEVEL_ORDER.items():
        lines = md_all.setdefault((c, ax), [])
        lines.append(f"\n### Class {CN[c]}: axis {ax}, {AXN[ax]}\n")
        picks = {}  # centre -> (best-beats levels, lomo, single-peaked)
        for cen in centres:
            lv = {}
            for x in order:
                s = level_stats(book, level_cell[(cen, ax, x)])
                if s is None:
                    lv = None
                    break
                lv[x] = s
            if lv is None:
                lines.append(f"\n{cen}: a cell of this axis has no complete rows in the book (not run)\n")
                continue
            wide = lv[WIDEST[ax]]
            lines.append(f"\n**{cen}** (cell {centre_cell[cen]} = the centre, m = % of D0 = 10 000 $ per 30 days, lowest ... highest of the 4 phases; positions | net $ | win rate % | drawdown $ per month, median phase; the last columns: against the widest level `{WIDEST[ax]}`)\n")
            head = ["level"] + [f"{MN[m]} m" for m in MONTHS] + [f"{MN[m]}: n \\| net $ \\| wr % \\| dd $" for m in MONTHS] + ["worst month m (lowest phase)", "Σ positions", "Σ net $", "Δ positions vs widest", "Δ net $ vs widest", "win rate of the difference %"]
            lines.append("| " + " | ".join(head) + " |")
            lines.append("|" + "---|" * len(head))
            for x in order:
                s = lv[x]
                dn, dnet, dw = wide["n"] - s["n"], wide["net"] - s["net"], wide["win"] - s["win"]
                wrd = 100.0 * dw / dn if dn > 0 else float("nan")
                worst = min(s["m"][m]["m_lo"] for m in MONTHS)
                row = [x]
                row += [f"{s['m'][m]['m_lo']:.2f} … {s['m'][m]['m_hi']:.2f}" for m in MONTHS]
                row += [f"{s['m'][m]['n']:g} \\| {s['m'][m]['net']:.0f} \\| {f(s['m'][m]['wr'])} \\| {s['m'][m]['dd']:.0f}" for m in MONTHS]
                row += [f"{worst:.2f}", f"{s['n']:g}", f"{s['net']:.0f}", f"{dn:g}", f"{dnet:.0f}", f(wrd)]
                lines.append("| " + " | ".join(row) + " |")
                sumrows.append([c, cen, ax, x] + [f"{s['m'][m][k]:.4g}" for m in MONTHS for k in ("n", "net", "wr", "dd", "m_lo", "m_hi")] + [f"{s['n']:g}", f"{s['net']:.2f}", f"{worst:.4f}", f"{dn:g}", f"{dnet:.2f}", f(wrd, "{:.2f}")])
            wins = []
            for i, x in enumerate(order):
                nb = [order[j] for j in (i - 1, i + 1) if 0 <= j < len(order)]
                if all(beats(lv[x], lv[y]) for y in nb):
                    wins.append(x)
            curve = [lv[x]["tot_med"] for x in order]
            sp = single_peaked(curve)
            picks[cen] = (wins, {x: lomo_ok(lv, order, x) for x in wins}, sp)
            lines.append(f"\nread rules, {cen}: beats every neighbour in 3 of 3 months: {', '.join(wins) if wins else 'none'}; curve single-peaked: {'yes' if sp else 'no'}; leave-one-month-out 3 of 3 folds: {', '.join(f'{x} {v}' for x, v in picks[cen][1].items()) if wins else '-'}\n")
        if picks:
            agg = {}
            for cen, (wins, lo, sp) in picks.items():
                for x in wins:
                    if sp and lo[x]:
                        agg[x] = agg.get(x, 0) + 1
            good = [x for x, k in agg.items() if k >= 2]
            lab = ("works better at " + ", ".join(good) + f" (axis {ax}; D1 pending run I)") if good else "not distinguishable at this step; the widest level stays"
            lines.append(f"\n**Label, class {c}, {ax}: {lab}** (centres that pass all three tests per level: {agg if agg else 'none'}).\n")
            label_rows.append([c, ax, lab, str(agg)])
for (c, ax), lines in md_all.items():
    with open(f"{out}/profile-{c}-{ax}.md", "w", encoding="utf-8", newline="") as fh:
        fh.write("\n".join(lines) + "\n")
head = ["class", "centre", "axis", "level"] + [f"{MN[m]}_{k}" for m in MONTHS for k in ("n", "net", "wr", "dd", "m_lo", "m_hi")] + ["sum_n", "sum_net", "worst_month_m", "dn_vs_widest", "dnet_vs_widest", "wr_diff"]
with open(f"{out}/profiles.tsv", "w", encoding="utf-8", newline="") as fh:
    fh.write("\t".join(head) + "\n")
    for r in sumrows:
        fh.write("\t".join(str(x) for x in r) + "\n")
with open(f"{out}/profile-labels.tsv", "w", encoding="utf-8", newline="") as fh:
    fh.write("class\taxis\tlabel\tcentres_passing\n")
    for r in label_rows:
        fh.write("\t".join(r) + "\n")
print(f"{len(sumrows)} level rows, {len(label_rows)} labels; files in {out}")
