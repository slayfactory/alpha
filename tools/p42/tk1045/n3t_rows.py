#!/usr/bin/env python3
"""TK-1045 (PS-1385 section 5.3, engine stage of N3t): 400 timing-null draws for the headline F1n. Each draw gives every touched setup (k 6, pool rows with a +6R touch inside 24 h of the fill) the hold time of another
touched setup (a permutation of H1's own hold times: touch -> first 1-h close >= SMA20, cap-ended ones = cap - touch), cut at its own 24 h cap; the row = touch + hold (no row when it reaches the cap: the engine's own `fzt`).
Cells: the F1n structure keys (fp=50 fz=0 fza=-1 fzf=-1 fzs=6 fzt=1440) + xx=<id>; ids 5001..5400; batches of 200: xe_n3t_<i>.csv + cells_n3t_<i>.txt in <out>.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python n3t_rows.py <h383 out dir> <nulls out dir>
"""
import json
import sys

import numpy as np

import btc_xx as B
import common45 as K

h383, out = sys.argv[1], sys.argv[2]
pool = K.pool()
paths = json.load(open(f"{h383}/paths_h383.json"))
CAP = 24 * K.HOUR
idx = [i for i, p in enumerate(paths) if p["6"] is not None]
touch = {i: paths[i]["6"]["touch"] for i in idx}
cap_end = {i: pool[i]["ent"] + CAP for i in idx}
hold = np.array([(paths[i]["6"]["h1"] if paths[i]["6"]["h1"] is not None else cap_end[i]) - touch[i] for i in idx])
rng = np.random.default_rng(1045384)
bl = B.base_line()
for part in range(2):
    rows, lines = [], [f"x_e25_cn {bl}"]
    for c in range(5001 + 200 * part, 5201 + 200 * part):
        perm = rng.permutation(len(idx))
        for j, i in enumerate(idx):
            t = touch[i] + int(hold[perm[j]])
            if t < cap_end[i]:
                rows.append(f"{c},{pool[i]['sym']},{pool[i]['sig']},{t}")
        lines.append(f"n3t_{c} {bl} fp=50 fz=0 fza=-1 fzf=-1 fzs=6 fzt=1440 xx={c}")
    open(f"{out}/xe_n3t_{part}.csv", "w").write("cell,sym,sig_ms,t_ms\n" + "\n".join(rows) + "\n")
    open(f"{out}/cells_n3t_{part}.txt", "w").write("\n".join(lines) + "\n")
print("touched setups", len(idx), "hold quantiles h", np.percentile(hold / K.HOUR, [10, 50, 90]).round(2))
