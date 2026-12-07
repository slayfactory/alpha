#!/usr/bin/env python3
"""TK-951: the variants file of the one engine batch (prereg PS-…): c5n, k5n1 (gate), xe cells at lat 4 (+ 0 / 200 for touch, model, eat), c5n + xx exits.

  python3 mkcells.py > cells.txt
"""
C5N = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1"
K1 = C5N.replace("e2=0.05", "e2=0")
out = [f"c5n {C5N}", f"k5n1 {K1}"]
lat_cells = [2, 3, 4] + list(range(11, 62))
for c in [1, 2, 3, 4] + list(range(11, 62)) + list(range(101, 141)):
    out.append(f"x{c} {K1} xe={c}")
for c in lat_cells:
    for lat in (0, 200):
        out.append(f"x{c}l{lat} {K1} xe={c} lat={lat}")
for c in range(201, 206):
    out.append(f"h{c} {C5N} xx={c}")
print("\n".join(out))
