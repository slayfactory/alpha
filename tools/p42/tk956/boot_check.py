#!/usr/bin/env python3
"""TK-956: bit-equality check of the threaded day-block bootstrap (model.boot_dauc threads > 1) vs the original serial loop (verbatim copy
below, pre-change code of model.py). Synthetic data with ties, weights and uneven days; rng seeds 956 / 1284 / 1278 / 1297 / 1296.
Exit 1 on any difference.   python3 boot_check.py [n rows=200000] [threads=6]"""
import os
import sys
import time

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from model import BOOT, boot_dauc  # noqa: E402


def boot_old(sm, sr, y, w, day, rng):  # verbatim pre-change model.boot_dauc
    ud, di = np.unique(day, return_inverse=True)
    out = []
    pre = []
    for s in (sm, sr):
        o = np.argsort(s, kind="stable")
        ss = s[o]
        st = np.concatenate([[0], np.flatnonzero(np.diff(ss)) + 1])
        pre.append((st, np.where(y[o] == 1, w[o], 0.0), np.where(y[o] == 0, w[o], 0.0), di[o]))
    for _ in range(BOOT):
        cnt = rng.multinomial(len(ud), np.full(len(ud), 1 / len(ud))).astype(np.float64)
        a = []
        for st, wp, wn, dd in pre:
            c = cnt[dd]
            gp = np.add.reduceat(wp * c, st)
            gn = np.add.reduceat(wn * c, st)
            below = np.concatenate([[0.0], np.cumsum(gn)[:-1]])
            a.append((gp * (below + 0.5 * gn)).sum() / (gp.sum() * gn.sum()))
        out.append(a[0] - a[1])
    return np.percentile(out, [2.5, 97.5]).tolist()


def main(n=200_000, threads=6):
    g = np.random.default_rng(7)
    y = (g.random(n) < 0.05).astype(np.int8)
    sm = np.round(g.random(n) + 0.3 * y, 3)            # ties
    sr = np.round(g.integers(0, 50, n) + 5.0 * y, 0)   # heavy ties (rule-like)
    w = g.random(n) * 2
    day = np.sort(g.integers(0, 300, n)) * 86_400_000
    bad = 0
    for seed in (956, 1284, 1278, 1297, 1296):
        t0 = time.time()
        a = boot_old(sm, sr, y, w, day, np.random.default_rng(seed))
        t1 = time.time()
        b = boot_dauc(sm, sr, y, w, day, np.random.default_rng(seed), threads=threads)
        t2 = time.time()
        r = np.random.default_rng(seed)
        boot_old(sm, sr, y, w, day, r)
        r2 = np.random.default_rng(seed)
        boot_dauc(sm, sr, y, w, day, r2, threads=threads)
        same_state = r.bit_generator.state == r2.bit_generator.state  # later CIs on the same rng stay equal too
        eq = a == b and same_state
        bad += not eq
        print(f"rng {seed}: old {a} {t1 - t0:.1f}s | new({threads}) {b} {t2 - t1:.1f}s | rng state equal {same_state} | {'EQUAL' if eq else 'DIFF'}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main(*(int(x) for x in sys.argv[1:3]))
