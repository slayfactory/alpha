#!/usr/bin/env python3
"""TK-1045: the by-month vessel lines of headline cells against the base (RULEBOOK section 5: stops n·$ and small minuses n·$ as separate lines, wins n·$, NET; by month of the ENTRY).
$ = % of the deposit x 5 on the $500 deposit, position = deposit, no leverage, VIP 3 fee, delay 4 ms (the engine cells). Lines: stops (kind stop), small minuses (any other exit with P&L <= 0, incl. `tx`),
small wins (rt / be > 0; `tx` > 0 for H-418 cells), long wins (trail / ladder > 0; `tx` > 0 for H-383 cells). Δ = cell - base per line (matched by the line, not by setup).

  srv: PYTHONPATH=/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python monthly45.py <run root> <tx_to small|long> <cells comma>
"""
import sys

import read45 as RD
import rows45 as W

root, tx_to, cells = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
base = W.light_rows(root, "x_e25_cn")
months = sorted({r["mo"] for r in base})
LINES = ("long wins", "small wins", "small minuses", "stops")
net = lambda v: sum(v[k][1] for k in LINES)      # noqa: E731
nz = lambda v, k: f"{v[k][0]} · {v[k][1] * 5:+.0f}"      # noqa: E731


def by_month(rr):
    return {m: RD.vessel([r for r in rr if r["mo"] == m], tx_to) for m in months}


bm = by_month(base)
for c in cells:
    cm = by_month(W.light_rows(root, c))
    print(f"\n### `{c}` against the base `x_e25_cn` by entry month: n · $ on the $500 deposit (position = deposit); Δ = cell − base\n")
    print("| month | base NET $ | cell NET $ | Δ NET $ | base stops | cell stops | Δ stops $ | base small minuses | cell small minuses | Δ small minuses $ | cell small wins | cell long wins | cell tx n+/n− |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for m in months:
        b, x = bm[m], cm[m]
        print(f"| {m} | {net(b) * 5:+.0f} | {net(x) * 5:+.0f} | {(net(x) - net(b)) * 5:+.0f} | {nz(b, 'stops')} | {nz(x, 'stops')} | {(x['stops'][1] - b['stops'][1]) * 5:+.0f} | {nz(b, 'small minuses')} | {nz(x, 'small minuses')} | "
              f"{(x['small minuses'][1] - b['small minuses'][1]) * 5:+.0f} | {nz(x, 'small wins')} | {nz(x, 'long wins')} | {x['tx+'][0]}/{x['tx-'][0]} |")
    tb = {k: sum(bm[m][k][1] for m in months) for k in LINES}
    tc = {k: sum(cm[m][k][1] for m in months) for k in LINES}
    nb = {k: sum(bm[m][k][0] for m in months) for k in LINES}
    nc = {k: sum(cm[m][k][0] for m in months) for k in LINES}
    print(f"| all 16 | {sum(tb.values()) * 5:+.0f} | {sum(tc.values()) * 5:+.0f} | {(sum(tc.values()) - sum(tb.values())) * 5:+.0f} | {nb['stops']} · {tb['stops'] * 5:+.0f} | {nc['stops']} · {tc['stops'] * 5:+.0f} | "
          f"{(tc['stops'] - tb['stops']) * 5:+.0f} | {nb['small minuses']} · {tb['small minuses'] * 5:+.0f} | {nc['small minuses']} · {tc['small minuses'] * 5:+.0f} | {(tc['small minuses'] - tb['small minuses']) * 5:+.0f} | "
          f"{nc['small wins']} · {tc['small wins'] * 5:+.0f} | {nc['long wins']} · {tc['long wins'] * 5:+.0f} | {sum(cm[m]['tx+'][0] for m in months)}/{sum(cm[m]['tx-'][0] for m in months)} |")
