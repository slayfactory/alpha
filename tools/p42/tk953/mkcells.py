#!/usr/bin/env python3
"""TK-953 (prereg PS-1229): the variants file of the one engine batch — c5n, gates g1 / g3, x2 looks (12 cells × m0 m1 m2 m3f50 m3f100), x2q 1 and lat 200 beside
(m0, m3f100), causal nulls 101…140 × m0, m2, m3f100.

  python3 mkcells.py > cells.txt
"""
C5N = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1"
LOOKS = [3, 4, 27, 46, 47, 50, 51, 23, 25, 24, 48, 36]
MODES = {"m0": "x2m=0", "m1": "x2m=1", "m2": "x2m=2", "a50": "x2m=3 x2f=50", "a100": "x2m=3 x2f=100"}
out = [f"c5n {C5N}", f"g1 {C5N} x2=999 x2m=1", f"g3 {C5N} x2=999 x2m=3 x2f=100"]
for c in LOOKS:
    for m, k in MODES.items():
        out.append(f"{m}c{c} {C5N} x2={c} {k}")
    for m in ("m0", "a100"):
        out.append(f"{m}c{c}q1 {C5N} x2={c} {MODES[m]} x2q=1")
        out.append(f"{m}c{c}l200 {C5N} x2={c} {MODES[m]} lat=200")
for c in range(101, 141):
    for m in ("m0", "m2", "a100"):
        out.append(f"{m}c{c} {C5N} x2={c} {MODES[m]}")
print("\n".join(out))
