#!/usr/bin/env python3
"""TK-1024: monthly table of the key cells (net % of the deposit per month, hard stops n in brackets; Σ, months ≥ 3 %, Sharpe by day, перехай by exit day per period).
  python3 monthly.py <K0N|K5N>      (srv, PYTHONPATH=/data/tk1024/code)"""
import os
import sys

import lib as L

NEW, OLD = "/data/tk1024/run", "/data/tk985/p3/run"
line = sys.argv[1]
P = L.name


def maxdd(rows) -> float:
    """peak-to-trough of the cumulative daily % (start 0) in the same daily series as the перехай (exit day)."""
    import datetime as dt

    import numpy as np
    days = sorted({x["day"] for x in rows} | {L.R.day_of(x["ext"]) for x in rows})
    d0 = dt.date.fromisoformat(days[0])
    daily = np.zeros((dt.date.fromisoformat(days[-1]) - d0).days + 1)
    for x in rows:
        daily[(dt.date.fromisoformat(L.R.day_of(x["ext"])) - d0).days] += x["pnl"] / 25.0
    c = np.cumsum(daily)
    return float(max(0.0, (np.maximum.accumulate(np.maximum(c, 0.0)) - c).max()))


CELLS = [("base 2,5 %; ×1", 2.5, 1), ("far take alone ×2", 2.5, 2), ("stop 4 % alone", 4, 1), ("stop 6 % alone", 6, 1), ("stop 10 % alone", 10, 1),
         ("both 4 %; ×2", 4, 2), ("both 6 %; ×2", 6, 2), ("both 8 %; ×2", 8, 2), ("both 10 %; ×2", 10, 2)]
data = []
for lab, s, m in CELLS:
    n = P(line, s, m)
    root = NEW if os.path.isdir(f"{NEW}/n1/{n}") else OLD
    data.append((lab, L.rows(root, n)))
months = sorted({r["mo"] for _, rr in data for r in rr})
print(f"### {line}: net % of the deposit per month (hard stops n in brackets)\n")
print("| month | " + " | ".join(l for l, _ in data) + " |")
print("|---|" + "---|" * len(data))
for mo in months:
    cells = []
    for _, rr in data:
        sel = [r for r in rr if r["mo"] == mo]
        cells.append(f"{sum(r['pnl'] for r in sel) / 25.0:+.2f} ({sum(1 for r in sel if r['kind'] == 'stop')})")
    print(f"| {mo} | " + " | ".join(cells) + " |")
tot = [(sum(r["pnl"] for r in rr) / 25.0, sum(1 for r in rr if r["kind"] == "stop")) for _, rr in data]
print("| Σ 16 months (a registry row, not a comparison of variants: digest 11; compare by pp a month per period and перехай) | " + " | ".join(f"{t:+.2f} ({n})" for t, n in tot) + " |")
for per in L.PER:
    ms = [L.R.metrics(L.sel(rr, per), per) for _, rr in data]
    print(f"| months ≥ 3 % ({per}) | " + " | ".join(f"{m['m3'][0]} of {m['m3'][1]}" for m in ms) + " |")
    print(f"| Sharpe by day ({per}) | " + " | ".join(("%.2f" % m["sharpe"]) if m["sharpe"] is not None else "—" for m in ms) + " |")
    print(f"| перехай d, exit day ({per}) | " + " | ".join(str(m["rehigh"]) for m in ms) + " |")
    print(f"| max DD % of the deposit ({per}; $ at 500 $ = % x 5; daily series by exit day) | " + " | ".join("%.1f" % maxdd(L.sel(rr, per)) for _, rr in data) + " |")
