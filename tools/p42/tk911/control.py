#!/usr/bin/env python3
"""TK-911 control for SP14 after (п. 45: is the spot confirmation more than «the trade already works»?): 2 × 2 of
futures 1m close of the entry minute below L × spot 1m close of the entry minute below L_s (sp14a) — n, Σ $, mean $, stops per base and year.

  python3 control.py <tickf.csv>
"""
import collections
import csv
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk908"))
import bars42 as B  # noqa: E402
import nested as N  # noqa: E402


def main(inp):
    cache = {w: c for _, w, _, _, _, _, c in N.windows()}
    rows = [r for r in csv.DictReader(open(inp)) if r["sp14a"] != ""]
    memo = {}
    for r in rows:
        k = (r["w"], r["sym"])
        if k not in memo:
            memo[k] = B.load_full(f"{cache[r['w']]}/{r['sym']}.b42")[1][3]
        c = memo[k][int(r["entry_min"])]
        r["fc"] = int(0 < c < int(r["lvl_px"]))
    print("| base | year | futures close < L | spot close < L_s | n | Σ $ | mean $ | stops |")
    print("|---|---|---|---|---|---|---|---|")
    for cell in N.CELLS:
        for y in ("2025", "2026"):
            g = collections.defaultdict(list)
            for r in rows:
                if r["cell"] == cell and r["year"] == y:
                    g[(r["fc"], int(r["sp14a"]))].append(r)
            for (a, b), z in sorted(g.items()):
                v = [float(r["pnl"]) for r in z]
                print(f"| {cell} | {y} | {'yes' if a else 'no'} | {'yes' if b else 'no'} | {len(v)} | {N.fm(sum(v))} | {N.fm(np.mean(v), 2)} | {sum(r['kind'] == 'stop' for r in z)} |")


if __name__ == "__main__":
    main(sys.argv[1])
