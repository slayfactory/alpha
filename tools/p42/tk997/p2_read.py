#!/usr/bin/env python3
"""TK-997 count 2 reader: tables from p2.json (counts first, then three lines, pp a month by year, ceiling beside always-fires, the twin percentile).  python3 p2_read.py p2.json"""
import json
import sys
from collections import Counter

import numpy as np

DAYS = {"2025": 153.0, "2026": 317.0}
MON = 30.44
CLS = ("stop", "small", "win")


def mo(y):
    return (sum(DAYS.values()) if y == "all" else DAYS[y]) / MON


def yr(x):
    return "2025" if x["part"] == "2025" else "2026"


def main(p):
    R = [x for x in json.load(open(p)) if x["ok"]]
    print("recon max", max(x["recon"] for x in R), "| trades", len(R), Counter(x["cl"] for x in R), "| 'both' line", sum(x["line"] == "both" for x in R))
    for g, key in (("A (cluster starts in the life, 78)", "hA"), ("C (running at the entry, 23)", "hC"), ("U (A or C windows)", "hU")):
        S = [x for x in R if x[key]["nfill"] > 0]
        inA = {"hA": "A", "hC": "C", "hU": None}[key]
        pop = [x for x in R if (x["A"] if key == "hA" else (x["C"] if key == "hC" else (x["A"] or x["C"])))]
        print(f"\n=== Hold H, group {g}: trades in group {len(pop)} (covered {sum(x['cov'] for x in pop)}) · with ≥ 1 take fill inside a running cluster {len(S)} · fills {sum(x[key]['nfill'] for x in S)} · cut {sum(x[key]['cut'] for x in S)} ===")
        print("count by class of the ENGINE result: group → with take inside (trades · fills):", {c: (sum(1 for x in pop if x['cl'] == c), sum(1 for x in S if x['cl'] == c), sum(x[key]['nfill'] for x in S if x['cl'] == c)) for c in CLS})
        print("by year (trades with take inside · fills):", {y: (sum(1 for x in S if yr(x) == y), sum(x[key]['nfill'] for x in S if yr(x) == y)) for y in DAYS})
        for line, sel in (("K0N + e (all 616 records)", lambda x: True), ("K5N + e (records of both lines)", lambda x: x["line"] == "both")):
            print(f"-- {line}: three lines Σ Δ % (n changed) | always-fires pp a month (ceiling = Σ positive Δ, pp a month) by year")
            for y in ("2025", "2026", "all"):
                T = [x for x in S if sel(x) and (y == "all" or yr(x) == y)]
                if not T:
                    print(f"   {y}: none")
                    continue
                parts = []
                for c in CLS:
                    Q = [x[key]["dpct"] for x in T if x["cl"] == c]
                    parts.append(f"{c} n {len(Q)} Σ {sum(Q):+.2f} %")
                allv = [x[key]["dpct"] for x in T]
                print(f"   {y}: " + " · ".join(parts) + f" | always {sum(allv) / mo(y):+.2f} pp | ceiling {sum(v for v in allv if v > 0) / mo(y):+.2f} pp (n positive {sum(1 for v in allv if v > 0)} of {len(allv)}) | -1bp floor {(sum(allv) - 0.01 * len(allv)) / mo(y):+.2f}")
    # twin for A
    S = [x for x in R if x["hA"]["nfill"] > 0 and "twin" in x]
    if S:
        real = sum(x["hA"]["dpct"] for x in S)
        tw = np.array([sum(x["twin"][i] for x in S) for i in range(1000)])
        print(f"\nTwin (same trades, same window lengths at a random place of the life, 1000 draws): real Σ Δ {real:+.2f} % ; twin mean {tw.mean():+.2f} sd {tw.std():.2f}; share of twin draws ≥ real {np.mean(tw >= real) * 100:.1f} %")
        for y in DAYS:
            Sy = [x for x in S if yr(x) == y]
            if Sy:
                ry = sum(x["hA"]["dpct"] for x in Sy)
                ty = np.array([sum(x["twin"][i] for x in Sy) for i in range(1000)])
                print(f"   {y}: real {ry:+.2f} % | twin mean {ty.mean():+.2f} | share twin ≥ real {np.mean(ty >= ry) * 100:.1f} %")
    # opposite X
    print("\n=== Opposite X: exit the whole position at the START of the first cluster in the life (group A) ===")
    A = [x for x in R if x["A"] and "x" in x]
    print("changed:", sum(x["x"]["changed"] for x in A), "of", len(A), "| cut", sum(x["x"]["cut"] for x in A))
    for line, sel in (("K0N + e", lambda x: True), ("K5N + e", lambda x: x["line"] == "both")):
        for y in ("2025", "2026", "all"):
            T = [x for x in A if sel(x) and (y == "all" or yr(x) == y)]
            parts = [f"{c} n {sum(1 for x in T if x['cl'] == c)} Σ {sum(x['x']['dpct'] for x in T if x['cl'] == c):+.2f} %" for c in CLS]
            v = [x["x"]["dpct"] for x in T]
            print(f"   {line} {y}: " + " · ".join(parts) + f" | always {sum(v) / mo(y):+.2f} pp | ceiling {sum(a for a in v if a > 0) / mo(y):+.2f} pp (positive {sum(1 for a in v if a > 0)} of {len(v)})")


if __name__ == "__main__":
    main(sys.argv[1])
