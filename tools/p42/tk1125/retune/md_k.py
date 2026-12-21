#!/usr/bin/env python3
"""TK-1125 retune run K: the report `run-k.md` from the TSVs that `alpha-wickentry retune ladder-tables` wrote. FORMAT ONLY: no arithmetic here (В-339, the owner's «На расте вссе пишется?»): every number is read
from a TSV and printed as it stands; the tables are joins, selections and renames of columns.
usage: md_k.py <ladder-tables dir> <out run-k.md> [perf-top.tsv]
"""
import csv
import os
import sys

d = sys.argv[1].rstrip("/") + "/"
out = sys.argv[2]
perf = sys.argv[3] if len(sys.argv) > 3 else None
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
    """the columns `names` of a TSV (first row = header) as (header, rows)"""
    h = t[0]
    ix = [h.index(n) for n in names]
    return [(rename or {}).get(n, n) for n in names], [[r[i] for i in ix] for r in t[1:]]


def kv(t):
    return {r[0]: r[1:] for r in t[1:]}


chk = {r[0]: r[1] for r in rd("checks.tsv")[1:]}


def ck(k):
    return next(v for key, v in chk.items() if k in key)


rule = kv(rd("rule.tsv"))
P("# TK-1125 retune run K — the limit-ladder grid and the impulse-extreme stop around run J's best book (tune months only, Feb – Jul unread)\n")
P(f"Cells {ck('cells in the edge stage')} (centre re-run 1 + one-axis cross 50 + grid 2 940; {ck('distinct base strings')} distinct base strings; {ck('distinct books')} distinct books; "
  f"phases × blocks {ck('phases x blocks per cell')}; измерено). Amendment L-1055 to PS-1432, registered before the run. Axes: `ls` ladder scale, `lk` inner rungs dropped, `ln` rung count, `lr` spacing (0 = the stored list, r = geometric), "
  "`cap` same-side cap (0 = none), `ihs` impulse-extreme stop in % of the price (0 = off). S = the reducer's score (SPEC § 6.2); S_own = S × D0 / peak open; D0 = 10 000 $. "
  "Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels. Every number below comes from `alpha-wickentry retune ladder-tables` (TSV in this directory); a label, not a verdict.\n")

# ---- 0. checks
P("## 0. Checks\n")
table(["check", "value"], [[k, v] for k, v in chk.items()])
eq = rd("equality.tsv")
P("The re-run cells against run J's books, column by column (cells 0 / 1 / 4 of run K = run J's `edge:0` / `edge:15` / `edge:23`):\n")
table(eq[0], eq[1:])

# ---- 1. bars
P("## 1. Which bars reject and which label\n")
b = rd("bars.tsv")
table(["bar", "in this run", "cells failing", "the first 8 by S (cell ids) / note"], b[1:])

# ---- 2. the reading rules
P("## 2. The reading rules of L-1049 with run J's best (the amendment L-1055; a label, not a verdict)\n")
table(["item", "value", "detail"], [[k] + v for k, v in rule.items()])

# ---- 3. top books
hd = ["rank", "cell", "ls", "lk", "ln", "lr", "cap", "ihs", "S", "lowest block", "band", "peak open $", "peak / D0", "S_own", "rank by S_own", "positions", "net $", "pos/30d min", "labels failing", "gated %"]
P("## 3. The top distinct books by S among the cells that pass (a), (e), (p)\n")
t = rd("top-s.tsv")
table(hd, t[1:])
P("## 4. The top distinct books by S_own (the same cells)\n")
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

# ---- 6. S by level of each axis
P("## 6. S by level of each axis (all cells of the level; S statistics over the eligible cells; peak / D0 over all cells; the gated share = rung-seconds refused by the stop gate, % of the visits)\n")
lv = rd("levels.tsv")
names = {"ls": "ls (ladder scale)", "lk": "lk (inner rungs dropped)", "ln": "ln (rung count, clipped to 12 − lk)", "lr": "lr (spacing; 0 = the stored list)", "cap": "cap (0 = none)", "ihs": "ihs (stop %, 0 = off)"}
for ax in ["ls", "lk", "ln", "lr", "cap", "ihs"]:
    P(f"**{names[ax]}**\n")
    sel = [r for r in lv[1:] if r[0] == ax]
    h2, r2 = cols([lv[0]] + sel, ["level", "cells", "eligible", "peak_le_D0", "median_S_elig", "best_S_elig", "best_S_cell", "median_S_own_elig", "best_S_own_elig", "median_peak_over_D0", "min_peak_over_D0", "median_gated_pct"],
                  {"peak_le_D0": "peak ≤ D0", "median_S_elig": "median S", "best_S_elig": "best S", "best_S_cell": "best cell", "median_S_own_elig": "median S_own", "best_S_own_elig": "best S_own",
                   "median_peak_over_D0": "median peak / D0", "min_peak_over_D0": "min peak / D0", "median_gated_pct": "gated %"})
    table(h2, r2)

# ---- 7. by stop level
P("## 7. The stop: S by level of each ladder axis and by stop level (median S over the eligible cells · number of eligible cells · median gated share %)\n")
lb = rd("levels-by-ihs.tsv")
ih = sorted({r[2] for r in lb[1:]}, key=float)
for ax in ["ls", "lk", "ln", "lr", "cap"]:
    P(f"**{names[ax]}**\n")
    levels = []
    for r in lb[1:]:
        if r[0] == ax and r[1] not in levels:
            levels.append(r[1])
    rows = []
    for level in levels:
        row = [level]
        for h in ih:
            c = next(dict(zip(lb[0], r)) for r in lb[1:] if r[0] == ax and r[1] == level and r[2] == h)
            row.append(f"{c['median_S_elig'] or '—'} · {c['eligible']} of {c['cells']} · {c['median_gated_pct'] or '—'}")
        rows.append(row)
    table(["level"] + [f"ihs {h}" for h in ih], rows)
P("The stop against its own twin (the same ladder, the stop off):\n")
sp = rd("stop-pairs.tsv")
table(["ihs", "pairs with a stop-off twin", "both eligible", "median ΔS", "median ΔS_own", "ΔS above 0", "ΔS above the larger band", "only the stop cell eligible", "only the stop-off cell eligible", "median Δ peak / D0", "median gated %"], sp[1:])

# ---- 8. edges
P("## 8. Does the best by S sit at an edge of this run's levels (rule 4)\n")
e = rd("edges.tsv")
table(["centre of the cross", "axis", "range in the grid", "level", "sits at", "one-axis neighbours (level: S / S_own, flags a e p)"], e[1:])

# ---- 9. the dump pass
fr = rd("fills-rung.tsv", False)
if fr:
    P("## 9. The dump pass: lots per rung index (mean per phase; rung 0 = the innermost rung used) and the stop exits\n")
    P("**Lots per rung index per phase** (`cell`, the axes, the phases, all lots, then rung 0 … 11):\n")
    table(fr[0], fr[1:])
    P("**Net $ per rung index per phase:**\n")
    fu = rd("fills-rung-usd.tsv")
    table(fu[0], fu[1:])
    P("**Stop exits (`how` 4) per cell** (per phase; `how` 0 maker centre exit, 1 taker at arrival, 3 end of the tape, 4 the stop; the stopped positions = positions with at least one stop lot):\n")
    st = rd("stops.tsv")
    table(st[0], st[1:])

# ---- speed
sp = rd("speed.tsv", False)
P("## 10. Speed\n")
if sp:
    P("Base: run H, 162 s for 241 cells (8 threads, srv). `ratio_to_base` = seconds per cell of this stage ÷ the base seconds per cell; `threads_busy_pct` = CPU seconds ÷ (wall × threads). One engine pass over all cells, 8 threads, contexts reused as in runs H / J.\n")
    table(sp[0], sp[1:])
if perf and os.path.exists(perf):
    with open(perf, newline="", encoding="utf-8") as f:
        pt = [r for r in csv.reader(f, delimiter="\t") if r]
    P("`perf record -g` of the engine during the run (self time, top 15; symbols from the binary's symbol table, no frame pointers: the call graph is not read):\n")
    table(pt[0], pt[1:])

with open(out, "w", encoding="utf-8") as f:
    f.write("\n".join(md) + "\n")
print("ok", out, len(md), "lines")
