"""Tests of the TK-1125 G4 fill models: the size rules by hand, the sized MTM kernel against `mtm_add` at size POS and against a plain per-second equity at other sizes, a lost fill adds nothing.
Run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_g4.py"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p3_kernel as pk
import wick_g4_fillq as g4

MS0 = 1_791_936_000_000.0
OFF = 100


def tape(seed=5, secs=300):
    rng = np.random.default_rng(seed)
    n = secs * 7
    t = MS0 + 3000.0 + np.sort(rng.integers(0, secs * 1000 - 6000, n)).astype(np.float64)
    p = 100.0 + np.cumsum(rng.normal(0, 0.05, n))
    return t, p


def test_sizes_by_hand():
    # fill 0: T 300 through + A 200 at the level; fill 1: deep (T 5 000, A 0); fill 2: thin (T 40, A 0)
    T = np.array([300.0, 5000.0, 40.0])
    A = np.array([200.0, 0.0, 0.0])
    z = g4.fill_sizes(T, A, T, A, T, A)
    assert list(z) == list(g4.SCEN)
    np.testing.assert_allclose(z["ctrl-live"], [500, 500, 500])
    np.testing.assert_allclose(z["fq-thr1s"], [300, 500, 40])
    np.testing.assert_allclose(z["fq-thrat1s"], [400, 500, 40])
    np.testing.assert_allclose(z["fq-q10"], [50, 500, 0.0])                 # 10 % x 500 = 50: kept at the minimum; 10 % x 40 = 4: lost
    np.testing.assert_allclose(z["fq-q10p"], [50, 500, 4])
    np.testing.assert_allclose(z["fq-q25"], [125, 500, 0.0])                # 25 % x 40 = 10: lost
    np.testing.assert_allclose(z["fq-q25p"], [125, 500, 10])
    np.testing.assert_allclose(z["fq-q50"], [250, 500, 0.0])                # 50 % x 40 = 20: lost
    np.testing.assert_allclose(z["fq-q50p"], [250, 500, 20])


def test_the_minimum_is_a_loss_of_the_fill_not_a_cut():
    T = np.array([499.0, 500.0, 501.0])
    A = np.zeros(3)
    z = g4.fill_sizes(T, A, T, A, T, A)
    np.testing.assert_allclose(z["fq-q10p"], [49.9, 50.0, 50.1])
    np.testing.assert_allclose(z["fq-q10"], [0.0, 50.0, 50.1])             # under 50 $ lost, 50 $ and above kept
    assert (z["fq-q10"] > 0).sum() == 2 and (z["fq-q10p"] > 0).sum() == 3


def _args():
    t, p = tape()
    ie = np.array([20, 400, 900], np.int64)
    kx = np.array([700, 1500, 1200], np.int64)
    sd = np.array([1.0, -1.0, 1.0])
    pin = p[ie].copy()
    net = np.array([12.0, -30.0, 7.5])
    return t, p, ie, kx, sd, pin, net


def test_sized_kernel_equals_mtm_add_at_size_pos():
    t, p, ie, kx, sd, pin, net = _args()
    a_u, a_s, fm = np.zeros(1000), np.zeros(1000), np.zeros(3)
    n0 = pk.mtm_add(t, p, MS0, OFF, ie, kx, sd, pin, net, a_u, a_s, fm)
    b_u, b_s = np.zeros(1000), np.zeros(1000)
    n1 = pk.mtm_add_sized(t, p, MS0, OFF, ie, kx, sd, pin, net, np.full(3, pk.POS), b_u, b_s)
    assert n0 == n1
    assert np.array_equal(a_u, b_u) and np.array_equal(a_s, b_s)


def test_sized_kernel_is_linear_and_a_lost_fill_adds_nothing():
    t, p, ie, kx, sd, pin, net = _args()
    size = np.array([250.0, 0.0, 125.0])
    b_u, b_s = np.zeros(1000), np.zeros(1000)
    pk.mtm_add_sized(t, p, MS0, OFF, ie, kx, sd, pin, net, size, b_u, b_s)
    eq_u, eq_s = np.zeros(1000), np.zeros(1000)
    for f in (0, 2):
        s_in = int(np.floor((t[ie[f]] - MS0) / 1000.0))
        s_out = int(np.floor((t[kx[f]] - MS0) / 1000.0))
        sa, cl = pk.window_closes(t, p, MS0)
        for s in range(s_in, s_out):
            eq_u[s + OFF] += sd[f] * (cl[s - sa] - pin[f]) / pin[f] * size[f] - 1.4e-4 * size[f]
        eq_s[s_out + OFF] += net[f] * 1e-4 * size[f]
    np.testing.assert_allclose(b_u, eq_u, atol=1e-9)
    np.testing.assert_allclose(b_s, eq_s, atol=1e-9)
    c_u, c_s = np.zeros(1000), np.zeros(1000)                       # the fill 1 alone at size 0 = nothing
    assert pk.mtm_add_sized(t, p, MS0, OFF, ie[1:2], kx[1:2], sd[1:2], pin[1:2], net[1:2], np.zeros(1), c_u, c_s) == 0
    assert not c_u.any() and not c_s.any()
