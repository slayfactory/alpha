#!/usr/bin/env python3
"""TK-1024 FIX 1 (critic of the result): перехай with the size of its deciding new high and the second-longest stretch (RULEBOOK §5 measurement path).
Same daily series as the cells tables (% of the deposit by EXIT day, first-come, one position; period = 2025 or 2026; days from the first day with a trade / an exit).
Per cell, line, period: the longest flat stretch (days; from the high that opens it to the high that ends it; depth = deepest % below the opening high), the margin of the new high that ENDS it
and of the one that OPENS it (in % of the deposit and $ at 500 $ = % x 5), the second-longest stretch, and the перехай when new highs smaller than 0,25 % of the deposit (= 1,25 $ at 500 $) do not count
(a tiny high does not reset the clock; the high-water mark stays at the last COUNTED high).  perехай of the tables = the longest stretch with every new high counted.

  srv: PYTHONPATH=/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python gaps.py <K0N|K5N>
"""
import datetime as dt
import os
import sys

import numpy as np

import lib as L

NEW, OLD = "/data/tk1024/run", "/data/tk985/p3/run"
THR = 0.25
line = sys.argv[1]
CELLS = [("base (2,5 %; ×1)", 2.5, 1), ("far take alone ×2", 2.5, 2), ("stop 4 % alone", 4, 1), ("stop 6 % alone", 6, 1), ("stop 10 % alone", 10, 1),
         ("both 4 %; ×2", 4, 2), ("both 6 %; ×2", 6, 2), ("both 8 %; ×2", 8, 2), ("both 10 %; ×2", 10, 2)]


def series(rows):
    days = sorted({x["day"] for x in rows} | {L.R.day_of(x["ext"]) for x in rows})
    d0 = dt.date.fromisoformat(days[0])
    daily = np.zeros((dt.date.fromisoformat(days[-1]) - d0).days + 1)
    for x in rows:
        daily[(dt.date.fromisoformat(L.R.day_of(x["ext"])) - d0).days] += x["pnl"] / 25.0
    return d0, np.cumsum(daily)


def stretches(cum, thr):
    """[(start idx, end idx, days, depth, opening margin, ending margin)] — the clock restarts at a new high above the last counted high + thr; the first stretch opens at the start (idx -1, level 0)."""
    hi, last, marg_open = 0.0, -1, 0.0
    out = []
    lo = 0.0
    for i, v in enumerate(cum):
        lo = min(lo, v - hi)
        if v > hi + thr + 1e-12 or (thr == 0 and v > hi + 1e-12):
            out.append((last, i, i - last, -lo, marg_open, v - hi))
            hi, last, marg_open, lo = v, i, v - hi, 0.0
    out.append((last, len(cum) - 1, len(cum) - 1 - last, -min(lo, 0.0), marg_open, None))
    return out


def fmt_st(st, d0):
    a = (d0 + dt.timedelta(days=max(st[0], 0))).strftime("%d.%m")
    b = (d0 + dt.timedelta(days=st[1])).strftime("%d.%m")
    end = "—" if st[5] is None else f"{st[5]:+.2f} % ({st[5] * 5:+.2f} $)"
    return f"{st[2]} d {a}–{b}, depth {st[3]:.1f} %, ends by a high of {end}"


print(f"### {line}: перехай with its deciding new high (exit-day axis; % of the deposit; $ at 500 $ = % × 5)\n")
print("| cell | period | перехай (tables) | longest stretch: days, dates, depth, the new high that ends it | second-longest | перехай if highs < 0,25 % do not count |")
print("|---|---|---|---|---|---|")
for lab, s, m in CELLS:
    n = L.name(line, s, m)
    rr = L.rows(NEW if os.path.isdir(f"{NEW}/n1/{n}") else OLD, n)
    for per in L.PER:
        d0, cum = series(L.sel(rr, per))
        st = sorted(stretches(cum, 0.0), key=lambda x: -x[2])
        st2 = sorted(stretches(cum, THR), key=lambda x: -x[2])
        print(f"| {lab} | {per} | {st[0][2]} | {fmt_st(st[0], d0)} | {fmt_st(st[1], d0) if len(st) > 1 else '—'} | {st2[0][2]} ({fmt_st(st2[0], d0).split(', ends')[0]}) |")
