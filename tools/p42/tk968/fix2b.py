#!/usr/bin/env python3
"""TK-968 critic FIX 2 (tick): the TK-955 tick (gcd of the replayed prices) vs the TK-930 tick, and a too-fine tick seen in the normals
(per-distance normal zero at most distances 1…9 while distance 0 is not) over all TK-955 setups; BEATUSDT price grid in the TK-955 hour.
  python3 fix2b.py   (PYTHONPATH = tk955 code)"""
import json
import os
from collections import Counter

import numpy as np

m930 = {}
for l in open("/data/tk930/run/meta.jsonl"):
    m = json.loads(l)
    m930[(m["ev"], m["sym"], int(m["t_in"]))] = m
cnt = Counter(); rows = []
for l in open("/data/tk955/win/meta.jsonl"):
    m = json.loads(l)
    yr = m["day"][:4]
    nf = f"/data/tk955/win/n/{m['sym']}-{m['anchor']}.npz"
    fine = None
    if os.path.exists(nf):
        n1 = np.load(nf)["norm1"]
        seg = n1[:, 1:10]
        fine = bool((seg == 0).mean() >= 0.8 and (n1[:, 0] > 0).all())
    o = m930.get((m["ev"], m["sym"], int(m["t_in"])))
    t930 = float(o["tick"]) if o and o.get("tick") else None
    t955 = float(m["tick"]) if m.get("tick") else None
    rel = None if t930 is None or t955 is None else round(t930 / t955, 3)
    cnt[(yr, "all")] += 1
    cnt[(yr, "fine")] += bool(fine)
    if rel is not None:
        cnt[(yr, "both")] += 1
        cnt[(yr, "tick differs")] += rel != 1.0
    if fine or (rel not in (None, 1.0)):
        rows.append((m["day"], m["sym"], m["ev"], m.get("out"), t955, t930, fine))
for yr in ("2025", "2026"):
    print(yr, {k[1]: v for k, v in cnt.items() if k[0] == yr})
print("flagged setups (day, sym, ev, out, tick955, tick930, fine-normal):")
for r in sorted(rows):
    print(*r)
print("coins:", Counter(r[1] for r in rows).most_common())
