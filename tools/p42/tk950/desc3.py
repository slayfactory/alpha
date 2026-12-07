#!/usr/bin/env python3
"""TK-950 descriptive (no model, prereg PS-1225): per variant and year — touch windows eaten / held, the touch line split by eaten /
held (stops · small minuses · wins), T_eat − arrival, and for (c) whether the wall was ≥ the coin's p99 at the eat.

  python3 desc3.py <frames prefix> <join.csv>
"""
import csv
import json
import sys

import numpy as np

info = [json.loads(l) for l in open(f"{sys.argv[1]}-events.jsonl")]
z = np.load(f"{sys.argv[1]}.npz")
J = {(r["sym"], int(r["t_entry"])): r for r in csv.DictReader(open(sys.argv[2])) if r["t_fill"] == "1"}
# eligibility of (c) at the last frame before the eat (= the frame the label points at)
ev, tau, el = z["ev"], z["tau"], z["elig"]
last_el = {}
for j in np.unique(ev):
    m = ev == j
    i = info[j]
    T = i["t_eat10"]
    if T is None:
        continue
    k = m & (tau < T)
    if k.any():
        last_el[j] = bool(el[k][np.argmax(tau[k])])


def line(rs):
    out = []
    for k in ("stop", "small", "win"):
        x = [float(r["t_net"]) for r in rs if (("stop" if r["t_kind"] == "stop" else ("win" if float(r["t_net"]) > 0 else "small")) == k)]
        out.append(f"{k} {len(x)} ({sum(x):+.0f})")
    return " · ".join(out) + f" · Σ {sum(float(r['t_net']) for r in rs):+.0f} (n {len(rs)})"


print("| year | variant | eaten: touch part stops · small · wins · Σ | held: touch part | eats < 2 s after arrival | median T_eat − arrival s |")
print("|---|---|---|---|---|---|")
for yr in ("2025", "2026"):
    W = [(j, i) for j, i in enumerate(info) if "err" not in i and i["kind"] == "tfill" and i["day"][:4] == yr and tuple([i["key"][0], int(i["key"][1])]) in J]
    for var, key in (("a ≤ 10 %", "t_eat10"), ("b ≤ 1 %", "t_eat01"), ("c ≥ p99, ≤ 10 %", "t_eat10")):
        if var.startswith("c"):
            ea = [(j, i) for j, i in W if i[key] is not None and last_el.get(j)]
        else:
            ea = [(j, i) for j, i in W if i[key] is not None]
        eset = {j for j, _ in ea}
        he = [(j, i) for j, i in W if j not in eset]
        d = np.array([(i[key] - i["arr"]) / 1000 for _, i in ea if i["arr"] is not None])
        R = lambda L_: [J[(i["key"][0], int(i["key"][1]))] for _, i in L_]  # noqa: E731
        print(f"| {yr} | {var} | {line(R(ea))} | {line(R(he))} | {int((d < 2).sum())} of {len(d)} | {np.median(d) if len(d) else float('nan'):.2f} |")
