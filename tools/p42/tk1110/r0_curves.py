#!/usr/bin/env python3
"""TK-1110 R0 axis curves (protocol §10 «Slices», descriptive, not selection): per cell of an R0 run — monthly Σ (16 buckets), Δ to the base cell (id 0), months below 0, worst month,
the Σ without the 2 best months, trades, stops / small / wins n and Σ, unresolved lots; the 17th bucket (read days) beside it. Money: % of the 500 $ deposit, one place, no leverage, engine fills E.
   python3 r0_curves.py <run dir> [<run dir> ...]  > curves.md"""
import csv, os, sys

def table(d):
    rows = list(csv.DictReader(open(os.path.join(d, "top.csv"), newline="", encoding="utf-8")))
    rows.sort(key=lambda r: int(r["id"]))
    base = rows[0]
    b = float(base["sum16"])
    out = [f"### {os.path.basename(d.rstrip('/'))} — {len(rows)} cells, base = `{base['keys']}` (Σ16 {b:+.2f} %, {base['trades']} trades)", "",
           "| cell | Σ16 % | Δ base pp | months < 0 | worst month % | Σ w/o best 2 months % | trades | stops n·% | small n·% | wins n·% | unres | 17th % |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for r in rows:
        m = sorted(float(r[f"m{i:02d}"]) for i in range(1, 17))
        s = float(r["sum16"])
        out.append(f"| {r['keys']} | {s:+.2f} | {s - b:+.2f} | {r['months_lt0']} | {float(r['worst']):+.2f} | {s - m[-1] - m[-2]:+.2f} | {r['trades']} | {r['n_stop']}·{float(r['sum_stop']):+.2f} | {r['n_small']}·{float(r['sum_small']):+.2f} | {r['n_win']}·{float(r['sum_win']):+.2f} | {r['unres']} | {float(r['b17']):+.2f} |")
    return "\n".join(out) + "\n"

print("\n".join(table(d) for d in sys.argv[1:]))
