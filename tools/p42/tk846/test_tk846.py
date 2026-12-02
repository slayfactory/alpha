#!/usr/bin/env python3
"""TK-846: tests of the functions written for the study (run once, synthetic data, seconds): python3 test_tk846.py"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib846 as T  # noqa: E402


def test_auc():
    assert abs(T.auc([1, 2, 3, 4], [0, 0, 1, 1]) - 1.0) < 1e-12
    assert abs(T.auc([4, 3, 2, 1], [0, 0, 1, 1]) - 0.0) < 1e-12
    assert abs(T.auc([1, 1, 1, 1], [0, 1, 0, 1]) - 0.5) < 1e-12  # ties
    r = np.random.default_rng(1)
    s = r.normal(size=20000)
    assert abs(T.auc(s, r.random(20000) < 0.1) - 0.5) < 0.03


def test_holm():
    h = T.holm({"a": 0.01, "b": 0.04})
    assert abs(h["a"] - 0.02) < 1e-12 and abs(h["b"] - 0.04) < 1e-12
    h = T.holm({"a": 0.03, "b": 0.02})
    assert abs(h["b"] - 0.04) < 1e-12 and abs(h["a"] - 0.04) < 1e-12  # step-down: monotone


def test_perm():
    y = np.array([-30.0, -30, 5, 5, 5, 5, 5, 5, 5, 5])  # two stops among ten trades
    d = T.perm_dist([y], [2], n=20000, seed=1)
    obs = 60.0  # skipping exactly the two stops
    p = T.perm_p(obs, d)
    assert abs(p - 1 / 45) < 0.01, p  # one of C(10,2) = 45 subsets
    assert T.perm_p(-1e9, d) == 1.0
    d0 = T.perm_dist([y], [0], n=10)
    assert (d0 == 0).all()
    dall = T.perm_dist([y], [10], n=10)
    assert np.allclose(dall, -y.sum())


def synth_meta():
    n_days, per = 3, 40
    rows = []
    for d in range(n_days):
        for k in range(per):
            rows.append({"day": f"2026-04-0{d + 1}", "base_pass": 1 if k % 4 == 0 else 0})
    return pd.DataFrame(rows)


def test_decide():
    M = synth_meta()
    M["month"] = "2026-04"
    # one fold only: val = first 60 rows, test = last 60 rows; scores = row index (monotone)
    n = len(M)
    va, te = np.arange(0, 60), np.arange(60, n)
    sc = {i: (va, te, np.tile(np.arange(60.0), (2, 1)), np.tile(np.arange(60.0, n * 1.0), (2, 1))) for i in range(len(T.TEST))}
    # fold i uses the same rows here: check the rule on fold 0 via decide_a with k_day = 1 (val rows 0-59 span 2 days -> 2 picks of 60 in val)
    pick, info = T.decide_a(M, sc, "mean", 1.0)
    th = info[0]["theta"]
    assert abs(th - np.quantile(np.arange(60.0), 1 - 2 / 60)) < 1e-9
    flag, finfo = T.decide_b(M, sc, "mean")
    bv = M.base_pass.values[va] == 1
    assert abs(finfo[0]["thr"] - np.quantile(np.arange(60.0)[bv], 0.9)) < 1e-9
    assert finfo[0]["flagged"] == int(((M.base_pass.values[te] == 1) & (np.arange(60.0, n * 1.0) > finfo[0]["thr"])).sum())


def test_boot_and_day_series():
    v = np.r_[np.ones(50), -np.ones(50)]
    b = T.boot_sums(v, 2000, 1)
    assert abs(b.mean()) < 3 and b.std() > 0
    s = T.day_series(np.array([0, 0, 2]), np.array([1.0, 2.0, 5.0]), 4)
    assert (s == np.array([3.0, 0.0, 5.0, 0.0])).all()
    assert T.boot_idx(10, 5, np.random.default_rng(0)).shape == (5, 10)


if __name__ == "__main__":
    for name, f in list(globals().items()):
        if name.startswith("test_"):
            f()
            print("ok", name)
