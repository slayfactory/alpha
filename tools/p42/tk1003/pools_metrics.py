#!/usr/bin/env python3
"""TK-1003 FIX 6 (critic): the owner's key metrics — max stops / minuses in a row, max drawdown, Sharpe by months, months < 0 — for the five
pre-registered pools (K0N + K5N, kept set, first-come re-run, whole window). Same definitions as critic_deep.py (no new count of the pools: the
pools are rebuilt by rules.py from the 2025 trades exactly as step2.py / critic_deep.py do).

  python -X utf8 tools/p42/tk1003/pools_metrics.py kb/task/TK-1003/data/rows.csv docs/research/reviews/tk1003-critic-2026-12-11/critic_setup.csv > kb/task/TK-1003/data/pools_metrics.md"""
import os
import sys

import numpy as np

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from critic_lib import *  # noqa: E402,F401,F403
from rules import ROLL, apply_pool, edges, make_pool, pick_cells  # noqa: E402

D, miss = load_all(sys.argv[1], sys.argv[2])
WHOLE = ("2025-08-01", "2026-12-10")


def runs(g):
    bs = bm = cs = cm = 0
    for r in sorted(g, key=lambda r: r["ent"]):
        cs = cs + 1 if r["cl"] == "stop" else 0
        cm = cm + 1 if r["cl"] != "win" else 0
        bs, bm = max(bs, cs), max(bm, cm)
    return bs, bm


def metrics(g, c, lo=WHOLE[0], hi=WHOLE[1]):
    m = key_metrics(g, lo, hi, c)
    mv = np.array(list(m["months"].values()))
    m["sharpe"] = float(mv.mean() / mv.std(ddof=1) * np.sqrt(12)) if len(mv) > 2 and mv.std() > 0 else float("nan")
    m["dd"] = maxdd(inp(g, lo, hi), lo, hi, c)
    m["neg_months"] = int((mv < 0).sum())
    m["runs"] = runs(inp(g, lo, hi))
    return m


def mrow(name, g, c):
    m = metrics(g, c)
    return (f"| {name} | {m['n']} | {m['stop'][0]} · {fc(m['stop'][1])} | {m['small'][0]} · {fc(m['small'][1])} | {m['win'][0]} · {fc(m['win'][1])} | {fc(m['pp'])} | {fc(m['win_rate'], 1, False)} | {fc(m['stops_mo'], 2, False)} | "
            f"{m['runs'][0]} / {m['runs'][1]} | {fc(m['worst'])} | {m['neg_months']} | {m['ge3']} of {len(m['months'])} | {m['rehigh']} | {fc(m['dd'], 2, False)} | {fc(m['sharpe'], 2, False)} |")


MH = ("| set | trades | stops n · Σ | small n · Σ | wins n · Σ | pp a month | win rate % | stops a month | max stops / minuses in a row | worst month % | months < 0 | months ≥ 3 % | перехай days | max drawdown % | Sharpe (months) |\n"
      "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")

rows0, fc0 = D["K0N"]
fc25 = inp(fc0, *Y[0][1:])
E4 = edges(fc25)
cells, A1, A2 = pick_cells(fc25, E4)
POOLS = {"A1 flat-24 h coins": make_pool(A1, E4), "A2 four kinds": make_pool(A2, E4)}
for k, (t, f) in ROLL.items():
    POOLS[k] = f

print("# TK-1003 FIX 6 — key metrics of the five pre-registered pools (seen data; whole window 01.08.2025–10.12.2026; kept set, first-come re-run)")
print()
for cell in ("K0N", "K5N"):
    rows, fcs = D[cell]
    print(f"## {cell}")
    print()
    print(MH)
    print(mrow("everything", fcs, cell))
    for pk, ex in POOLS.items():
        kept, drop = apply_pool(rows, ex)
        print(mrow(f"{pk} — kept", kept, cell))
    print()
