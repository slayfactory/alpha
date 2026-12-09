#!/usr/bin/env python3
"""TK-968 amendment 14: a dry timing of the q1 path mode (never on full2): the per-trade cost of the window statistics and of moments() on a SMALL feature
dir, the cost of one trade-level fit / CI at the full2 shape on random data, and the extrapolation to the full2 run.

  python3 dry_q1path.py <small feature dir> [trades 2025] [trades 2026] [positives 2025] [positives 2026]      (defaults: the pre-D9 full2 numbers 236 / 330 / 28 / 20)
"""
import sys
import time

import numpy as np

import lib968 as L
import q1
import q1path as P


def main(d, n25=236, n26=330, k25=28, k26=20):
    t0 = time.time()
    F = L.Frames(d)
    T = [j for j, r in enumerate(F.S) if r["ev"] == "trade" and r["src"] == "engine"]
    t_load = time.time() - t0
    t0 = time.time()
    Pm, has, nfr = P.path_matrix(F, T)
    t_path = (time.time() - t0) / max(len(T), 1)
    t0 = time.time()
    M = q1.moments(F, T)
    t_mom = (time.time() - t0) / max(len(T), 1)
    nF = F.X.shape[1]
    print(f"{len(T)} trades on the small dir ({int(has.sum())} with a path), load {t_load:.1f} s; path features {1e3 * t_path:.1f} ms per trade, moments {1e3 * t_mom:.1f} ms per trade; "
          f"frames per window median {int(np.median(nfr[has])) if has.any() else 0}", flush=True)
    rng = np.random.default_rng(1)
    nc = {"N": len(F.cols("N")), "A": len(F.cols("A"))}
    tf = {}
    for st in ("N", "A"):
        for kind, nb in (("path", 3), ("q1c", 2), ("vmm", 3)):
            X = rng.normal(size=(n25 + n26, nb * nc[st]))
            y = np.r_[rng.random(n25) < k25 / n25, rng.random(n26) < k26 / n26]
            yr = np.array(["2025"] * n25 + ["2026"] * n26)
            t0 = time.time()
            p, _ = P.cross_fit_gain(X, y, np.arange(len(y)), yr, np.ones(len(y), bool))
            tf[(st, kind)] = time.time() - t0
            print(f"set {st} {kind}: {nb * nc[st]} features, both directions {tf[(st, kind)]:.1f} s", flush=True)
    t0 = time.time()
    c = P.read_cell(y, p, yr, np.ones(len(y), bool), "2026")
    t_ci = time.time() - t0
    t0 = time.time()
    L.paired_diff_ci(y[yr == "2026"], p[yr == "2026"], p[yr == "2026"] + 1e-3 * rng.normal(size=int((yr == "2026").sum())), np.arange(int((yr == "2026").sum())))
    t_pd = time.time() - t0
    per_label = sum(tf.values())  # one label, both formats count below
    fits = 2 * per_label * 2  # two labels × two formats (the restricted format has fewer trades: an upper bound)
    reads = 2 * 2 * 2 * 3  # formats × sets × labels × representations: each read = two test years
    tot = t_load + t_mom * (n25 + n26) + t_path * (n25 + n26) + fits + reads * 2 * t_ci + 2 * 2 * 2 * 2 * t_pd
    print(f"full2 shape: path features {t_path * (n25 + n26):.0f} s, moments {t_mom * (n25 + n26):.0f} s, fits {fits:.0f} s ({2 * 2 * 2 * 3 * 2} directional fits), bootstrap CIs {reads * 2 * t_ci:.0f} s "
          f"({reads * 2} × {t_ci:.2f} s), paired CIs {16 * t_pd:.0f} s; + the Frames load of full2 (≈ 15–20 s, 2.6 GB). TOTAL ≈ {tot + 20:.0f} s ≈ {(tot + 20) / 60:.1f} min on one core", flush=True)


if __name__ == "__main__":
    a = sys.argv
    main(a[1], *[int(x) for x in a[2:6]])
