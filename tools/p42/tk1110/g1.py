#!/usr/bin/env python3
"""TK-1110 gate G1 (protocol §5): the grid's base cells equal the reader.
   python3 g1.py <R0a dir> <R0b dir> <R0d_k0n dir> [src dir]
K0N + e 615 trades in the 16 buckets (+ 21 in the 17th = 636 in top.csv) Σ +50.47, 17th bucket -2.26; K5N + e 528, +61.60, 17th -1.03; `cn_s6p0_m2` Δ +33.4 (Σ over the 16 buckets, TK-1107 reader-check.md);
every monthly net of the first 15 buckets of the K0N base within 0.01 pp of `kb/task/TK-1003/data/months_k0n.csv` ('everything'). Exit 1 on a miss."""
import csv, sys, os

def rows(d):
    with open(os.path.join(d, "top.csv"), newline="", encoding="utf-8") as f:
        return {r["keys"]: r for r in csv.DictReader(f)}

def main():
    a, b, d = sys.argv[1], sys.argv[2], sys.argv[3]
    src = sys.argv[4] if len(sys.argv) > 4 else os.path.join(os.path.dirname(__file__), "..", "..", "..")
    ok = True
    def chk(name, got, want, tol):
        nonlocal ok
        good = abs(got - want) <= tol
        ok &= good
        print(f"{'OK  ' if good else 'FAIL'} {name}: grid {got:.4f} reader {want:.4f} (tol {tol})")
    k0, k5 = rows(a), rows(b)
    base0, base5 = k0["x_e25_cn"], k5["k5n_e25"]
    chk("K0N trades, 16 buckets (top.csv counts all 17: 615 + 21)", float(base0["trades"]) - 21, 615, 0)
    chk("K0N sum of 16 buckets %", float(base0["sum16"]), 50.47, 0.006)
    chk("K0N 17th bucket %", float(base0["b17"]), -2.264, 0.006)
    chk("K5N trades, 16 buckets (top.csv counts all 17: 528 + 17)", float(base5["trades"]) - 17, 528, 0)
    chk("K5N sum of 16 buckets %", float(base5["sum16"]), 61.60, 0.006)
    chk("K5N 17th bucket %", float(base5["b17"]), -1.03, 0.006)
    c = rows(d)["cn_s6p0_m2"]
    chk("cn_s6p0_m2 minus base (Σ 16 buckets, pp)", float(c["sum16"]) - float(base0["sum16"]), 33.4, 0.06)
    ref = os.path.join(src, "kb", "task", "TK-1003", "data", "months_k0n.csv")
    with open(ref, newline="", encoding="utf-8") as f:
        ms = [float(r["everything"]) for r in csv.DictReader(f)]
    worst = 0.0
    for i in range(min(15, len(ms))):   # months 1..15 (2025-08 .. 2026-10); the reference's 2026-11 is the calendar month, the grid's 16th bucket ends on 13.11 (the 17th starts 14.11)
        worst = max(worst, abs(float(base0[f"m{i+1:02d}"]) - ms[i]))
    chk("K0N monthly nets of the first 15 buckets vs months_k0n.csv, worst month difference pp", worst, 0.0, 0.01)
    print("G1", "PASS" if ok else "FAIL")
    sys.exit(0 if ok else 1)

main()
