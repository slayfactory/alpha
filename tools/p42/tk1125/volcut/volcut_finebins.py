#!/usr/bin/env python3
"""TK-1125 volatility cut-off study, FINE bins (owner's order after the step-0 FIX; Chronicle amendment (id in the output header), registered BEFORE this was run): the money of the positions per NATR3 bin of a fixed fine step. A LABEL table; it changes no rule, drops nothing, runs no engine.

usage: volcut_finebins.py <run root with l-<class>/positions.tsv> <out dir> <cell>=<name> [...]     e.g. 1000=hbest 2000=hr7 3000=ctrl1
NATR3 = the 3-h one-minute ruler at the decision second of the position's FIRST FILL (`positions.tsv` natr3_pct). Bins, in % of the price (lower, upper], fixed before any money was read, never merged or moved:
  <= 0.25 | (0.25, 0.5] | (0.5, 0.75] | (0.75, 1] | (1, 1.25] | (1.25, 1.5] | (1.5, 1.75] | (1.75, 2] | (2, 2.25] | (2.25, 2.5] | (2.5, 2.75] | (2.75, 3] | > 3 (13 bins; step 0.25) | unknown (NaN).
Per (centre, class i / open, calendar month = the block of the position, phase 0 / 250 / 500 / 750, bin): positions, net $, net as % of D0 (10 000 $) per 30 days (block days 31 / 30 / 18), net $ per position, win rate,
the worst position $, coin-days (coin x UTC day of the ENTRY), the coin-day with the largest |net| in the bin: its net $ and its net as % of the bin's net (n/a when |bin net| < 1 $).
Cells print median over the 4 phases [min - max]. Cumulative lines: for each threshold X (3, 2.75, 2.5, ... , 0.25) the positions and the net $ of ALL positions with NATR3 > X = the book KEPT by his form «> X» (the notation of this study: «> X» keeps NATR3 above X and throws NATR3 <= X),
month by month, from the top bin down; beside it the THROWN part (total minus kept, per phase; added after the correction PS-1436, a complement, no new information).
"""
import collections
import csv
import os
import statistics as st
import sys

root, out = sys.argv[1].rstrip("/"), sys.argv[2].rstrip("/")
CELLS = dict(a.split("=", 1) for a in sys.argv[3:])
os.makedirs(out, exist_ok=True)
EDGES = [round(0.25 * i, 2) for i in range(1, 13)]  # 0.25, 0.5, ... 3.0 (owner: «по 025 считай»)
assert EDGES[0] == 0.25 and EDGES[1] == 0.5 and EDGES[-1] == 3.0 and len(EDGES) == 12
NB = len(EDGES) + 1  # bins 0 .. 12 (12 = > 3), 13 = unknown
BINS = [f"<= {EDGES[0]:g}"] + [f"({a:g}, {b:g}]" for a, b in zip(EDGES, EDGES[1:])] + [f"> {EDGES[-1]:g}", "unknown"]
assert len(BINS) == 14 and BINS[0] == "<= 0.25" and BINS[1] == "(0.25, 0.5]" and BINS[11] == "(2.75, 3]" and BINS[12] == "> 3"
UNK = len(EDGES) + 1
MONTHS = ["2026-10", "2026-11", "2026-12"]
MN = {"2026-10": "Oct", "2026-11": "Nov", "2026-12": "Dec 1-18"}
DAYS = {"2026-10": 31, "2026-11": 30, "2026-12": 18}
PHASES = ["0", "250", "500", "750"]
CLASSES = ["i", "open"]
D0 = 10000.0


def bin_of(x):
    if x != x:
        return UNK
    for i, e in enumerate(EDGES):
        if x <= e:
            return i
    return len(EDGES)


def rd(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader((l for l in f if not l.startswith("#")), delimiter="\t"))


def med(v):
    v = [x for x in v if x == x]
    return (st.median(v), min(v), max(v)) if v else None


def cell(m, fmt):
    if m is None:
        return ""
    return f"{fmt.format(m[0])} [{fmt.format(m[1])} - {fmt.format(m[2])}]"


def phase_stats(rows, days):
    """rows = [(coin, day, usd)] of one (phase, month, bin)"""
    n = len(rows)
    if n == 0:
        return dict(n=0, net=0.0, pct=0.0, per=float("nan"), win=float("nan"), worst=float("nan"), cd=0, top=float("nan"), topsh=float("nan"))
    net = sum(u for _, _, u in rows)
    cd = collections.defaultdict(float)
    for c, d, u in rows:
        cd[(c, d)] += u
    top = cd[max(cd, key=lambda k: abs(cd[k]))]
    return dict(n=n, net=net, pct=100.0 * net / D0 * 30.0 / days, per=net / n, win=100.0 * sum(1 for _, _, u in rows if u > 0) / n, worst=min(u for _, _, u in rows), cd=len(cd),
                top=top, topsh=(100.0 * top / net if abs(net) >= 1.0 else float("nan")))


COLS = [("positions", "n", "{:.0f}"), ("net $", "net", "{:.0f}"), ("net % of D0 per 30 d", "pct", "{:.1f}"), ("net $ per position", "per", "{:.1f}"), ("win rate %", "win", "{:.0f}"),
        ("worst position $", "worst", "{:.0f}"), ("coin-days", "cd", "{:.0f}"), ("top coin-day net $", "top", "{:.0f}"), ("top coin-day, % of the bin's net", "topsh", "{:.0f}")]
md, cum_md, cum_rows = [], [], []
chk, chk_lines = [0, 0], []
AMEND = os.environ.get("AMEND", "PS-1435")
md.append(f"# TK-1125 vol-cut: NATR money per FINE bin (label table; Chronicle amendment {AMEND}; no engine, no rule, nothing dropped)\n")
md.append("NATR3 at the decision second of the first fill, % of the price; bin = (lower, upper]; month = the block of the position; median over the 4 phases [min - max]; D0 = 10 000 $; net % of D0 per 30 days uses the block days 31 / 30 / 18; coin-day = coin x UTC day of the entry; top coin-day = the coin-day with the largest |net| in the bin, its net as % of the bin's net (can exceed 100 % or be negative; n/a when |bin net| < 1 $).\n")
cum_md.append("# TK-1125 vol-cut: cumulative net from the top bin down. «> X» = his form: KEEPS positions with NATR3 > X, THROWS NATR3 <= X. Per threshold: the KEPT book (positions and net $ with NATR3 > X) and the THROWN part (the rest); median over the 4 phases [min - max]. A thrown net > 0 = the form loses that money. The kept part is as registered in PS-1435; its label in PS-1435 («what a cut would throw») is corrected by PS-1436; the thrown part is the complement, added after the correction.\n")
for cls in CLASSES:
    pos = rd(f"{root}/l-{cls}/positions.tsv")
    bkp = f"{root}/l-{cls}/book.tsv"
    book = {(r["cell"], r["part"], r["block"]): int(r["n_pos"]) for r in rd(bkp)} if os.path.exists(bkp) else {}
    for cid, name in CELLS.items():
        mine = [r for r in pos if r["cell"] == cid]
        for m in MONTHS:
            res = {}  # (phase, bin) -> stats ; cum (phase, k) -> (n, net)
            cumv = {}
            for ph in PHASES:
                by = [[] for _ in range(NB + 1)]
                for r in mine:
                    if r["phase"] == ph and r["block"] == m:
                        by[bin_of(float(r["natr3_pct"]))].append((r["coin"], int(r["t_in"]) // 86400000, float(r["usd"])))
                for b in range(NB + 1):
                    res[(ph, b)] = phase_stats(by[b], DAYS[m])
                chk[0] += 1
                tot = sum(len(x) for x in by)
                if tot != sum(1 for r in mine if r["phase"] == ph and r["block"] == m) or ((cid, ph, m) in book and book[(cid, ph, m)] != tot):
                    chk[1] += 1
                    chk_lines.append(f"MISMATCH class {cls} cell {cid} phase {ph} {m}: bins {tot}, dump {sum(1 for r in mine if r['phase'] == ph and r['block'] == m)}, book {book.get((cid, ph, m))}")
                n = net = 0
                tn = sum(res[(ph, b)]["n"] for b in range(NB + 1))
                tnet = sum(res[(ph, b)]["net"] for b in range(NB + 1))
                for k in range(len(EDGES), 0, -1):  # bin index k = the bin above edge k-1: the form «> EDGES[k-1]» KEEPS bins k .. 12 and throws the rest
                    n += res[(ph, k)]["n"]
                    net += res[(ph, k)]["net"]
                    cumv[(ph, k)] = (n, net, tn - n, tnet - net)
            md.append(f"\n## {name}, class {cls}, {MN[m]} ({DAYS[m]} days): positions {sum(res[('0', b)]['n'] for b in range(NB + 1))} in phase 0\n")
            md.append("| NATR3 bin (% of the price) | " + " | ".join(c[0] for c in COLS) + " |")
            md.append("|---|" + "---|" * len(COLS))
            for b in range(NB + 1):
                cells = []
                for _, key, fmt in COLS:
                    v = [res[(ph, b)][key] for ph in PHASES]
                    if key in ("n", "net", "pct", "cd"):
                        mm = med(v)
                    else:
                        mm = med([x for x, ph in zip(v, PHASES) if res[(ph, b)]["n"] > 0])
                    cells.append(cell(mm, fmt))
                thin = " (thin: median phase < 10 positions)" if st.median([res[(ph, b)]["n"] for ph in PHASES]) < 10 else ""
                md.append(f"| {BINS[b]}{thin} | " + " | ".join(cells) + " |")
            # cumulative line
            parts = []
            for k in range(len(EDGES), 0, -1):
                nn = med([cumv[(ph, k)][0] for ph in PHASES])
                nt = med([cumv[(ph, k)][1] for ph in PHASES])
                tn_ = med([cumv[(ph, k)][2] for ph in PHASES])
                tt_ = med([cumv[(ph, k)][3] for ph in PHASES])
                parts.append(f"> {EDGES[k - 1]:g}: kept {nn[0]:.0f} pos {nt[0]:+.0f} $ [{nt[1]:+.0f} .. {nt[2]:+.0f}], thrown {tn_[0]:.0f} pos {tt_[0]:+.0f} $ [{tt_[1]:+.0f} .. {tt_[2]:+.0f}]")
                cum_rows.append([name, cls, m, f"{EDGES[k - 1]:g}", f"{nn[0]:.1f}", f"{nt[0]:.2f}", f"{nt[1]:.2f}", f"{nt[2]:.2f}", f"{tn_[0]:.1f}", f"{tt_[0]:.2f}", f"{tt_[1]:.2f}", f"{tt_[2]:.2f}"])
            cum_md.append(f"\n**{name}, class {cls}, {MN[m]}:** " + " · ".join(parts))
md.insert(1, f"\nCHECK: the bins add to the dump's positions (and to the engine book's n_pos) in {chk[0] - chk[1]} of {chk[0]} (class, centre, month, phase) cells; mismatches {chk[1]}." + "".join("\n" + x for x in chk_lines[:20]))
with open(f"{out}/fine-bins.md", "w", encoding="utf-8", newline="") as f:
    f.write("\n".join(md) + "\n")
with open(f"{out}/fine-cum.md", "w", encoding="utf-8", newline="") as f:
    f.write("\n".join(cum_md) + "\n")
with open(f"{out}/fine-cum.tsv", "w", encoding="utf-8", newline="") as f:
    f.write("centre\tclass\tmonth\tabove_x\tkept_positions_median\tkept_net_median\tkept_net_min\tkept_net_max\tthrown_positions_median\tthrown_net_median\tthrown_net_min\tthrown_net_max\n")
    for r in cum_rows:
        f.write("\t".join(str(x) for x in r) + "\n")
print(f"files in {out}: fine-bins.md fine-cum.md fine-cum.tsv; check cells {chk[0]}, mismatches {chk[1]}")
