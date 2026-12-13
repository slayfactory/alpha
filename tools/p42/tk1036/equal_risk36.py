#!/usr/bin/env python3
"""TK-1036 amendment 1 (B3): the equal-risk side line `affected.equal_risk` (tools/p42/affected.py:277) per year: the cell's line scaled to the base's risk, (a) max DD = base, (b) daily SD = base.
pp a month = % of the deposit (position = deposit, no leverage; pnl / 25), months 5 / 11; DD in % of the deposit; the scale f is a multiplier of the position (model: linear in size, no liquidation / margin effects).
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python equal_risk36.py <run root(s) comma separated, first has the cells> <cells comma separated> > equal-risk.md
"""
import sys

import affected as A
import lib as L

ROOTS = sys.argv[1].split(",")
CELLS = sys.argv[2].split(",")
W = [(w, t0, lo, hi) for w, (t0, lo, hi) in L.T.WINDOWS.items()]
YR = {"2025": (A.ms("2025-08-01"), A.ms("2026-01-01")), "2026": (A.ms("2026-01-01"), A.ms("2026-11-14"))}


def load(c):
    import os
    for r in ROOTS:
        if os.path.isdir(f"{r}/n1/{c}") or os.path.isdir(f"{r}/m02/{c}"):
            return A.load_trades(lambda w, r=r: f"{r}/{w}/{c}", W)
    raise SystemExit(f"no cell {c}")


base = load("x_e25_cn")
print("| cell | year | as run pp a month | max DD % | day SD (% of the deposit) | scale f (DD = base) | pp a month at the base's DD | scale f (day SD = base) | pp a month at the base's day SD |")
print("|---|---|---|---|---|---|---|---|---|")
for c in ["x_e25_cn"] + CELLS:
    act = load(c)
    for y, (lo, hi) in YR.items():
        bl, al = A.line(base, y, lo, hi), A.line(act, y, lo, hi)
        er = A.equal_risk(bl, al)
        M = L.MONTHS[y]
        print(f"| {c} | {y} | {al['tot'] / 25.0 / M:+.2f} | {al['dd'] / 25.0:.1f} | {al['dp'].std(ddof=1) / 25.0:.2f} | {er['dd']['f']:.2f} | {er['dd']['usd'] / 25.0 / M:+.2f} | {er['sd']['f']:.2f} | {er['sd']['usd'] / 25.0 / M:+.2f} |")
