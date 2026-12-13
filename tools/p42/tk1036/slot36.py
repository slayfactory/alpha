#!/usr/bin/env python3
"""TK-1036 post-unseen side print (seen data only, first-come reader rows, 16 windows, entries <= 13.11.2026): the split of Δ(cell − control) into setups taken by both lines, setups only in the cell (slot released by the return exit), setups only in the control.
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python slot36.py <batch1 run> a8_l1,x_e25_cn a8_l2,cn_s6p0_m2"""
import sys

import lib as L

root = sys.argv[1]
print("| pair | Δ pp total (16 months) | common setups n / Δ pp | only in the cell n / pp | only in the control n / pp | cell: rt exits n / Σ pp | common: rt exits n |\n|---|---|---|---|---|---|---|")
for pair in sys.argv[2:]:
    c, b = pair.split(",")
    rc, rb = L.rows(root, c), L.rows(root, b)
    a, bb = {L.skey(r): r for r in rc}, {L.skey(r): r for r in rb}
    com = set(a) & set(bb)
    oc, ob = set(a) - set(bb), set(bb) - set(a)
    d_com = sum(a[k]["pnl"] - bb[k]["pnl"] for k in com) / 25.0
    s_oc = sum(a[k]["pnl"] for k in oc) / 25.0
    s_ob = sum(bb[k]["pnl"] for k in ob) / 25.0
    rt = [r for r in rc if r["kind"] == "rt"]
    rt_com = [k for k in com if a[k]["kind"] == "rt"]
    print(f"| {c} − {b} | {(sum(r['pnl'] for r in rc) - sum(r['pnl'] for r in rb)) / 25.0 / 16:+.2f} a month | {len(com)} / {d_com / 16:+.2f} a month | {len(oc)} / {s_oc / 16:+.2f} a month | {len(ob)} / {-s_ob / 16:+.2f} a month (control's loss of them) | {len(rt)} / {sum(r['pnl'] for r in rt) / 25.0 / 16:+.2f} a month | {len(rt_com)} |")

print("\nCommon setups where the cell exits by `rt`, split by the CONTROL's exit kind (seen data, a month = 16): n / control pp / cell pp / Δ pp\n\n| pair | control exit kind | n | control pp | cell pp | Δ pp |\n|---|---|---|---|---|---|")
for pair in sys.argv[2:]:
    c, b = pair.split(",")
    a, bb = {L.skey(r): r for r in L.rows(root, c)}, {L.skey(r): r for r in L.rows(root, b)}
    g = {}
    for k in set(a) & set(bb):
        if a[k]["kind"] == "rt":
            x = g.setdefault(bb[k]["kind"], [0, 0.0, 0.0])
            x[0] += 1
            x[1] += bb[k]["pnl"] / 25.0 / 16
            x[2] += a[k]["pnl"] / 25.0 / 16
    for kd in sorted(g, key=lambda s: -g[s][0]):
        n, p0, p1 = g[kd]
        print(f"| {c} − {b} | {kd} | {n} | {p0:+.2f} | {p1:+.2f} | {p1 - p0:+.2f} |")

print("\nAll common setups by transition control exit kind -> cell exit kind (seen data, pp a month = /16)\n\n| pair | control kind -> cell kind | n | control pp | cell pp | Δ pp |\n|---|---|---|---|---|---|")
for pair in sys.argv[2:]:
    c, b = pair.split(",")
    a, bb = {L.skey(r): r for r in L.rows(root, c)}, {L.skey(r): r for r in L.rows(root, b)}
    g = {}
    for k in set(a) & set(bb):
        x = g.setdefault((bb[k]["kind"], a[k]["kind"]), [0, 0.0, 0.0])
        x[0] += 1
        x[1] += bb[k]["pnl"] / 25.0 / 16
        x[2] += a[k]["pnl"] / 25.0 / 16
    for kk in sorted(g, key=lambda s: -abs(g[s][2] - g[s][1]))[:6]:
        n, p0, p1 = g[kk]
        print(f"| {c} − {b} | {kk[0]} -> {kk[1]} | {n} | {p0:+.2f} | {p1:+.2f} | {p1 - p0:+.2f} |")
