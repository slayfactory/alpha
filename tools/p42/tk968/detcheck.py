#!/usr/bin/env python3
"""TK-968: is a frame-level LightGBM fit (≥ 200k rows, 4 threads) reproducible bit for bit? (R1 asserts the descriptive pass equal to the fires pass.)

  python3 detcheck.py <feature dir> [rows]

Fits the eat model of set T (2025 frames) several times on the first <rows> eat frames (default 300 000) and compares the raw margins on the same frames:
default params twice (4 threads), deterministic=True twice (4 threads), deterministic=True with 1 and 4 threads. Prints max |Δ|, the share of differing
frames and the wall times.
"""
import sys
import time

import numpy as np

import lib968 as L
from q2 import POST


def main(d, n=300_000):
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
    rows = np.flatnonzero(sel & (yr_s[s] == "2025"))[:n]
    c = F.cols("T")
    X, yy, t = F.X[rows][:, c], y[rows], tau[rows]
    print(f"{len(rows)} frames, {int(yy.sum())} positives, threads {L.threads(len(rows))}", flush=True)
    out = {}
    for name, det, thr in (("default a", False, 4), ("default b", False, 4), ("det a", True, 4), ("det b", True, 4), ("det 1 thread", True, 1)):
        L.PARAMS["deterministic"] = det
        L.PARAMS["force_row_wise"] = det
        import os
        os.environ["TK968_LGB_THREADS"] = str(thr)
        t0 = time.time()
        b, _, _ = L.fit(X, yy, t, child_of="pos", raw=True, theta=False)
        out[name] = b.predict(X, raw_score=True)
        print(f"{name}: {time.time() - t0:.0f} s, max raw {out[name].max():.3f}", flush=True)
    for a, b_ in (("default a", "default b"), ("det a", "det b"), ("det a", "det 1 thread"), ("default a", "det a")):
        dd = np.abs(out[a] - out[b_])
        print(f"{a} vs {b_}: equal {np.array_equal(out[a], out[b_])} · max |Δ| {dd.max():.3e} · differing frames {100 * np.mean(dd > 0):.2f} %", flush=True)


if __name__ == "__main__":
    main(sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 300_000)
