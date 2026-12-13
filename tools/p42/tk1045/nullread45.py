#!/usr/bin/env python3
"""TK-1045 compaction of a null batch: for every draw cell the Δ pp a month vs the base `x_e25_cn` of the same batch per year (lib.pp on first-come rows, the same statistic as the cells of read45), written to <out>.
The raw engine output of a null batch lives in /dev/shm (scratch, removed after this step); the draw rows (xe csv) and the cells file stay in /data/tk1045/out/nulls, so any draw is reproducible with the frozen binary.

  srv: PYTHONPATH=/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python nullread45.py <batch run root> <cells file> <out json>
"""
import json
import sys

import lib as L
import rows45 as W

root, cells_file, out = sys.argv[1:4]
base = W.light_rows(root, "x_e25_cn")
res = {}
for ln in open(cells_file):
    nm = ln.split(" ", 1)[0]
    if nm == "x_e25_cn":
        continue
    rr = W.light_rows(root, nm)
    res[nm] = [L.pp(rr, p) - L.pp(base, p) for p in L.PER] + [sum(1 for _ in rr)]
json.dump(res, open(out, "w"))
print(len(res), "draws read; base n", len(base))
