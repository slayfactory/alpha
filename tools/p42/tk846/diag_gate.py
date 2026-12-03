#!/usr/bin/env python3
"""TK-846 diagnostic of the FAILED shuffled gate for (a') (PS-1142 N3): the written null is random picks at the model's MONTHLY rate; the within-day shuffle keeps the day-level
label means, so a model that ranks DAYS (or coins) can beat that null without any within-day skill. This script only re-draws the null of the five shuffled fits with
(1) day-matched random picks (same number of picks per test day), (2) coin-month-matched random picks (same number per symbol and month). Shuffled scores only, no real label, no real score.
  python3 diag_gate.py [draws=200]  -> /data/p42-tk846/diag_gate.json
"""
import json, sys, time
import multiprocessing as mp
import numpy as np

NDR = int(sys.argv[1]) if len(sys.argv) > 1 else 200
sys.argv = [sys.argv[0], "7", "none"]
import stage1 as S  # noqa: E402

TESTIDX = np.flatnonzero(S.M.month.isin(S.TEST).values)
DAY = S.M.day.values[TESTIDX]
SYM = S.M.sym.values[TESTIDX]
MON = S.M.month.values[TESTIDX]


def group_codes(*cols):
    import pandas as pd
    return pd.factorize(pd.MultiIndex.from_arrays(list(cols)))[0]


G = {"day": group_codes(DAY), "coinmonth": group_codes(SYM, MON)}


def draw_job(a):
    kind, k, pick_sel, chunk, nd = a
    g = G[kind]
    ng = g.max() + 1
    cnt = np.bincount(g[pick_sel], minlength=ng)
    rng = np.random.default_rng([S.SEED, 7, k, chunk, hash(kind) % 1000])
    tot = []
    for _ in range(nd):
        u = rng.random(len(g))
        o = np.lexsort((u, g))
        gs = g[o]
        start = np.searchsorted(gs, np.arange(ng))
        pos = np.arange(len(g)) - start[gs]
        keep = o[pos < cnt[gs]]
        dv, n, _t = S.cap(TESTIDX[keep])
        tot.append(float(dv.sum()))
    return kind, k, tot


if __name__ == "__main__":
    t0 = time.time()
    seeds = [1, 2, 3, 4, 5]
    picks = {}
    for s in seeds:
        sc = S.assemble("shuf", "huber", [s])
        picks[s], _ = S.decide_a(S.M, sc, 0, S.K_PRIMARY)
    jobs, msum, sel = [], {}, {}
    for s in seeds:
        sel[s] = np.flatnonzero(picks[s][TESTIDX])
        msum[s] = float(S.cap(np.flatnonzero(picks[s]))[0].sum())
        for kind in G:
            for c in range(7):
                jobs.append((kind, s, sel[s], c, max(NDR // 7, 1)))
    res = {}
    with mp.Pool(7) as pool:
        for kind, k, tot in pool.imap_unordered(draw_job, jobs):
            res.setdefault((kind, k), []).extend(tot)
    out = {}
    for s in seeds:
        o = {"model_sum": msum[s], "picks": int(len(sel[s]))}
        for kind in G:
            t = np.array(res[(kind, s)])
            o[kind] = {"mean": float(t.mean()), "lo99": float(np.quantile(t, 0.005)), "hi99": float(np.quantile(t, 0.995)), "inside99": bool(np.quantile(t, 0.005) <= msum[s] <= np.quantile(t, 0.995)), "n": int(len(t))}
        out[s] = o
    json.dump(out, open(f"{S.OUT}/diag_gate.json", "w"), indent=1)
    print("diag done", round(time.time() - t0), flush=True)
