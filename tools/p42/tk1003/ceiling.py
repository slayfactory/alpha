#!/usr/bin/env python3
"""TK-1003 step 0, BEFORE any pool is read: reproduce the base and COUNT the ceiling (VESSELS § 2 row): the most a coin pool can give if it never errs.
  python -I ceiling.py rows.csv     (srv venv; reads only the stored rows)"""
import os
import sys
from collections import defaultdict

sys.path.insert(1, os.path.dirname(os.path.abspath(__file__)))
from lib import *  # noqa: E402,F401,F403

R = load(sys.argv[1])
for cell in CELLS:
    rows = [r for r in R if r["cell"] == cell]
    fcs = first_come(rows)
    print(f"## {cell}: {len(rows)} rows, {len(fcs)} first-come, entry days to {LAST[cell]}")
    for lab, lo, hi in PERIODS[:2]:
        m = key_metrics(fcs, lo, hi, cell)
        print(f"  {lab}: n {m['n']} | stops {m['stop'][0]} · {fc(m['stop'][1])} | small {m['small'][0]} · {fc(m['small'][1])} | wins {m['win'][0]} · {fc(m['win'][1])} | net {fc(m['net'])} = {fc(m['pp'])} pp a month")
    # ceiling A: a filter that removes every stop and nothing else
    for lab, lo, hi in PERIODS[:2]:
        g = inp(fcs, lo, hi)
        st = sum(r["pct"] for r in g if r["cl"] == "stop")
        print(f"  ceiling A [{lab}] all stops removed, nothing else: +{fc(-st, 2, False)} % = +{fc(pp_month(-st, lo, hi, cell), 2, False)} pp a month ({sum(r['cl'] == 'stop' for r in g)} stops of {len(g)} trades)")
    # ceiling B: hindsight coin pool — drop every coin whose net over the whole window is negative
    by = defaultdict(list)
    for r in fcs:
        by[r["sym"]].append(r)
    neg = {s for s, v in by.items() if sum(r["pct"] for r in v) < 0}
    ntr = sum(len(by[s]) for s in neg)
    nst = sum(r["cl"] == "stop" for s in neg for r in by[s])
    print(f"  coins traded {len(by)}, with a negative net over the whole window {len(neg)} ({ntr} trades = {ntr / len(fcs) * 100:.0f} %, {nst} of {sum(r['cl'] == 'stop' for r in fcs)} stops)")
    for lab, lo, hi in PERIODS[:2]:
        g = [r for r in inp(fcs, lo, hi) if r["sym"] in neg]
        s = sum(r["pct"] for r in g)
        print(f"  ceiling B [{lab}] hindsight: drop those coins: +{fc(-s, 2, False)} % = +{fc(pp_month(-s, lo, hi, cell), 2, False)} pp a month ({len(g)} trades, stops {sum(r['cl'] == 'stop' for r in g)} · {fc(sum(r['pct'] for r in g if r['cl'] == 'stop'))}, wins {sum(r['cl'] == 'win' for r in g)} · {fc(sum(r['pct'] for r in g if r['cl'] == 'win'))})")
    cnt = defaultdict(int)
    for r in fcs:
        cnt[r["sym"]] += 1
    print(f"  trades per coin: median {sorted(cnt.values())[len(cnt) // 2]}, max {max(cnt.values())} ({max(cnt, key=cnt.get)}), coins with 1 trade {sum(v == 1 for v in cnt.values())}, with >= 3 {sum(v >= 3 for v in cnt.values())}")
    stc = defaultdict(int)
    for r in fcs:
        if r["cl"] == "stop":
            stc[r["sym"]] += 1
    print(f"  stops: {sum(stc.values())} on {len(stc)} coins; coins with 2+ stops: {sum(v >= 2 for v in stc.values())} ({', '.join(f'{s} {v}' for s, v in sorted(stc.items(), key=lambda x: -x[1]) if v >= 2)})")
