#!/usr/bin/env python3
"""TK-1024 FIX 5 (critic of the result): stops n · $, small minuses n · $, tail n · $ (trades <= -5 % whatever the exit kind), wins n · $ BY MONTH for base / both 6 % x2 / both 10 % x2.
$ at 500 $ = % of the deposit x 5 (position = deposit); class by the same rule as the cells tables (stop = exit kind `stop`, small = pnl <= 0 not a stop, win = pnl > 0); tail is carved out of stop / small.

  srv: PYTHONPATH=/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python classes.py <K0N|K5N>
"""
import os
import sys

import lib as L

NEW, OLD = "/data/tk1024/run", "/data/tk985/p3/run"
line = sys.argv[1]
CELLS = [("base (2,5 %; ×1)", 2.5, 1), ("both 6 %; ×2", 6, 2), ("both 10 %; ×2", 10, 2)]
data = []
for lab, s, m in CELLS:
    n = L.name(line, s, m)
    data.append((lab, L.rows(NEW if os.path.isdir(f"{NEW}/n1/{n}") else OLD, n)))


def cls(r):
    if r["pnl"] / 25.0 <= -5.0:
        return "tail"
    return "stop" if r["kind"] == "stop" else ("win" if r["pnl"] > 0 else "small")


def cell(rr):
    a = {k: [0, 0.0] for k in ("stop", "small", "tail", "win")}
    for r in rr:
        c = cls(r)
        a[c][0] += 1
        a[c][1] += r["pnl"] / 25.0 * 5.0
    f = lambda k: "0" if a[k][0] == 0 else f"{a[k][0]}·{a[k][1]:+.0f}"  # noqa: E731
    return f"{f('stop')} · {f('small')} · {f('tail')} · {f('win')}"


months = sorted({r["mo"] for _, rr in data for r in rr})
print(f"### {line}: stops n·$ · small minuses n·$ · tail (≤ −5 %) n·$ · wins n·$ by month ($ at 500 $ = % of the deposit × 5; first-come, one position)\n")
print("| month | " + " | ".join(l for l, _ in data) + " |")
print("|---|" + "---|" * len(data))
tot = [{k: [0, 0.0] for k in ("stop", "small", "tail", "win")} for _ in data]
for mo in months:
    print(f"| {mo} | " + " | ".join(cell([r for r in rr if r["mo"] == mo]) for _, rr in data) + " |")
print("| 16 months | " + " | ".join(cell(rr) for _, rr in data) + " |")
# months where the cell differs from the base per class (stops incl. the tail carved out of them: kind stop or <= -5 %)
b, c6 = data[0][1], data[1][1]
isstop = lambda r: r["kind"] == "stop" or r["pnl"] / 25.0 <= -5.0  # noqa: E731
res = []
for lab, fn, key in (("stops (n)", isstop, "n"), ("small minuses ($, more negative)", lambda r: not isstop(r) and r["pnl"] <= 0, "lo"), ("wins ($, higher)", lambda r: r["pnl"] > 0 and not isstop(r), "hi")):
    cnt = 0
    for mo in months:
        x = [r["pnl"] for r in b if r["mo"] == mo and fn(r)]
        y = [r["pnl"] for r in c6 if r["mo"] == mo and fn(r)]
        cnt += (len(y) < len(x)) if key == "n" else (sum(y) < sum(x) if key == "lo" else sum(y) > sum(x))
    res.append(f"{lab}: {cnt} of {len(months)}")
print("\nboth 6 %; ×2 against the base, months with fewer stops / more negative small minuses / higher wins: " + "; ".join(res))
