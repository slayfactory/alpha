#!/usr/bin/env python3
"""TK-968 FIX 25 (c) on real frames (a code check of `lib968.margin_cause` at scale, not a research read): the eat model of one set, trained on one year and
scored on the other, then the cause table of its raw margin.

  python3 cause_real.py <feature dir> [set T|N|A|A-liq] [train year 2025|2026]
"""
import sys
import time

import numpy as np

import lib968 as L


def main(d, st="T", tr_y="2025"):
    te_y = "2026" if tr_y == "2025" else "2025"
    F = L.Frames(d)
    ix, S = F.ix, F.S
    yr_s = np.array([r["yr"] for r in S])
    te_arr = np.array([r["t_eat10"] if r.get("t_eat10") is not None else 2 ** 62 for r in S], np.int64)
    thru = np.array([r["t_thru"] if r.get("t_thru") is not None else 2 ** 62 for r in S], np.int64)
    Lp, tick, Nn = (np.array([float(r[k]) for r in S]) for k in ("L", "tick", "N"))
    s, tau = F.s, F.tau
    bb = Lp[s] * (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[s] / 1e4)
    dist = (bb - Lp[s]) / tick[s]
    sel = (~F.bad) & (F.X[:, ix["P_norm"]].astype(float) >= 1) & (tau < te_arr[s]) & (tau < thru[s]) & (dist >= -3 - 1e-6)
    y = (te_arr[s] - tau > 0) & (te_arr[s] - tau <= 2000)
    rows = np.flatnonzero(sel)
    fyv = yr_s[s][rows]
    c = F.cols(st)
    tr = np.flatnonzero(fyv == tr_y)
    t0 = time.time()
    b, th, _ = L.fit(F.X[rows[tr]][:, c], y[rows][tr], tau[rows][tr], qs=(2,), child_of="pos", raw=True)
    print(f"set {st}, model on {tr_y}: fit {time.time() - t0:.0f} s, {len(tr)} frames, θ q 2 % (raw, inner model) {th[2]:.3f}", flush=True)
    t0 = time.time()
    lines = L.margin_cause(b, F.X[rows[tr]][:, c], F.X[rows[fyv == te_y]][:, c], [F.names[i] for i in c], trn_label=tr_y, te_label=te_y)
    print(f"cause table {time.time() - t0:.0f} s", flush=True)
    print("\n".join(lines))


if __name__ == "__main__":
    main(*sys.argv[1:4])
