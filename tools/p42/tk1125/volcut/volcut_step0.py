#!/usr/bin/env python3
"""TK-1125 volatility cut-off study, step 0 (PS-1433 Part 1): COUNTS ONLY, no money. This script never reads the `usd` column.

usage: volcut_step0.py <run root with l-<class>/{positions.tsv,windows-nat.tsv}> <cell>=<name> [...]     e.g. 1000=hbest 2000=hr7 3000=ctrl1
Prints, for the label classes `i` and `open` and phase 0 (the other phases are the same market at other clock offsets): (i) positions and coin-days per NATR3 bin x calendar month x centre;
(ii) the share of the month's armed windows per absolute NATR3 bin (the NATR at the window's first armed second) and the lowest NATR3 among the armed windows (= the absolute floor the relative
filters imply: catalogue rank, top-N of the hour rank, the 1-s range gate all passed); also the number of positions / windows whose NATR3 is unknown (NaN).
Bins = the 8 fixed edges, (lower, upper]; an empty bin prints 0.
"""
import csv
import sys

root = sys.argv[1].rstrip("/")
CELLS = dict(a.split("=", 1) for a in sys.argv[2:])
EDGES = [0.18, 0.25, 0.35, 0.5, 0.71, 1.0, 1.5, 2.0]
BINS = [f"(0, {EDGES[0]:g}]"] + [f"({a:g}, {b:g}]" for a, b in zip(EDGES, EDGES[1:])] + [f"> {EDGES[-1]:g}", "unknown"]
MONTHS = ["2026-10", "2026-11", "2026-12"]


def bin_of(x):
    if x != x:
        return len(EDGES) + 1
    for i, e in enumerate(EDGES):
        if x <= e:
            return i
    return len(EDGES)


def rd(path, cols):
    with open(path, newline="", encoding="utf-8") as f:
        for r in csv.DictReader((l for l in f if not l.startswith("#")), delimiter="\t"):
            yield {k: r[k] for k in cols}  # only the named columns: `usd` is never named


for cls in ("i", "open"):
    for cid, name in CELLS.items():
        pos = [r for r in rd(f"{root}/l-{cls}/positions.tsv", ["cell", "phase", "block", "coin", "t_close", "natr3_pct"]) if r["cell"] == cid and r["phase"] == "0"]
        win = [r for r in rd(f"{root}/l-{cls}/windows-nat.tsv", ["cell", "phase", "block", "coin", "armed_s", "status", "natr3_pct"]) if r["cell"] == cid and r["phase"] == "0"]
        print(f"\n## class {cls}, centre {name} (cell {cid}), phase 0: positions | coin-days per NATR3 bin, and share of armed windows %")
        print("| bin | " + " | ".join(f"{m} positions / coin-days / armed-window share %" for m in MONTHS) + " |")
        print("|---|" + "---|" * len(MONTHS))
        stat = {}
        for m in MONTHS:
            p = [r for r in pos if r["block"] == m]
            w = [r for r in win if r["block"] == m and int(r["armed_s"]) > 0 and r["status"] == "0"]
            for b in range(len(BINS)):
                pb = [r for r in p if bin_of(float(r["natr3_pct"])) == b]
                cd = {(r["coin"], int(r["t_close"]) // 86400000) for r in pb}
                kb = sum(1 for r in w if bin_of(float(r["natr3_pct"])) == b)
                stat[(m, b)] = (len(pb), len(cd), 100.0 * kb / len(w) if w else float("nan"))
            lows = [float(r["natr3_pct"]) for r in w if float(r["natr3_pct"]) == float(r["natr3_pct"])]
            stat[(m, "n")] = (len(p), len(w), min(lows) if lows else float("nan"), sum(1 for r in p if float(r["natr3_pct"]) != float(r["natr3_pct"])))
        for b in range(len(BINS)):
            print(f"| {BINS[b]} | " + " | ".join(f"{stat[(m, b)][0]} / {stat[(m, b)][1]} / {stat[(m, b)][2]:.1f}" for m in MONTHS) + " |")
        print("| all positions / armed windows / lowest NATR3 of an armed window % / positions with unknown NATR3 | " + " | ".join(f"{stat[(m, 'n')][0]} / {stat[(m, 'n')][1]} / {stat[(m, 'n')][2]:.3f} / {stat[(m, 'n')][3]}" for m in MONTHS) + " |")
