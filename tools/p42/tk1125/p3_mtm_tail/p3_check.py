"""TK-1125 P3 blind check (run on srv): the MTM drawdown of chosen coins recomputed WITHOUT the kernel (`wick_p3_kernel.py`): for every fill the prints of [t_in, t_out] are cut from the tape, the 1-s close is the plain
`searchsorted` of the second's end, the coin's equity is the dict sum over fills second by second. Compared with the engine's row (`M`) of the same coin.
Usage: python p3_check.py <run-grid-p3*.npz> <cfg index> <COIN,COIN,...>"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import wick_only as wo

MS0 = 1_791_936_000_000
npz, cfg, coins = sys.argv[1], int(sys.argv[2]), sys.argv[3].split(",")
z = np.load(npz, allow_pickle=False)
fc = [str(c) for c in z["fcols"]]
mc = [str(c) for c in z["mcols"]]
syms = [str(s) for s in z["syms"]]
F, M = z["F"], z["M"]
col = {c: F[:, i] for i, c in enumerate(fc)}
for sym in coins:
    ci = syms.index(sym)
    m = (col["cfg"] == cfg) & (col["coin"] == ci)
    tin, tout, sd, pin, net = col["t_in"][m], col["t_out"][m], col["sd"][m], col["p_in"][m], col["net"][m]
    tape = wo.Tape(sym)
    marks, steps = {}, {}
    for a, b, s_, p0, nb in zip(tin, tout, sd, pin, net):
        t, pe8, nv, ok = tape.slice2(a, b + 1, need_a=a)
        p = pe8.astype(np.float64) / 1e8
        s_in, s_out = int(np.floor((a - MS0) / 1000)), int(np.floor((b - MS0) / 1000))
        for s in range(s_in, s_out):
            k = int(np.searchsorted(t, MS0 + (s + 1) * 1000, side="left")) - 1
            marks[s] = marks.get(s, 0.0) + s_ * (p[k] - p0) / p0 * 500.0 - 1.4e-4 * 500.0
        steps[s_out] = steps.get(s_out, 0.0) + nb * 1e-4 * 500.0
    if not marks and not steps:
        print(sym, "no fills")
        continue
    lo, hi = min(list(marks) + list(steps)), max(list(marks) + list(steps))
    sec = np.arange(lo, hi + 1)
    u = np.array([marks.get(int(s), 0.0) for s in sec])
    st = np.array([steps.get(int(s), 0.0) for s in sec])
    eq = np.cumsum(st) + u
    eq = np.concatenate([[0.0], eq])                                 # the series starts at 0
    dd = float((np.maximum.accumulate(eq) - eq).max())
    row = [r for r in M if int(r[mc.index("cfg")]) == cfg and int(r[mc.index("coin")]) == ci][0]
    e = float(row[mc.index("dd_mtm_usd")])
    print(f"{sym} cfg {cfg}: fills {m.sum()}, independent MTM dd {dd:.4f} $, engine row {e:.4f} $, difference {dd - e:+.4f} $")
