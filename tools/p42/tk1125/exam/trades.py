"""Glue: TK-1125, version 4's (a third) single trades of 19 - 25 December as the site's set file holds them, the walk on the tape
beside the coordinator's listing on the walk without it. Lists, computes nothing but the hold and the GMT+4 clock.
usage (srv): python3 -I trades.py <new out/4> <old out/4>"""
import csv
import datetime as dt
import gzip
import json
import sys


def read(d):
    with gzip.open(d + "/sets/0-f10t-100.json.gz") as f:
        rows = json.load(f)["rows"]
    with open(d + "/lots.tsv") as f:
        p_in = {(r["coin"], int(r["t_in_ms"])): float(r["p_in"]) for r in csv.DictReader(f, delimiter="\t")}
    return {(r[0], r[1]): (r, p_in[(r[0], r[1])]) for r in rows}


new, old = read(sys.argv[1]), read(sys.argv[2])
print("coin\tside\tfilled_gmt4\tin\tout\thold_ms\ttake_price\tusd\tusd_old_walk")
tot = [0.0, 0.0]
for k in sorted(set(new) | set(old), key=lambda k: k[1]):
    r, p_in = new.get(k) or old[k]
    t = dt.datetime.fromtimestamp(r[1] / 1000, dt.timezone(dt.timedelta(hours=4)))
    money = []
    for i, book in enumerate((new, old)):
        x = book.get(k)
        tot[i] += x[0][4] if x else 0.0
        money.append(f"{x[0][4]:+.2f}" if x else "-")
    print(r[0], "long" if r[2] == 1 else "short", t.strftime("%d.%m %H:%M:%S.") + f"{r[1] % 1000:03d}", f"{p_in:.6g}",
          f"{r[5]:.6g}", r[10] - r[1], f"{r[11][1]:.6g}" if r[11] else "-", *money, sep="\t")
print("total", *[""] * 6, f"{tot[0]:+.2f}", f"{tot[1]:+.2f}", sep="\t")
