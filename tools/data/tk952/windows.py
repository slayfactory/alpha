#!/usr/bin/env python3
"""TK-952: trade-row defects inside the TK-930 kept windows (used by TK-930/935/937/938/940/950), no download.

Per window: trade rows, zero-price / zero-size rows, rows that exactly repeat another row (same ms, price, size, side) — the provider's
2025 files carry every trade several times (part 2: ids × 3 vs Vision) — and the repeat factor (rows ÷ distinct rows).
usage: windows.py <tk930 run dir> <out csv>
"""
import csv
import json
import os
import sys

import numpy as np


def scan(z):
    t, px, q, bm = z["tr_t"], z["tr_px"], z["tr_qty"], z["tr_bm"]
    good = (px > 0) & (q > 0)
    n = int(len(t))
    if n == 0:
        return dict(rows=0, zero=0, distinct=0, repeat=0.0)
    rec = np.rec.fromarrays([t[good], px[good], q[good], bm[good]])
    u = np.unique(rec)
    return dict(rows=n, zero=int((~good).sum()), distinct=int(len(u)), repeat=round(float(good.sum()) / max(1, len(u)), 3))


def main(run, out):
    rows = []
    for ln in open(os.path.join(run, "meta.jsonl")):
        m = json.loads(ln)
        if m.get("status") != "ok" or "t" not in m:
            continue
        p = os.path.join(run, "w", f"{m['sym']}-{m['t']}.npz")
        if not os.path.exists(p):
            continue
        r = dict(sym=m["sym"], ev=m["ev"], src=m["src"], out=m["out"], day=m["day"], t=m["t"], hours=";".join(m["hours"]))
        r.update(scan(np.load(p)))
        rows.append(r)
    with open(out, "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)
    print(len(rows))


if __name__ == "__main__":
    main(*sys.argv[1:])
