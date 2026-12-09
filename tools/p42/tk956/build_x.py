#!/usr/bin/env python3
"""TK-956 (prereg PS-1240): the ONE engine batch of steps 2 and 3 on the K5N base — cells + the P42_XE file.

  python3 build_x.py <apply/fires.csv> <outcome/res/xk.csv> <out dir>   → <out>/cells.txt, <out>/xe.csv, <out>/cells.json

Step 2 (fires at our L, t_ms = the fire frame; the engine adds the 4-ms latency): per scorer s ∈ {wf, rule} (lomo dropped, amendment 09.12)
  xe-s  cell 40i: the whole entry at the fire (setups without a fire trade as base)
  x2-s  cell 41i: lot 2 at the fire, mode 3 (add-on), size 100 % of lot 1, fill rule 1 (= xe)
Step 3: skip (xk) of the flagged K5N setups, cells 511 / 512 (stop, q 10 / 20 %), 521 / 522 (minus, q 10 / 20 %).

  python3 build_x.py k0 <outcome/res/xk0.csv> <out dir>   (amendment 09.12, critic C5) → cells c0z + xk611 / 612 / 613 / 621 / 622 / 623 on c0z
"""
import csv
import json
import os
import sys

C5N = ("tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1")
SC = {"wf": 1, "rule": 3}  # lomo (2) dropped by the amendment of 09.12
XK = {"11": 511, "12": 512, "21": 521, "22": 522}
C0Z = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0 t24=0 fw=30 fx=240 nc24=0 s=2.5"  # = /data/tk957/cells.txt c0z
XK0 = {"11": 611, "12": 612, "13": 613, "21": 621, "22": 622, "23": 623}  # 13 / 23 = q_lev (amendment 3)


def write(out, cells, rows):
    os.makedirs(out, exist_ok=True)
    with open(f"{out}/cells.txt", "w") as f:
        for n, c in cells:
            f.write(f"{n} {c}\n")
    with open(f"{out}/xe.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for c, s, sg, t in sorted(set(rows)):
            f.write(f"{c},{s},{sg},{t}\n")
    json.dump(dict(cells=[n for n, _ in cells], rows=len(set(rows))), open(f"{out}/cells.json", "w"))
    print(len(cells), "cells", len(set(rows)), "rows")


def k0(xk0, out):
    cells = [("c0z", C0Z)] + [(f"xk{c}", f"{C0Z} xk={c}") for c in XK0.values()]
    rows = [(XK0[r["cell"]], r["sym"], int(r["sig_ms"]), int(r["t_ms"])) for r in csv.DictReader(open(xk0))]
    write(out, cells, rows)


def main(fires, xk, out):
    cells = [("c5n", C5N)]
    rows = []
    for s, i in (SC.items() if fires != "-" else []):
        cells.append((f"xe{i}", f"{C5N} xe={400 + i}"))
        cells.append((f"x2{i}", f"{C5N} x2={410 + i} x2m=3 x2f=100 x2q=1"))
    for r in (csv.DictReader(open(fires)) if fires != "-" else []):  # «-»: no step-2 fires (the step-3-only batch, amendment 09.12)
        if r["scorer"] not in SC:
            continue
        i = SC[r["scorer"]]
        for c in (400 + i, 410 + i):
            rows.append((c, r["sym"], int(r["sig_abs"]), int(r["t_ms"])))
    if os.path.exists(xk):
        for k, c in XK.items():
            cells.append((f"xk{c}", f"{C5N} xk={c}"))
        for r in csv.DictReader(open(xk)):
            rows.append((XK[r["cell"]], r["sym"], int(r["sig_ms"]), int(r["t_ms"])))
    write(out, cells, rows)


if __name__ == "__main__":
    if sys.argv[1] == "k0":
        k0(*sys.argv[2:4])
    else:
        main(*sys.argv[1:4])
