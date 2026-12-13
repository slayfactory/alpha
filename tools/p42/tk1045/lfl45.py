#!/usr/bin/env python3
"""TK-1045 like-for-like cuts of the F-cells from the stored compact monthly table (robust_h383.md): each cell without its OWN best 1/2/3 months
(the base without ITS own best months), F-cell minus control, quarters. No engine rerun.
usage: python lfl45.py kb/task/TK-1045/result/robust/robust_h383.md"""
import re
import sys

txt = open(sys.argv[1], encoding="utf-8").read().split("## Compact monthly table")[1]
rows = [l for l in txt.splitlines() if re.match(r"\| 20\d\d-\d\d ", l)]
hdr = [c.strip() for c in [l for l in txt.splitlines() if l.startswith("| month")][0].strip("|").split("|")][1:]
months, pnl, base = [], {c: [] for c in hdr}, []
for l in rows:
    cs = [c.strip() for c in l.strip("|").split("|")]
    months.append(cs[0])
    for c, v in zip(hdr, cs[1:]):
        p, d = (float(x) for x in v.split("/"))
        pnl[c].append(p)
        if c == hdr[0]:
            base.append(p - d)          # base month = cell P&L - delta vs base
n = len(months)


def wo(xs, k):
    return sum(sorted(xs)[:-k]) / (len(xs) - k) if k else sum(xs) / len(xs)


print(f"months {n}; base {sum(base) / n:+.2f} pp a month")
print("| cell | all | w/o best 1 | w/o best 2 | w/o best 3 | base w/o own best 1 / 2 / 3 |")
print("|---|---|---|---|---|---|")
for c in hdr:
    print(f"| {c} | {wo(pnl[c], 0):+.2f} | {wo(pnl[c], 1):+.2f} | {wo(pnl[c], 2):+.2f} | {wo(pnl[c], 3):+.2f} | {wo(base, 1):+.2f} / {wo(base, 2):+.2f} / {wo(base, 3):+.2f} |")
d = [a - b for a, b in zip(pnl["f1n"], pnl["f0n"])]
i = max(range(n), key=lambda j: d[j])
print(f"F1n - F0n: {sum(d):+.1f} pp over {n} months; best {months[i]} {d[i]:+.1f}; other {n - 1} months {sum(d) - d[i]:+.1f}")
