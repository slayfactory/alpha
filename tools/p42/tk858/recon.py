#!/usr/bin/env python3
"""TK-858 reconciliation of the what-if model: base net from fills vs the page (index pnl); cap 4 % (= base) and cap 3 % vs the engine (TK-857 s=3)."""
import sys
sys.path.insert(0, "/data/p42-tk858/code")
import lib858 as L  # noqa: E402

T = L.load()
d_base = [(tr.net_of(tr.exits) - tr.pnl, tr) for tr in T]
print("trades", len(T), "base Σ page", round(sum(tr.pnl for tr in T) * 3, 2), "Σ fills", round(sum(tr.net_of(tr.exits) for tr in T) * 3, 2),
      "max |diff| $", round(max(abs(x) for x, _ in d_base), 4))
for cap in (4000, 3000):
    s, n, st = {"A": 0.0, "B": 0.0, "F": 0.0}, 0, 0
    worst = []
    for tr in T:
        net, cut, _ = L.simulate(tr, None, cap)
        s[tr.per] += net * 3
        st += bool(cut)
        if cap == 4000:
            worst.append((abs(net - tr.pnl), tr.i, tr.sym, tr.kind, round(tr.pnl, 3), round(net, 3)))
    print("cap", cap, {k: round(v, 2) for k, v in s.items()}, "A+B", round(s["A"] + s["B"], 2), "stopped", st)
    if worst:
        worst.sort(reverse=True)
        print(" worst diffs vs base:", worst[:6])
