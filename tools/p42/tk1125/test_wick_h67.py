"""Tests of wick_h6.py / wick_h6_agg.py / wick_h7.py / wick_h7_agg.py (TK-1125 H6, H7): the H6 window runner equals the stored V10 row at the pooled floor, the coin's own floor is a floor (no fill shallower than it, a huge floor places nothing),
the rung rule is walk-forward (only fills closed strictly before the window start; fewer than 3 earlier fills or a non-negative sum keeps the rung on; another rung or coin does not interact), the H7 sizes and counted sizes follow their rules.
Run on srv: `cd /data/tk1125/code-h67 && /data/tk592/venv/bin/python -m pytest test_wick_h67.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_burst as wb
import wick_h6 as w6
import wick_h6_agg as a6
import wick_h7 as w7
import wick_h7_agg as a7
import wick_only as wo
from test_wick_burst import _rand_window


def _window_rows(seed, floor):
    t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(seed)
    sel = np.ones(ns + 1, np.int8)
    r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
    feats = wb.burst_features(t, p, w0, ns + 1, y, c)
    buf = np.zeros((200000, 13))
    return w6.run_window6(t, p, i0, i1, w0, y, c, sg, sel, 0.01, 0, r1, r10, buf, feats, floor_coin=floor)[0]


def test_h6_at_the_pooled_floor_equals_the_v10_row():
    n_all = 0
    for seed in (5, 6, 7):
        rows = _window_rows(seed, wb.DFLOOR)
        a, b = rows[rows[:, 0] == 9], rows[rows[:, 0] == 13]
        assert len(a) == len(b)
        n_all += len(a)
        if len(a):
            assert np.array_equal(a[:, 1:], b[:, 1:])
    assert n_all > 0


def test_the_coin_floor_is_a_floor():
    n_all = 0
    for seed in (4, 5, 6):
        none = _window_rows(seed, 1e9)
        assert not (none[:, 0] == 13).any()
        for fl in (2.0, 7.5):
            h = _window_rows(seed, fl)
            h = h[h[:, 0] == 13]
            n_all += len(h)
            if len(h):                                                      # cols: setting, vid, side, rung, mult, t_in, p_in, t_out, p_out, how, net, level, centre, sigma, unit
                assert (h[:, 2] * (h[:, 12] - h[:, 11]) + 1e-9 >= fl * h[:, 13]).all()
    assert n_all > 0
    lo, hi = _window_rows(6, 0.0), _window_rows(6, wb.DFLOOR)                  # a shallower floor places more rungs
    assert (lo[:, 0] == 13).sum() > (hi[:, 0] == 13).sum()


def test_coin_floor_uses_finite_positive_depths_only():
    d = np.array([20.0, np.nan, 30.0, -1.0, 0.0, 40.0, np.inf, 25.0])
    assert abs(wb.coin_floor(d) - np.percentile([20.0, 30.0, 40.0, 25.0], 15)) < 1e-12
    assert np.isfinite(wb.coin_floor(np.array([np.nan, 5.0, 9.0])))


def _fills(rows):
    return pd.DataFrame(rows, columns=["coin", "D", "rung", "t_out", "net"])


def test_rung_rule_walk_forward():
    # coin 1 rung 0: three losers closed before D = 1000 -> the fill of the window D = 1000 is off; one earlier fill closes AT D (not strictly before) and does not count
    F = _fills([[1, 100, 0, 200, -5.0], [1, 100, 0, 300, -5.0], [1, 100, 0, 400, -1.0], [1, 1000, 0, 1500, 9.0], [1, 1000, 1, 1500, 9.0], [2, 1000, 0, 1500, 9.0], [1, 100, 0, 1000, -50.0]])
    on = a6.rung_rule(F)
    assert list(on) == [True, True, True, False, True, True, True]
    # two earlier losers only: on; three earlier fills with a zero sum: on
    G = _fills([[1, 100, 0, 200, -5.0], [1, 100, 0, 300, -5.0], [1, 1000, 0, 1500, 1.0], [2, 100, 0, 200, -5.0], [2, 100, 0, 300, 5.0], [2, 100, 0, 350, 0.0], [2, 1000, 0, 1500, 1.0]])
    assert list(a6.rung_rule(G)) == [True] * 7


def test_rung_rule_is_causal():
    rng = np.random.default_rng(3)
    n = 60
    D = np.sort(rng.integers(0, 10, n)) * 1000.0
    F = pd.DataFrame(dict(coin=rng.integers(1, 4, n), D=D, rung=rng.integers(0, 3, n), t_out=D + rng.integers(100, 3000, n), net=rng.normal(0, 10, n)))
    on = a6.rung_rule(F)
    G = F.copy()
    late = G.t_out >= 7000.0                                               # fills closing at or after D = 7000 cannot change the state of the windows up to D = 7000
    G.loc[late, "net"] = G.loc[late, "net"] * -3.0
    on2 = a6.rung_rule(G)
    assert np.array_equal(on[(F.D <= 7000.0).to_numpy()], on2[(F.D <= 7000.0).to_numpy()])


def test_h7_order_size_and_counted_size():
    ph = [8_000.0] * 5
    assert w7.order_size([], 0.1) == 500.0 and w7.order_size(ph[:4], 0.1) == 500.0       # fewer than 5 earlier fills: the v2 size
    assert w7.order_size(ph, 0.1) == 800.0                                               # 10 % of the median print
    assert w7.order_size([1e7] * 5, 0.1) == w7.SMAX                                       # capped at 4 x 500
    assert w7.order_size([100.0] * 5, 0.1) == 0.0                                         # 10 $ < 50 $: the coin is off
    assert w7.counted(500.0, 0.1, 100_000.0) == 500.0                                     # the order is the limit
    assert w7.counted(2000.0, 0.1, 5_000.0) == 500.0                                      # the print is the limit
    assert w7.counted(500.0, 0.1, 400.0) == 0.0                                           # 40 $ under 50 $: not counted
    for P in (0.0, 49.0, 500.0, 5e3, 1e6):
        assert w7.counted(w7.POS, 0.1, P) <= min(w7.POS, 0.1 * P) + 1e-12                 # v2r never above the order or the share
        assert w7.counted(w7.SMAX, 0.25, P) <= 0.25 * P + 1e-12


def test_h7_table_sums_the_counted_size():
    d = pd.DataFrame(dict(coin=[1, 1, 1], sym=["AAA"] * 3, t_in=[pd.Timestamp("2026-10-20", tz="UTC").value // 10**6 + k for k in range(3)], net=[10.0, -4.0, 6.0], P=[1e5, 100.0, 1e4]))
    for tag in ("a10", "a25"):
        d[f"v2r_{tag}"] = [500.0, 0.0, 500.0]
        d[f"h7_{tag}"] = [1000.0, 0.0, 500.0]
        d[f"S_{tag}"] = 500.0
    v2 = pd.DataFrame(dict(sym=["AAA"] * 3, t_in=d.t_in, usd=d.net * 0.05))
    t = a7.table(d, v2.assign(usd=0.0), v2, "last-month").set_index("coin")
    assert t.loc["AAA", "v2_fills"] == 3
    assert abs(t.loc["AAA", "v2r_a10_usd"] - (10.0 * 500 + 6.0 * 500) / 1e4) < 1e-12
    assert abs(t.loc["AAA", "h7_a10_usd"] - (10.0 * 1000 + 6.0 * 500) / 1e4) < 1e-12
    assert t.loc["AAA", "h7_a10_fills"] == 2 and t.loc["AAA", "h7_a10_cut"] == 1
