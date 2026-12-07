#!/usr/bin/env python3
"""TK-943: the NATR proxy N (bps, first-take distance from the e1 fill) per joined trade, keyed by the signal ms and by the touch-fill ms.

  python3 natr.py <join.csv> <tk936 root> <out.csv>
"""
import csv
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from metalabel import natr_proxy  # noqa: E402

NP = natr_proxy(sys.argv[2])
with open(sys.argv[3], "w", newline="") as fo:
    w = csv.writer(fo)
    w.writerow(["sym", "t", "N"])
    n = 0
    for r in csv.DictReader(open(sys.argv[1])):
        N = NP.get((r["sym"], int(r["t"])))
        if N is None:
            continue
        w.writerow([r["sym"], r["t"], N])
        if r["t_fill"] == "1":
            w.writerow([r["sym"], r["t_entry"], N])
        n += 1
print(n, "trades with N")
