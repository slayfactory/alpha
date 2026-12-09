#!/usr/bin/env python3
"""TK-956 amendment 4 (PS-1272 / PS-1273): coverage of an xk engine batch by the candidate set — per window × cell, the traded (sym, sig_ms)
keys that are NOT candidates (never scored by the model; expected 0), and the base c0z keys outside the candidate set. Keys only, no P&L.

  python3 cand_keys.py <x root, e.g. /data/tk956/x0all> <cand root, e.g. /data/tk956/cand/run>
"""
import csv
import os
import sys


def keys(p):
    return {(r["sym"], r["sig_ms"]) for r in csv.DictReader(open(p))} if os.path.exists(p) else None


def main(root, cand):
    tot = {}
    for sub in ("y25", "y26"):
        for w in sorted(d for d in os.listdir(f"{root}/{sub}") if os.path.isdir(f"{root}/{sub}/{d}")) if os.path.isdir(f"{root}/{sub}") else []:
            c = keys(f"{cand}/{w}/c0z/short-trades.csv")
            if c is None or not os.path.isdir(f"{root}/{sub}/{w}"):
                print(w, "no candidate set")
                continue
            for cell in sorted(c for c in os.listdir(f"{root}/{sub}/{w}") if os.path.isdir(f"{root}/{sub}/{w}/{c}")):
                x = keys(f"{root}/{sub}/{w}/{cell}/short-trades.csv")
                if x is None:
                    continue
                miss = x - c
                t = tot.setdefault(cell, [0, 0])
                t[0] += len(x)
                t[1] += len(miss)
                if miss:
                    print(f"{w} {cell}: {len(miss)} of {len(x)} traded keys outside the candidate set, e.g. {sorted(miss)[:3]}")
    for cell, (n, m) in sorted(tot.items()):
        print(f"total {cell}: traded {n}, outside the candidate set {m}")


if __name__ == "__main__":
    main(*sys.argv[1:3])
