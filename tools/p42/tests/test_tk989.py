"""TK-989 gate G-plant (a): synthetic unit tests of tools/p42/tk989/lib989.py (window edges, size match, side, signs, labels, bootstrap)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk989"))
import lib989 as L  # noqa: E402

E8 = 1e8


def tape(rows):
    """rows (t, price, usd, taker_buy) -> arrays as the .tk reader returns them."""
    t = np.array([r[0] for r in rows], np.int64)
    p = np.array([round(r[1] * E8) for r in rows], np.int64)
    v = np.array([r[2] for r in rows], np.float64)
    tb = np.array([r[3] for r in rows], bool)
    return t, p, v, tb


def test_window_edges_exclude_arrival_include_upper():
    t, p, v, tb = tape([(1000, 10.0, 100, True), (1001, 10.1, 100, True), (1050, 10.2, 100, True), (1051, 10.3, 100, True)])
    px, flow = L.window_vwap(t, p, v, tb, 1000, 0, 50, 150, True)  # (1000, 1050]: prints at 1001, 1050
    assert flow == 200 and abs(px / E8 - (150 / (100 / 10.1 + 50 / 10.2))) < 1e-6
    px2, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 200, True)
    assert abs(px2 / E8 - 200 / (100 / 10.1 + 100 / 10.2)) < 1e-6
    # t == A is never used; t == A + 50 is
    px3, flow3 = L.window_vwap(t, p, v, tb, 1000, 0, 49, 50, True)
    assert abs(px3 / E8 - 10.1) < 1e-9 and flow3 == 100


def test_thin_window_is_nan_and_size_match_pro_rata():
    t, p, v, tb = tape([(1001, 10.0, 60, True), (1010, 11.0, 60, True)])
    px, flow = L.window_vwap(t, p, v, tb, 1000, 0, 50, 200, True)
    assert np.isnan(px) and flow == 120
    px, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 90, True)  # 60 at 10.0 + 30 at 11.0
    assert abs(px / E8 - 90 / (60 / 10.0 + 30 / 11.0)) < 1e-6
    px, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 60, True)  # first print alone
    assert abs(px / E8 - 10.0) < 1e-9


def test_side_filter_exit_buy_vs_entry_sell():
    t, p, v, tb = tape([(1001, 10.0, 100, False), (1002, 10.5, 100, True), (1003, 9.9, 100, False)])
    px_buy, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 100, True)
    px_sell, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 100, False)
    assert abs(px_buy / E8 - 10.5) < 1e-9 and abs(px_sell / E8 - 10.0) < 1e-9
    assert L.first_print(t, p, tb, 1000, True) == (10.5 * E8, 2.0)
    assert L.first_print(t, p, tb, 1000, False) == (10.0 * E8, 1.0)
    assert L.last_print(t, p, tb, 1003, False) == 9.9 * E8
    assert L.last_print(t, p, tb, 1002, False) == 10.0 * E8
    assert np.isnan(L.last_print(t, p, tb, 1000, True))


def test_dev_signs_and_closer_labels():
    assert L.dev_bps(101.0, 100.0, True) == 100.0 and L.dev_bps(101.0, 100.0, False) == -100.0  # buy pays more = worse; sell gets more = better
    dE, dB = np.array([-3.0, -10.0, -4.0]), np.array([20.0, -9.5, 4.2])
    assert list(L.closer(dE, dB)) == ["E", "T", "T"]
    assert list(L.closer(np.array([-20.0]), np.array([2.0]))) == ["B"]


def test_day_block_bootstrap_known_set():
    day = np.repeat(np.arange(40), 3)
    a = np.full(120, 2.0)
    b = np.full(120, 1.0)
    pt, lo, hi = L.day_boot(day, a, b, fn=lambda x, y: x / y)
    assert pt == 2.0 and lo == 2.0 and hi == 2.0
    rng = np.random.default_rng(1)
    x = rng.normal(5.0, 1.0, 400)
    d = np.repeat(np.arange(100), 4)
    pt, lo, hi = L.day_boot(d, x, np.ones(400), fn=lambda s, n: s / n)
    assert lo < pt < hi and hi - lo < 0.8 and abs(pt - x.mean()) < 1e-9
