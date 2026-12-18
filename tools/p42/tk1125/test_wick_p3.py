"""Tests of the TK-1125 P3 mark-to-market kernel on synthetic tapes: the 1-s closes against a plain loop, the marks and the realised steps of overlapping fills against a plain per-second equity,
the drawdown of a known series. Run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_p3.py"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p3_kernel as pk

MS0 = 1_791_936_000_000.0
OFF = 100


def tape(seed=5, secs=300):
    rng = np.random.default_rng(seed)
    n = secs * 7
    t = MS0 + 3000.0 + np.sort(rng.integers(0, secs * 1000 - 6000, n)).astype(np.float64)
    p = 100.0 + np.cumsum(rng.normal(0, 0.05, n))
    return t, p


def plain_close(t, p, s):
    u = MS0 + (s + 1) * 1000.0
    k = np.searchsorted(t, u, side="left") - 1                 # the last print with t < u
    return p[max(k, 0)]


def test_closes_match_plain_loop():
    t, p = tape()
    sa, cl = pk.window_closes(t, p, MS0)
    assert sa == int(np.floor((t[0] - MS0) / 1000.0))
    for k in range(len(cl)):
        assert cl[k] == plain_close(t, p, sa + k)


def test_boundary_print_belongs_to_the_next_second():
    t = np.array([MS0 + 500.0, MS0 + 1000.0, MS0 + 1500.0, MS0 + 2999.0])
    p = np.array([10.0, 11.0, 12.0, 13.0])
    sa, cl = pk.window_closes(t, p, MS0)
    assert sa == 0
    assert list(cl) == [10.0, 12.0, 13.0]                      # close of second 0 = the print at 500 (the print at 1000 is second 1's)


def test_marks_and_steps_match_plain_equity():
    t, p = tape()
    ie = np.array([20, 400, 900], np.int64)
    kx = np.array([700, 1500, 1200], np.int64)
    sd = np.array([1.0, -1.0, 1.0])
    pin = p[ie].copy()
    net = np.array([12.0, -30.0, 7.5])                          # bps
    acc_u, acc_s, fm = np.zeros(1000), np.zeros(1000), np.zeros(3)
    nm = pk.mtm_add(t, p, MS0, OFF, ie, kx, sd, pin, net, acc_u, acc_s, fm)
    eq_u = np.zeros(1000)
    eq_s = np.zeros(1000)
    cnt = 0
    for f in range(3):
        s_in = int(np.floor((t[ie[f]] - MS0) / 1000.0))
        s_out = int(np.floor((t[kx[f]] - MS0) / 1000.0))
        lows = []
        for s in range(s_in, s_out):
            r = sd[f] * (plain_close(t, p, s) - pin[f]) / pin[f]
            eq_u[s + OFF] += r * 500.0 - 1.4e-4 * 500.0
            lows.append(r * 1e4 - 1.4)
            cnt += 1
        eq_s[s_out + OFF] += net[f] * 1e-4 * 500.0
        if lows:
            assert abs(fm[f] - min(lows)) < 1e-9
        else:
            assert fm[f] != fm[f]
    assert nm == cnt
    np.testing.assert_allclose(acc_u, eq_u, atol=1e-9)
    np.testing.assert_allclose(acc_s, eq_s, atol=1e-9)


def test_same_second_entry_and_exit_has_no_mark():
    t = np.array([MS0 + 100.0, MS0 + 300.0, MS0 + 5000.0])
    p = np.array([100.0, 101.0, 102.0])
    acc_u, acc_s, fm = np.zeros(50), np.zeros(50), np.zeros(1)
    nm = pk.mtm_add(t, p, MS0, 5, np.array([0], np.int64), np.array([1], np.int64), np.array([1.0]), np.array([100.0]), np.array([20.0]), acc_u, acc_s, fm)
    assert nm == 0 and fm[0] != fm[0] and acc_u.sum() == 0.0 and acc_s[0 + 5] == 20.0 * 1e-4 * 500.0


def test_drawdown_known_series():
    eq = np.array([1.0, 3.0, 2.0, 0.5, 4.0, 3.5, 1.0, 5.0])
    d, pk_, tr = pk.drawdown(eq)
    assert d == 3.0 and pk_ == 4 and tr == 6
    d, pk_, tr = pk.drawdown(np.array([-1.0, -2.0, 1.0]))      # the start (0) is the first peak
    assert d == 2.0 and pk_ == -1 and tr == 1
    d, pk_, tr = pk.drawdown(np.array([1.0, 2.0]))
    assert d == 0.0
