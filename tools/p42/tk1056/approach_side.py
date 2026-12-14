#!/usr/bin/env python3
"""TK-1056 v3: on which side of the level L is the price BEFORE the base fill? (the 615 first-come setups of `x_e25_cn`; stored tick paths of the 31 minutes before `ent`).
Answers «is the base entry a short on the approach to a support from above (the break comes AFTER the fill) or a short at a retest from below (the break came BEFORE)?»
Prints: setups with every print of the 31 minutes above L / every print below L / crossing L, and the last print before the fill against L (percentiles, %).

  srv: PYTHONPATH=/data/tk1056/code2:/data/tk1036/code:/data/tk1024/code /data/tk592/venv/bin/python approach_side.py      (one process, ~2 min)
"""
import numpy as np

import collect as C
import lib as L

MIN = 60_000
rows = [r for r in L.rows("/data/tk1036/batch1/run", "x_e25_cn") if r["level_e8"]]
n = above = below = crossed = 0
last = []
for r in rows:
    lv, ent = r["level_e8"], r["ent"]
    t, p, okd = C.path("2025" if r["mo"] < "2026" else "2026", r["sym"], ent - 31 * MIN, ent + MIN)
    pre = p[:int(np.searchsorted(t, ent, "left"))]
    if len(pre) < 2:
        continue
    n += 1
    if int(pre.min()) > lv:
        above += 1
    elif int(pre.max()) < lv:
        below += 1
    else:
        crossed += 1
    last.append(100.0 * (int(pre[-1]) - lv) / lv)
print(f"setups with a path before the fill {n}: all prints of the 31 min above L {above}, all below L {below}, crossing L {crossed}")
print("last print before the fill against L, %: p10 / p50 / p90 = " + " / ".join(f"{v:.3f}" for v in np.percentile(last, [10, 50, 90])))
