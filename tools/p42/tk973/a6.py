#!/usr/bin/env python3
"""TK-973 v3 delta (owner 10.12 «вход и выход лимитками»): maker entry at the level + all-limit exits (unfilled after N min → taker).
  python3 a6.py <ev3 dir> <out.md>      reads <SYM>-mm.npz (tk973.py mm); per line × cell × wait, per year at Bybit VIP 3 / VIP 0."""
import glob
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import report as R  # noqa: E402

Y = 1765497600000           # 12.12.2025 00:00 UTC: 2025 | 2026
out = ["# TK-973 v3 — limit in + limit out (maker entry at the level, exits as limits filled only THROUGH the price, else taker after N min)\n",
       "Per year: «n trades · entry fill % · exit maker % · net bps/trade · % (1× notional, reinvest) · months +»; fee Bybit VIP 3 (taker 3,5 / maker 1,4); "
       "VIP 0 net bps/trade in the last column. Missed = breaks whose entry limit never filled (no trade).\n",
       "| line | cell | wait min | 2025 | 2026 | gross bps/trade 25 / 26 | VIP 0 net 25 / 26 |", "|---|---|---|---|---|---|---|"]
for f in sorted(glob.glob(f"{sys.argv[1]}/*-mm.npz")):
    z = np.load(f)
    sym = os.path.basename(f)[:-7]
    for di, dn in enumerate(z["defs"]):
        m = z["ev_def"] == di
        if not m.any():
            continue
        for ci, c in enumerate(z["mm_cells"]):
            for wi, w in enumerate(z["mm_wait"]):
                cells = []
                g_s, v0_s = [], []
                for ysel in (z["ev_t_b"] < Y, z["ev_t_b"] >= Y):
                    e = m & ysel
                    fl = e & (z["filled"] == 1)
                    r = z["res"][fl, ci, wi]
                    if len(r) == 0:
                        cells.append("–")
                        g_s.append("–")
                        v0_s.append("–")
                        continue
                    g, mk = r[:, 0], r[:, 2]
                    o = np.argsort(z["ev_t_b"][fl], kind="stable")
                    te = z["ev_t_b"][fl][o]
                    net = (g - 1.4 - np.where(mk == 1, 1.4, 3.5))[o]
                    mo = te.astype("datetime64[ms]").astype("datetime64[M]").astype(str)
                    pos = sum((np.prod(1 + net[mo == k] / 1e4) > 1) for k in set(mo))
                    cells.append(f"{len(r)} · {fl.sum() / e.sum() * 100:.0f} % · {mk.mean() * 100:.0f} % · {net.mean():+.1f} · "
                                 f"{(np.prod(1 + net / 1e4) - 1) * 100:+.1f} % · {pos}/{len(set(mo))}")
                    g_s.append(f"{g.mean():+.1f}")
                    v0_s.append(f"{(g - 2.0 - np.where(mk == 1, 2.0, 5.0)).mean():+.1f}")
                out.append(f"| {sym} {dn} | {'/'.join(map(str, c))} | {w} | {cells[0]} | {cells[1]} | {' / '.join(g_s)} | {' / '.join(v0_s)} |")
open(sys.argv[2], "w").write("\n".join(out) + "\n")
print("\n".join(out))
