#!/usr/bin/env python3
"""TK-1125 R7 item 2 (glue only, no computing): the E1 base's stored fills (`fills-base.csv.gz`: coin, window_D, t_in, t_out, ...) as a walker fills file
(`#meta` line + the walker's columns, `t_out0` = the stored exit time; every column the count does not read is 0), and the E1 stored capitals (`base-per-coin.csv`) as `coin,capital`.
The count itself is `alpha-wick capital` (Rust). Usage: python r7_capital_e1_fills.py <e1-exit-grid dir> <out dir>"""
import csv
import gzip
import os
import sys

src, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
ids = {}
n = 0
with gzip.open(os.path.join(src, "fills-base.csv.gz"), "rt") as f, open(os.path.join(out, "fills-e1.tsv"), "w", newline="") as o:
    rd = csv.DictReader(f)
    rows = list(rd)
    o.write("#meta phase=0 ms0=1791936000000 ms1=1794614400000 off=172800 lad=0.5 base=e1-composed rows=%d\n" % len(rows))
    o.write("coin\tsym\tD\twend\tsrc\trung\tsd\tie\tt_in\tp_in\tlevel\tcentre\tsigma\tunit\tsec\tnatf\tcap\tt_out0\n")
    for r in rows:
        cid = ids.setdefault(r["coin"], len(ids) + 1)
        o.write("\t".join([str(cid), r["coin"], r["window_D"], "0", "0", r["rung"], "1", str(n), r["t_in"], "0", "0", "0", "0", "0", "0", "0", "0", r["t_out"]]) + "\n")
        n += 1
with open(os.path.join(src, "base-per-coin.csv"), newline="") as f, open(os.path.join(out, "stored-e1.csv"), "w") as o:
    o.write("coin,capital,cap_src\n")
    for r in csv.DictReader(f):
        o.write("%s,%.1f,e1\n" % (r["coin"], float(r["capital"])))
print("fills", n, "coins", len(ids))
