#!/usr/bin/env python3
"""TK-954: the compact per-cell table from analyze.py summary.json (Δ vs base, cost lines, null percentile).  python3 table.py <a dir> <cells.json>"""
import json
import sys

d = json.load(open(f"{sys.argv[1]}/summary.json"))
names = json.load(open(sys.argv[2]))["cells"]
print("| cell | name | year | rows | trades | stops n $ (base) | small n $ (base) | wins n $ (base) | Σ | base | Δ | null pct | highs / base | gap d / base |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for c, v in sorted(d["cells"].items(), key=lambda kv: int(kv[0])):
    for y, r in v.items():
        L, B = r["lines"], r["base"]
        f = lambda k: f"{L[k][0]} {L[k][1]:+.0f} ({B[k][0]} {B[k][1]:+.0f})"  # noqa: E731
        print(f"| {c} | {names[c]['name']} | {y} | {r['rows']} | {L['n']} | {f('stop')} | {f('small')} | {f('win')} | {L['sum']:+.0f} | {B['sum']:+.0f} | "
              f"{L['sum'] - B['sum']:+.0f} | {r['null'][2]:.0f} | {r['hi']} / {r['bhi']} | {r['gap']:.0f} / {r['bgap']:.0f} |")
