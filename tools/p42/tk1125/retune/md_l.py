#!/usr/bin/env python3
"""TK-1125 retune run L: the report `run-l.md` from the TSVs that `alpha-wickentry retune ladder-tables --run l` wrote. FORMAT ONLY: no arithmetic here (В-339): every number is read from a TSV and printed as it stands;
the tables are joins, selections and renames of columns.
usage: md_l.py <ladder-tables dir> <out run-l.md>
"""
import csv
import os
import sys

d = sys.argv[1].rstrip("/") + "/"
out = sys.argv[2]
md = []


def rd(name, required=True):
    p = d + name
    if not os.path.exists(p):
        if required:
            raise SystemExit("missing " + p)
        return None
    with open(p, newline="", encoding="utf-8") as f:
        return [r for r in csv.reader(f, delimiter="\t") if r]


def P(s=""):
    md.append(s)


def table(head, rows):
    P("| " + " | ".join(head) + " |")
    P("|" + "---|" * len(head))
    for r in rows:
        P("| " + " | ".join(r) + " |")
    P("")


def cols(t, names, rename=None):
    h = t[0]
    ix = [h.index(n) for n in names]
    return [(rename or {}).get(n, n) for n in names], [[r[i] for i in ix] for r in t[1:]]


chk = {r[0]: r[1] for r in rd("checks.tsv")[1:]}


def ck(k):
    return next(v for key, v in chk.items() if k in key)


rule = {r[0]: r[1:] for r in rd("rule.tsv")[1:]}
P("# TK-1125 retune run L — the limit-ladder grid past the edges of run K (`ls` up, `lr` down; tune months only, Feb – Jul unread)\n")
P(f"Cells {ck('cells in the edge stage')} (centre re-run 1 + grid 490; {ck('distinct base strings')} distinct base strings; {ck('distinct books')} distinct books; phases × blocks {ck('phases x blocks per cell')}; измерено). "
  "Amendment L-1060 to PS-1432, registered before the run. Axes: `ls` ladder scale, `lk` inner rungs dropped, `ln` rung count (clipped to 12 − `lk`), `lr` spacing (0 = the stored list, r = geometric), `cap` same-side cap (0 = none), `ihs` impulse-extreme stop (off in every cell). "
  "S = the reducer's score (SPEC § 6.2); S_own = S × D0 / peak open; D0 = 10 000 $. Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels; section 3 prints the top books WITH and WITHOUT the rejecting bars. "
  "Every number below comes from `alpha-wickentry retune ladder-tables --run l` (TSV in this directory); a label, not a verdict.\n")

P("## 0. Checks\n")
table(["check", "value"], [[k, v] for k, v in chk.items()])
eq = rd("equality.tsv")
P("The re-run cells against the earlier books, column by column (row 0 = run J's `edge:0` = run K's cell 0; the other rows = run K's cells with the same base string; `S_run_l` is the reducer's S of this run, `S_ref_from_book` is recomputed from the reference book):\n")
table(eq[0], eq[1:])

P("## 1. Which bars reject and which label\n")
b = rd("bars.tsv")
table(["bar", "in this run", "cells failing", "the first 8 by S (cell ids) / note"], b[1:])

P("## 2. The reading rules of L-1060 with run K's best (a label, not a verdict)\n")
table(["item", "value", "detail"], [[k] + v for k, v in rule.items()])

hd = ["rank", "cell", "ls", "lk", "ln", "lr", "cap", "ihs", "S", "lowest block", "band", "peak open $", "peak / D0", "S_own", "rank by S_own", "positions", "net $", "pos/30d min", "labels failing", "gated %"]
P("## 3. The top distinct books by S\n")
P("**WITH the bars: the cells that pass (a), (e), (p)**\n")
t = rd("top-s.tsv")
table(hd, t[1:])
P("**WITHOUT the bars: every cell (В-350); the last column names the bars that reject the cell**\n")
t = rd("top-s-all.tsv")
table(hd[:14] + ["rank by S_own (eligible)"] + hd[15:] + ["rejected by"], t[1:])
P("## 4. The top distinct books by S_own (the cells that pass (a), (e), (p))\n")
t = rd("top-own.tsv")
table(hd, t[1:])

P("## 5. The calendar months of the best books (positions · month % of D0 (lowest … highest phase) · % of the book's own peak open · realised drawdown % of D0 (worst phase))\n")
m = rd("months-top.tsv")
head = ["cell", "S", "S_own", "peak open $", "block", "positions · % of D0 (min … max) · % of own peak · dd % of D0 (worst)"]
rows = []
for r in m[1:]:
    c = dict(zip(m[0], r))
    rows.append([c["cell"], c["S"], c["S_own"], c["peak_open_usd"], c["block"],
                 f"{c['positions_med']} · {c['pct_D0_med']} ({c['pct_D0_min_phase']} … {c['pct_D0_max_phase']}) · {c['pct_own_peak_med']} · {c['dd_real_pct_D0_med']} ({c['dd_real_pct_D0_worst_phase']})"])
table(head, rows)

P("## 6. S and peak / D0 by level of each axis (all cells of the level; S statistics over the eligible cells; peak / D0 over all cells)\n")
lv = rd("levels.tsv")
names = {"ls": "ls (ladder scale)", "lk": "lk (inner rungs dropped)", "ln": "ln (rung count, clipped to 12 − lk)", "lr": "lr (geometric spacing)", "cap": "cap (0 = none)"}
for ax in ["ls", "lr", "lk", "ln", "cap"]:
    P(f"**{names[ax]}**\n")
    sel = [r for r in lv[1:] if r[0] == ax]
    h2, r2 = cols([lv[0]] + sel, ["level", "cells", "eligible", "peak_le_D0", "median_S_elig", "best_S_elig", "best_S_cell", "median_S_own_elig", "best_S_own_elig", "median_peak_over_D0", "min_peak_over_D0"],
                  {"peak_le_D0": "peak ≤ D0", "median_S_elig": "median S", "best_S_elig": "best S", "best_S_cell": "best cell", "median_S_own_elig": "median S_own", "best_S_own_elig": "best S_own",
                   "median_peak_over_D0": "median peak / D0", "min_peak_over_D0": "min peak / D0"})
    table(h2, r2)

P("## 7. The best S at each pair of levels (best S of the cells at the pair (cells at the pair, peak / D0 of that cell); «-» = none)\n")
for name, what in [("ls-lr", "`ls` (rows) × `lr` (columns), the cells that pass (a), (e), (p)"), ("ls-lr-all", "`ls` × `lr`, every cell (WITHOUT the bars)"),
                   ("lk-ln", "`lk` × `ln`, the cells that pass (a), (e), (p)"), ("lk-ln-all", "`lk` × `ln`, every cell (WITHOUT the bars)")]:
    P(f"**{what}**\n")
    pt = rd(f"pair-{name}.tsv")
    table(pt[0], pt[1:])

P("## 8. Which axes are still on an edge (rule 4; the best by S, then the best by S_own; «not varied» = one level)\n")
for f, what in [("edges.tsv", "the best by S"), ("edges-own.tsv", "the best by S_own")]:
    e = rd(f)
    P(f"**{what}**\n")
    table(["centre of the cross", "axis", "range in the grid", "level", "sits at", "one-axis neighbours (level: S / S_own, flags a e p)"], e[1:])

fr = rd("fills-rung.tsv", False)
if fr:
    P("## 9. The dump pass: lots per rung index (mean per phase; rung 0 = the innermost rung used)\n")
    P("**Lots per rung index per phase** (`cell`, the axes, the phases, all lots, then rung 0 … 11):\n")
    table(fr[0], fr[1:])
    P("**Net $ per rung index per phase:**\n")
    fu = rd("fills-rung-usd.tsv")
    table(fu[0], fu[1:])

sp = rd("speed.tsv", False)
P("## 10. Speed\n")
if sp:
    P("Base: run H, 162 s for 241 cells (8 threads, srv). `ratio_to_base` = seconds per cell of this stage ÷ the base seconds per cell; `threads_busy_pct` = CPU seconds ÷ (wall × threads). One engine pass over all cells, 8 threads.\n")
    table(sp[0], sp[1:])

with open(out, "w", encoding="utf-8") as f:
    f.write("\n".join(md) + "\n")
print("ok", out, len(md), "lines")
