#!/usr/bin/env python3
"""TK-1045 Gate G0-a / G0-d (engine side): the `xx` row counter of every cell (meta.json `xx_[row,no_row]`, summed over the 14 windows; the empty cell must read [0, n]) and the number of positions whose exit
was DRIVEN by an xx row (the `tx place` order sits exactly at the row's decision tick) on the pool rows with entries <= 13.11.2026. For the F-cells with the far part this reproduces the reach counts of reach_f.py
(under `fzf -1`, S 6 %: 105 at +6R, 216 at +4R; under `fzf 0`: 13 / 14 at +6R, 26 / 27 at +4R; the H3 arm = the touch itself), now by the engine.

  srv: PYTHONPATH=/data/tk1045/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python g0meta45.py <run root> <xe csv> <cells comma>
"""
import csv
import json
import sys

import common45 as K
import ev_tape as T

root, xe, cells = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
cid = {}
for ln in open(f"{root}/../cells_{'h418' if 'h418' in root else 'h383'}.txt"):
    nm, rest = ln.rstrip("\n").split(" ", 1)
    cid[nm] = int(rest.split("xx=")[1].split()[0]) if "xx=" in rest else None
rows = {}
for r in csv.DictReader(open(xe)):
    rows[(int(r["cell"]), r["sym"], int(r["sig_ms"]))] = int(r["t_ms"])
for c in cells:
    used = nrow = 0
    driven = set()
    for w in K.WINS:
        m = json.load(open(f"{root}/{w}/{c}/meta.json"))["short"].get("xx_[row,no_row]", [0, 0])
        used += m[0]
        nrow += m[1]
        b = T.ms_of(T.WINDOWS[w][0])
        lo, hi = T.WINDOWS[w][1], T.WINDOWS[w][2]
        own = {(r["sym"], r["level"], r["sig_ms"]) for r in csv.DictReader(open(f"{root}/{w}/{c}/short-trades.csv")) if lo <= T.day_str(b + int(r["entry_ms"])) <= hi and T.day_str(b + int(r["entry_ms"])) <= K.LAST_DAY}
        if cid.get(c):
            for r in csv.DictReader(open(f"{root}/{w}/{c}/short-orders.csv")):
                if r["role"] == "tx" and r["event"] == "place" and (r["sym"], r["level"], r["sig_ms"]) in own:
                    t = rows.get((cid[c], r["sym"], b + int(r["sig_ms"])))
                    if t is not None and b + int(r["ms"]) >= t and (b + int(r["ms"]) - t) < 60000:
                        driven.add((w, r["sym"], r["level"], r["sig_ms"]))
    print(f"{c}: xx counter [row, no_row] = [{used}, {nrow}]; positions exited at an xx row (pool rows <= 13.11): {len(driven) if cid.get(c) else '-'}")
