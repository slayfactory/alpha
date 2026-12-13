#!/usr/bin/env python3
"""TK-1053 compaction of a null batch (N3t-S, headline H1 = s10k6, share 10): for every draw cell Δ pp a month vs the base `x_e25_cn` of the same batch per year on reading A and reading B (lib53) and the
per-touch statistic (mean of (cell net - base net) / (fp / 100) over the touched setups, bps of far notional, per year and pooled). The raw engine output of the batch lives in /dev/shm and is removed after this step;
the draw rows (xe csv) and the cells file stay in /data/tk1053/out, so any draw is reproducible with the frozen binary.

  srv: PYTHONPATH=/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python nullread53.py <batch run root> <cells file> <touched_keys.json> <out json>
"""
import json
import sys

import numpy as np

import lib as L
import lib53 as Z

root, cells_file, tk, out = sys.argv[1:5]
touched = {tuple(x) for x in json.load(open(tk))}
base_all = Z.all_rows(root, "x_e25_cn")
base = Z.reading_a(base_all)
res = {}
for ln in open(cells_file):
    nm = ln.split(" ", 1)[0]
    if nm == "x_e25_cn":
        continue
    al = Z.all_rows(root, nm)
    a, b = Z.reading_a(al), Z.reading_b(al, base_all)
    pt = Z.per_touch(al, base_all, touched, 10)
    allpt = pt["2025"] + pt["2026"]
    res[nm] = [L.pp(a, p) - L.pp(base, p) for p in L.PER] + [L.pp(b, p) - L.pp(base, p) for p in L.PER] + \
              [float(np.mean(pt[p])) if pt[p] else float("nan") for p in L.PER] + [float(np.mean(allpt)) if allpt else float("nan"), len(allpt)]
json.dump(res, open(out, "w"))
print(len(res), "draws read; base n", len(base))
