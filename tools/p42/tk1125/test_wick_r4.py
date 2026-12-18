"""TK-1125 R4: tests of the pre-entry feature pass (wick_r4_feats.py): no look-ahead, the size key, the repeated-size share, the fade ratio, the sign of the approach and the depth in %."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_r4_feats as ft


def tape(n=4000, seed=1, p0=100.0):
    r = np.random.default_rng(seed)
    t = np.cumsum(r.integers(1, 40, n)).astype(np.int64) + 1_791_936_000_000
    p = (p0 + np.cumsum(r.normal(0, 0.02, n))).astype(np.float64)
    pe8 = np.rint(p * 1e8).astype(np.int64)
    q = r.choice([0.1, 0.2, 0.5, 1.0, 2.0, 3.3], n)
    nv = pe8 / 1e8 * q
    bu = r.random(n) < 0.5
    return t, pe8, nv, bu


def arrays(t, pe8, nv, bu):
    return t, pe8 / 1e8, nv, bu, ft.size_key(nv, pe8), np.concatenate([[0.0], np.cumsum(nv)])


def feats(ar, te, sd=1, level=99.0, centre=101.0, unit=0.5):
    return ft.one_fill(*ar, te, sd, level, centre, unit)


def test_no_lookahead_cut_tape_gives_the_same_features():
    t, pe8, nv, bu = tape()
    ar = arrays(t, pe8, nv, bu)
    te = float(t[3000]) - 4.0
    full = feats(ar, te)
    i1 = int(np.searchsorted(t, te, side="left"))
    cut = feats((ar[0][:i1], ar[1][:i1], ar[2][:i1], ar[3][:i1], ar[4][:i1], ar[5][:i1 + 1]), te)
    assert set(full) == set(cut)
    for k in full:
        assert full[k] == cut[k] or (full[k] != full[k] and cut[k] != cut[k]), k


def test_a_print_at_or_after_te_changes_nothing():
    t, pe8, nv, bu = tape()
    te = float(t[2000]) - 4.0
    a = feats(arrays(t, pe8, nv, bu), te)
    nv2 = nv.copy()
    nv2[2000:] *= 1000.0                                            # the filling print and everything after it blown up
    b = feats(arrays(t, pe8, nv2, bu), te)
    assert a == b or all(a[k] == b[k] or (a[k] != a[k] and b[k] != b[k]) for k in a)


def test_size_key_groups_identical_quantities():
    pe8 = np.array([100_00000000, 250_12345678, 3_00000001], dtype=np.int64)
    q = np.array([0.123456789, 0.123456789, 0.123456789])
    k = ft.size_key(pe8 / 1e8 * q, pe8)
    assert k[0] == k[1] == k[2]
    assert ft.size_key(pe8 / 1e8 * (q * 1.01), pe8)[0] != k[0]


def test_repeated_size_share():
    key = np.array([5, 5, 5, 7, 9, 9], dtype=np.int64)
    nv = np.ones(6)
    rep, top, repu = ft.rep_feats(key, nv)
    assert abs(rep - 5 / 6) < 1e-12 and abs(top - 3 / 6) < 1e-12 and abs(repu - 5 / 6) < 1e-12
    assert np.isnan(ft.rep_feats(key[:4], nv[:4])[0])                # under 5 prints: no number


def test_fade_ratio_is_below_one_when_the_tape_slows_down():
    n = 2000
    t = np.concatenate([np.arange(0, 30_000, 5), np.arange(30_000, 31_000, 100)]).astype(np.int64) + 1_791_936_000_000   # 200 prints / s for 30 s, then 10 / s
    pe8 = np.full(len(t), 100_00000000, dtype=np.int64)
    nv = np.full(len(t), 100.0)
    bu = np.zeros(len(t), bool)
    f = feats(arrays(t, pe8, nv, bu), float(t[-1]) + 5.0)
    assert f["fade_n_1_5"] < 1.0 and f["fade_n_5_30"] < 1.0


def test_approach_and_depth_signs_in_percent():
    t = np.arange(0, 6000, 10).astype(np.int64) + 1_791_936_000_000
    p = np.linspace(100.0, 98.0, len(t))                           # the price falls 2 % in 6 s
    pe8 = np.rint(p * 1e8).astype(np.int64)
    nv = np.full(len(t), 50.0)
    bu = np.zeros(len(t), bool)
    ar = arrays(t, pe8, nv, bu)
    te = float(t[-1]) + 5.0
    long_ = feats(ar, te, sd=1, level=97.0, centre=100.0, unit=0.5)
    short = feats(ar, te, sd=-1, level=101.0, centre=100.0, unit=0.5)
    assert long_["ap_5"] > 0 > short["ap_5"]                       # the long approaches its level from above, the short moves away from its level
    assert abs(long_["depth_pct"] - 3.0) < 1e-9 and abs(long_["depth_V"] - 6.0) < 1e-9 and abs(long_["v_pct"] - 0.5) < 1e-9
    assert abs(long_["gap_pct"] - (98.0 - 97.0) / 97.0 * 100) < 0.05
    assert long_["dir_5"] == 1.0 and short["dir_5"] == 0.0         # all prints are sells: the leg direction of a long, against the short's
