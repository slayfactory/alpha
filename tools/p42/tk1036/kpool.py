#!/usr/bin/env python3
"""TK-1036 R0: the K pool (the trade is still open at the retest band entry t_in of TK-1029) under each engine cell; and the R pool (t_in at / after the cell's own exit).
  srv: PYTHONPATH=... python kpool.py <run root> <retests.csv>
"""
import csv
import sys

import lib as L

ROOT, RT = sys.argv[1], sys.argv[2]
tin = {}
for r in csv.DictReader(open(RT)):
    if r["t_in"]:
        tin[(r["w"], r["sym"], int(r["sig"]))] = (int(r["t_in"]), int(r["t_break"]))
for c in ("x_e25_cn", "a2_l1", "a8_l1", "a1_l1", "cn_s6p0_m2", "a8_l2", "a1_l2"):
    rr = L.rows(ROOT, c)
    for per in L.PER:
        x = L.sel(rr, per)
        k = sum(1 for r in x if (r["w"], r["sym"], r["sig"]) in tin and r["ent"] < tin[(r["w"], r["sym"], r["sig"])][0] < r["ext"])
        k15 = sum(1 for r in x if (r["w"], r["sym"], r["sig"]) in tin and r["ent"] < tin[(r["w"], r["sym"], r["sig"])][0] < r["ext"] and tin[(r["w"], r["sym"], r["sig"])][0] - tin[(r["w"], r["sym"], r["sig"])][1] <= 900_000)
        rp = sum(1 for r in x if (r["w"], r["sym"], r["sig"]) in tin and tin[(r["w"], r["sym"], r["sig"])][0] >= r["ext"])
        print(f"{c:11s} {per} n {len(x):3d} K {k:3d} (lag<=15min {k15:3d}) R {rp:3d} no-retest {len(x) - k - rp}")
