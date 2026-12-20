#!/usr/bin/env python3
"""TK-1125 retune stage 3: the calibration sample of SPEC section 2 item 4 (glue; our reading, written in the README before stage 3).
2 000 stage-1 cells stratified by the tune score S of the reducer (10 deciles x 200) on 10 of the 32 filter points
(our reading: the first ten, fpt 0..9 = the first ten points of the filter Sobol sequence, 5 120 cells).
Cells sorted by S descending (ties by id), cut into 10 equal deciles of 512; from each decile the 200 positions
floor((i + 0.5) * 512 / 200). No random draw. Never a selection input (reported as tune -> check rank correlation only).
usage: calib_sample.py cells-scored.tsv s1/cells.tsv out_ids.txt"""
import csv, sys
scored, cells, out = sys.argv[1:4]
S = {}
for r in csv.DictReader(open(scored, encoding="utf8"), delimiter="\t"):
    if r["stage"] == "s1":
        S[r["cell"].split(":")[-1]] = float(r["S"])
fpt = {r["cell"]: int(r["fpt"]) for r in csv.DictReader(open(cells, encoding="utf8"), delimiter="\t")}
ids = [c for c in fpt if fpt[c] < 10 and c in S]
assert len(ids) == 5120, len(ids)
ids.sort(key=lambda c: (-S[c], int(c)))
pick = []
for d in range(10):
    dec = ids[d * 512:(d + 1) * 512]
    pick += [dec[int((i + 0.5) * 512 / 200)] for i in range(200)]
assert len(set(pick)) == 2000
open(out, "w").write("\n".join(sorted(pick, key=int)) + "\n")
print("calibration ids", len(pick))
