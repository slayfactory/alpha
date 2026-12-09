#!/usr/bin/env python3
"""TK-968 speed fix gate (coordinator 09.12): one Q1c cell (sig, stop, set N, both cross-year fits, warm-up control as q1.models) fitted with
6 and with 1 LightGBM thread on the real feature dir -> max |Δ prediction| (must be 0) and the wall time per thread count.
    python3 eqgate.py /data/tk968/full2"""
import os
import sys
import time

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lib968 as L  # noqa: E402
import q1  # noqa: E402


def main(d):
    F = L.Frames(d)
    T = [j for j, r in enumerate(F.S) if r["ev"] == "trade" and r["src"] == "engine"]
    M = q1.moments(F, T)
    out = np.array([F.S[j]["out"] for j in T])
    yr = np.array([F.S[j]["yr"] for j in T])
    t = np.array([F.S[j]["t"] for j in T], np.int64)
    X = q1.xmom(F, T, M, "sig")
    have = np.isfinite(X).any(1)
    c = F.cols("N")
    nF = F.X.shape[1]
    Xs = np.hstack([X[:, c + [nF + i for i in c]], F.wu[T].reshape(-1, 1).astype(np.float32)])
    y = out == "stop"
    P = {}
    for th in (6, 1):
        os.environ["TK968_LGB_THREADS"] = str(th)
        p = np.full(len(T), np.nan)
        thq = {}
        t0 = time.time()
        for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
            tr, te = have & (yr == tr_y), have & (yr == te_y)
            b, thq[te_y], _ = L.fit(Xs[tr], y[tr], t[tr], qs=(5, 10, 20))
            p[te] = b.predict(Xs[te])
        P[th] = (p, thq, time.time() - t0)
        print(f"threads {th}: {P[th][2]:.1f} s for 2 cross-year fits (inner + full each), rows {int(have.sum())}", flush=True)
    d_ = np.nanmax(np.abs(P[6][0] - P[1][0]))
    dth = max(abs(P[6][1][y_][q] - P[1][1][y_][q]) for y_ in P[6][1] for q in P[6][1][y_])
    print(f"GATE sig·stop·N: max|Δp| {d_:.3e} · max|Δθ| {dth:.3e} · NaN pattern equal {bool((np.isnan(P[6][0]) == np.isnan(P[1][0])).all())}", flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
