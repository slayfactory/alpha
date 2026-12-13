#!/usr/bin/env python3
"""TK-1036: monthly table (% of the deposit, position = deposit, no leverage) of the key engine cells, by the entry month; 16 months; the target rungs 2 / 3 / 4 / 5 % a month are marked by the count of months at or above them.
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python monthly36.py <run root> > monthly.md
"""
import sys

import lib as L

CELLS = ["x_e25_cn", "a8_l1", "a1_l1", "cn_s6p0_m2", "a8_l2", "a1_l2", "a3_l2", "a4_l2"]
rows = {c: L.rows(sys.argv[1], c) for c in CELLS}
months = sorted({r["mo"] for c in CELLS for r in rows[c]})
print("| month | " + " | ".join(CELLS) + " |\n|---|" + "---|" * len(CELLS))
tot = {c: {} for c in CELLS}
for m in months:
    cells = []
    for c in CELLS:
        s = sum(r["pnl"] for r in rows[c] if r["mo"] == m) / 25.0
        tot[c][m] = s
        cells.append(f"{s:+.1f}")
    print(f"| {m} | " + " | ".join(cells) + " |")
print("| months ≥ 3 % | " + " | ".join(str(sum(1 for v in tot[c].values() if v >= 3)) for c in CELLS) + " |")
print("| months ≥ 5 % | " + " | ".join(str(sum(1 for v in tot[c].values() if v >= 5)) for c in CELLS) + " |")
print("| months < 0 | " + " | ".join(str(sum(1 for v in tot[c].values() if v < 0)) for c in CELLS) + " |")
print("| worst month | " + " | ".join(f"{min(tot[c].values()):+.1f}" for c in CELLS) + " |")
print("| mean over 16 months | " + " | ".join(f"{sum(tot[c].values()) / 16:+.2f}" for c in CELLS) + " |")
