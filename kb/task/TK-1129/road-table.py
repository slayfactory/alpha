#!/usr/bin/env python3
"""TK-1129: the median over the rounds of p50 / p90 / p99 of road-timings.log, a variant and a case; blocks in which the
deciding thread waited more than 30 ms for its core are left out and counted. usage: road-table.py road-timings.log"""
import re
import statistics as st
import sys

blocks, out = {}, 0
for line in open(sys.argv[1], encoding="utf-8"):
    m = re.match(r"r\d+ (.*?) \| (\S+) \| load \S+ \| p50 (\d+) p90 (\d+) p99 (\d+) .*waited (\d+)", line)
    if not m:
        continue
    case, name = m[1], m[2]
    if int(m[6]) > 30_000:
        out += 1
        continue
    blocks.setdefault(case, {}).setdefault(name, []).append((int(m[3]), int(m[4]), int(m[5])))
names = ["m", "prev", "h3", "h4", "walk", "turn"]
print("case | " + " | ".join(names))
for case, of in blocks.items():
    cells = []
    for n in names:
        v = of.get(n)
        cells.append(" / ".join(str(round(st.median(x))) for x in zip(*v)) + f" ({len(v)})" if v else "-")
    print(case + " | " + " | ".join(cells))
print(f"blocks left out (shared core): {out}")
