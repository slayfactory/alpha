#!/usr/bin/env python3
"""TK-846 (PS-1142 steps 6-7): shared functions of the tests: decisions from fold scores, (b) permutation test, (a') cap simulation, bootstraps, AUC, Holm.
Pure functions; the driver is stage1.py. Runs on srv (numpy, pandas, scipy). Rules are those of PS-1142 / PS-1143, nothing is tuned here."""
import math

import numpy as np
from scipy.stats import rankdata

SEED = 844
TEST = ["2026-04", "2026-05", "2026-06", "2026-07", "2026-08", "2026-09", "2026-10", "2026-11"]
Q_STOP = 0.10  # (b): the 10 % most stop-like candidates of the validation month are rejected
G_LO, G_HI = 0, 6  # plant group: signal minute of the hour in [0, 6)
PLANT_USD = 30.0


def auc(score, label):
    """Mann-Whitney AUC of `score` for label == 1 (ties average)."""
    score, label = np.asarray(score, float), np.asarray(label).astype(bool)
    n1, n0 = int(label.sum()), int((~label).sum())
    if n1 == 0 or n0 == 0:
        return float("nan")
    r = rankdata(score)
    return float((r[label].sum() - n1 * (n1 + 1) / 2) / (n1 * n0))


def boot_idx(n, n_boot, rng):
    b = int(math.ceil(n ** (1 / 3)))
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(n_boot, k))
    return ((st[:, :, None] + np.arange(b)[None, None, :]) % n).reshape(n_boot, -1)[:, :n]


def boot_sums(v, n_boot=20000, seed=SEED):
    """Circular block bootstrap by days (block ceil(n^(1/3))): the n_boot sums of the day series v."""
    v = np.asarray(v, float)
    return v[boot_idx(len(v), n_boot, np.random.default_rng(seed))].sum(axis=1)


def boot_interval(v, n_boot=20000, seed=SEED):
    s = boot_sums(v, n_boot, seed)
    return {"sum": float(np.sum(v)), "lo": float(np.quantile(s, 0.025)), "hi": float(np.quantile(s, 0.975)), "sd": float(s.std())}


def holm(ps):
    """Step-down Holm adjusted p of a dict name -> p."""
    order = sorted(ps, key=lambda k: ps[k])
    run, out = 0.0, {}
    for rank, k in enumerate(order):
        run = max(run, min(1.0, ps[k] * (len(order) - rank)))
        out[k] = run
    return out


def fold_scores(sc, i, mode):
    """sc[i] = (val_idx, test_idx, val (S, nv), test (S, nt)); mode 'mean' = mean over the seeds, int j = the single seed j (0-based)."""
    va, te, vs, ts = sc[i]
    if mode == "mean":
        return va, te, vs.mean(axis=0), ts.mean(axis=0)
    return va, te, vs[mode], ts[mode]


def decide_b(M, sc, mode):
    """(b) rule: reject a base_pass candidate whose stop score is above the 90 % quantile of the validation month's base_pass scores. -> (FLAG over rows, per-fold info)"""
    base = M.base_pass.values == 1
    flag = np.zeros(len(M), bool)
    info = []
    for i in range(len(TEST)):
        va, te, v, t = fold_scores(sc, i, mode)
        bv = base[va]
        thr = float(np.quantile(v[bv], 1 - Q_STOP))
        fl = base[te] & (t > thr)
        flag[te[fl]] = True
        info.append({"fold": i, "month": TEST[i], "thr": thr, "val_base_pass": int(bv.sum()), "test_base_pass": int(base[te].sum()), "flagged": int(fl.sum())})
    return flag, info


def decide_a(M, sc, mode, k_day):
    """(a') rule: a candidate is taken when its Huber score >= theta, theta = the quantile of the validation month's scores that gives k_day picks per labelled day there. -> (PICK, info)"""
    days = M.day.values
    pick = np.zeros(len(M), bool)
    info = []
    for i in range(len(TEST)):
        va, te, v, t = fold_scores(sc, i, mode)
        nd_v = len(np.unique(days[va]))
        q = min(max(1.0 - k_day * nd_v / len(va), 0.0), 1.0)
        th = float(np.quantile(v, q))
        pk = t >= th
        pick[te[pk]] = True
        nd_t = len(np.unique(days[te]))
        info.append({"fold": i, "month": TEST[i], "theta": th, "val_days": nd_v, "test_days": nd_t, "test_rows": int(len(te)), "picks": int(pk.sum()), "picks_per_day": float(pk.sum() / nd_t)})
    return pick, info


def perm_dist(ys_by_month, sizes, n=20000, seed=SEED):
    """Random skip sets: per test month a random subset of `size` of that month's R2 trades; total arithmetic dSigma = -sum(y skipped), n draws."""
    rng = np.random.default_rng(seed)
    tot = np.zeros(n)
    for y, k in zip(ys_by_month, sizes):
        m = len(y)
        if k <= 0 or m == 0:
            continue
        if k >= m:
            tot += -float(np.sum(y))
            continue
        idx = np.argpartition(rng.random((n, m)), k - 1, axis=1)[:, :k]
        tot += -np.asarray(y)[idx].sum(axis=1)
    return tot


def perm_p(obs, dist):
    """Share of random skip sets with dSigma >= observed (as written in PS-1142 item 7)."""
    return float(np.mean(dist >= obs - 1e-9))


def day_series(day_idx, usd, n_days):
    dv = np.zeros(n_days)
    np.add.at(dv, day_idx, usd)
    return dv
