#!/usr/bin/env python3
"""TK-979 sizing (no outcome): V2 events a month from `v2.py count` → markdown. sizing.py <cnt dir> [wall100.txt]"""
import glob
import json
import os
import sys

src = sys.argv[1]
w100 = set(open(sys.argv[2]).read().split()) if len(sys.argv) > 2 else set()
tot, sub = {}, {}
n = 0
for p in glob.glob(f"{src}/*.json"):
    s = os.path.basename(p)[:-5]
    n += 1
    for k, v in json.load(open(p)).items():
        tot[k] = tot.get(k, 0) + v
        if s in w100:
            sub[k] = sub.get(k, 0) + v
months = sorted({k.split("|")[3] for k in tot})
full = [m for m in months if "2025-07" <= m <= "2026-11"]
print(f"coins {n}; months {months[0]} … {months[-1]}; mean over the {len(full)} full months 2025-07 … 2026-11\n")
print("| set | W | Z | NATR < 0,45 | 0,45–1 | 1–2 | > 2 % | ≥ 1 % per month |")
print("|---|---|---|---|---|---|---|---|")
for nm, T in (("all coins", tot), ("100 wall coins", sub)):
    for w in (60, 240, 1440):
        for z in (100, 10):
            row = [0.0] * 4
            for k, v in T.items():
                f = k.split("|")
                if int(f[0]) == w and int(f[1]) == z and f[3] in full:
                    row[int(f[2])] += v / len(full)
            print(f"| {nm} | {w} | {z} | " + " | ".join(f"{x:,.0f}" for x in row) + f" | {row[2] + row[3]:,.0f} |")
print("\nV2 primary (all coins, W 60, Z 100, NATR ≥ 1 %) by month:")
print(" · ".join(f"{m}: {sum(v for k, v in tot.items() if k.startswith('60|100|') and k.split('|')[2] in '23' and k.endswith(m))}" for m in months))
