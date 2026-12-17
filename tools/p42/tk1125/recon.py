#!/usr/bin/env python3
"""TK-1125 pass 2 reconciliation: the L = 0 (first passage) line of `wick_armed.py` against the pass-1 no-stop events (`STOP_MULT=1e9 LAGS=0 wick_sample.py`) on the coin-days both have.
Expected: the same fills (side, k, fill time, level), the same class / exit price / exit time / farthest move; the new run additionally keeps the fills still open at the day end (class 4).

  srv: /data/tk592/venv/bin/python recon.py <old out dir with events.npz + meta.json> <new out dir with events-*.npz>   -> <new out dir>/recon.md
"""
import json
import os
import sys

import numpy as np

import wick_armed as wa

old_dir, new_dir = sys.argv[1], sys.argv[2]
Eo = np.load(os.path.join(old_dir, "events.npz"))["E"]
Mo = json.load(open(os.path.join(old_dir, "meta.json")))["meta"]
En, _, Mn, _, _ = wa.load_all(new_dir)
co = {(m["sym"], m["date"]): i for i, m in enumerate(Mo)}
cn = {(m["sym"], m["date"]): i for i, m in enumerate(Mn)}
common = sorted(set(co) & set(cn))
lo = {co[c]: c for c in common}
ln = {cn[c]: c for c in common}
oo = Eo[np.isin(Eo[:, 36].astype(int), list(lo))]
nn = En[np.isin(En[:, wa.NCOL].astype(int), list(ln))]
ko = {(lo[int(r[36])], r[0], r[1], r[3], r[4]): r for r in oo}
kn = {(ln[int(r[wa.NCOL])], r[0], r[1], r[2], r[3]): r for r in nn}
both = sorted(set(ko) & set(kn))
only_o, only_n = set(ko) - set(kn), set(kn) - set(ko)
bad_cls = bad_px = bad_dt = bad_ext = 0
for key in both:
    a, b = ko[key], kn[key]
    ca = {1.0: 1.0, 3.0: 3.0}.get(a[7], a[7])
    bad_cls += int(ca != b[12])
    bad_px += int(abs(a[8] - b[13]) > 1e-9 * abs(a[8]))
    bad_dt += int(a[9] != b[14])
    bad_ext += int(abs(a[10] - b[16]) > 1e-9 * abs(a[10]))
n4 = sum(1 for key in only_n if kn[key][12] == 4)
f = open(os.path.join(new_dir, "recon.md"), "w")
f.write("# TK-1125 pass 2: reconciliation of L 0 with the pass-1 no-stop events (measured)\n\n"
        f"coin-days in both runs: {len(common)} (old {len(Mo)}, new {len(Mn)}); fills old {len(ko)}, new {len(kn)}; matched on (coin-day, side, k, fill time, level): {len(both)}\n\n"
        f"- among the matched: class differs {bad_cls}, exit price differs {bad_px}, exit time differs {bad_dt}, farthest move differs {bad_ext}\n"
        f"- only in old: {len(only_o)}; only in new: {len(only_n)} (of which open at the day end, class 4: {n4})\n")
f.close()
print(open(os.path.join(new_dir, "recon.md")).read())
