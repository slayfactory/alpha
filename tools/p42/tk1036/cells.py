#!/usr/bin/env python3
"""TK-1036 (protocol PS-1378): the cell file of the param-only engine batch = 2 stored controls (verbatim, the G-off gate) + 14 cells A1 A2 A3 A4 A7 A8 A9 x L1 / L2.
L1 = x_e25_cn, L2 = cn_s6p0_m2 (`/data/tk1024/cells1024.txt`); the return block of the graph is `rf 0.2 rs 0 rk 1`, the cell keys are appended to the line.
  python3 cells.py /data/tk1024/cells1024.txt > cells1036.txt
"""
import sys

A = {"a1": "rf=0 rk=0", "a2": "rk=0", "a3": "rs=30", "a4": "fp=50 fz=0 fza=0 fzr=0 fzf=-1", "a7": "rf=0.1", "a8": "rf=0.5 rk=0", "a9": "rf=1.0 rk=0"}
L = {"l1": "x_e25_cn", "l2": "cn_s6p0_m2"}
lines = {ln.split()[0]: ln.rstrip("\n") for ln in open(sys.argv[1]) if ln.strip()}
out = [lines[L["l1"]], lines[L["l2"]]]
for ln in ("l2", "l1"):                                   # the critic's order (a1, a8 first on L2); one pass reads all of them
    for a in ("a1", "a8", "a2", "a9", "a3", "a4", "a7"):
        key = lines[L[ln]].split(" ", 1)[1]
        out.append(f"{a}_{ln} {key} {A[a]}")
print("\n".join(out))
