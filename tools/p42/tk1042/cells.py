#!/usr/bin/env python3
"""TK-1042 (PS-1382): the cell files of the four stage-2 batches. Each file = the 2 stored controls (byte gate G-off) + the A8 L1 / L2 comparators (byte-equal to the TK-1036 stage-1 cells) + the batch cells.
L1 = x_e25_cn, L2 = cn_s6p0_m2 (`/data/tk1024/cells1024.txt`); the return block of the graph is `rf 0.2 rs 0 rk 1`, the cell keys are appended to the stored line (as tools/p42/tk1036/cells.py).
  python3 cells.py /data/tk1024/cells1024.txt b1 > cells-b1.txt     (b1 = A8m, A12; b2 = D01, D03, A5, A6; b3 = B1, B2, B6 + taker lines; b4 = B3, B4, B5; all = the four, for the smoke slice)
"""
import sys

L = {"l1": "x_e25_cn", "l2": "cn_s6p0_m2"}
GATE = [("a8", "l1", "rf=0.5 rk=0"), ("a8", "l2", "rf=0.5 rk=0")]
RRE = "rre=1 rrb=1"
BATCH = {
    "b1": [("a8m", "l1", "rf=0.5 rk=0 rm=1 rx=0.06"), ("a8m", "l2", "rf=0.5 rk=0 rm=1 rx=0.06"), ("a12", "l1", "rf=0.75 rk=0"), ("a12", "l2", "rf=0.75 rk=0")],
    "b2": [("d01", "l1", "rw=15 rwd=0.1 rwt=0.5"), ("d03", "l1", "rw=15 rwd=0.3 rwt=0.5"), ("a5", "l1", "rw=5 rwd=1 rwt=0.5"), ("a5", "l2", "rw=5 rwd=1 rwt=0.5"),
           ("a6", "l1", "rw=15 rwd=1 rwt=0.5"), ("a6", "l2", "rw=15 rwd=1 rwt=0.5")],
    "b3": [("b1", "l1", f"{RRE} rrd=0.3 rrw=15 rrz=0.5"), ("b2", "l1", f"{RRE} rrd=0.3 rrw=15 rrn=1"), ("b6", "l1", f"{RRE} rrd=0.3 rrw=15 rrz=1.0"),
           ("b1t", "l1", "rre=2 rrb=1 rrd=0.3 rrw=15 rrz=0.5"), ("b2t", "l1", "rre=2 rrb=1 rrd=0.3 rrw=15 rrn=1")],
    "b4": [("b3", "l1", f"{RRE} rrd=0 rrw=15 rrz=0.5"), ("b4", "l1", f"{RRE} rrd=0 rrw=15 rrn=1"), ("b5", "l1", f"{RRE} rrd=0 rrw=3 rrn=1")],
}
BATCH["all"] = BATCH["b1"] + BATCH["b2"] + BATCH["b3"] + BATCH["b4"]          # the smoke slice runs every cell once
lines = {ln.split()[0]: ln.rstrip("\n") for ln in open(sys.argv[1]) if ln.strip()}
out = [lines[L["l1"]], lines[L["l2"]]]
for a, ln, keys in GATE + BATCH[sys.argv[2]]:
    out.append(f"{a}_{ln} {lines[L[ln]].split(' ', 1)[1]} {keys}")
print("\n".join(out))
