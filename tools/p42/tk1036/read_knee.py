#!/usr/bin/env python3
"""TK-1036 amendment 1 (B5): the titration cells A10 (rf 0.3 rk 0) and A11 (rf 0.4 rk 0) on L1 beside A2 (rf 0.2 rk 0) and A8 (rf 0.5 rk 0), all against the base; the pair reads of the amendment.
Same reader as read36.py (imported; argv = <run root of batch3> <retests.csv> <out dir>); pooled 16-month interval as extras.py.
"""
import json

import numpy as np

import lib as L
import read36 as RD

CELLS = ["a2_l1", "a10_l1", "a11_l1", "a8_l1"]
BASE = "x_e25_cn"


def pooled(c, b):
    rng = np.random.default_rng(1036)
    d = {per: (L.R.daily_sum(L.sel(c, per), per) - L.R.daily_sum(L.sel(b, per), per)) for per in L.PER}
    dr = {per: L._draws(d[per], rng) for per in L.PER}
    s = (dr["2025"] + dr["2026"]) / 16.0
    return float(sum(d[p].sum() for p in L.PER) / 16.0), float(np.percentile(s, 5)), float(np.percentile(s, 95))


def main():
    rows = {c: L.rows(RD.ROOT, c) for c in [BASE] + CELLS}
    res = dict(stats={c: {per: RD.stats(rows[c], per) for per in L.PER} for c in [BASE] + CELLS}, paired={}, pairs={}, pooled={})
    for i, c in enumerate(CELLS):
        res["paired"][f"{c} vs {BASE}"] = {per: RD.paired(rows[c], rows[BASE], per, 6036 + i) for per in L.PER}
        res["pooled"][c] = pooled(rows[c], rows[BASE])
    for i, (x, y) in enumerate((("a10_l1", "a2_l1"), ("a11_l1", "a10_l1"), ("a8_l1", "a11_l1"))):
        res["pairs"][f"{x} - {y}"] = {per: RD.paired(rows[x], rows[y], per, 7036 + i) for per in L.PER}
    json.dump(res, open(f"{RD.OUT}/knee-read.json", "w"), indent=1, default=float)
    print("ok")


if __name__ == "__main__":
    main()
