"""TK-1107 1D: the pure parts of the P-PATH pass (bar aggregation, entry-aligned seconds, ATR(14)) on synthetic ticks."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk1107"))
import path_pass as P  # noqa: E402


def test_agg_ohlc_and_carry():
    t = np.array([1000, 1500, 3500], np.int64)
    p = np.array([100, 105, 95], np.int64)
    v = np.array([1.0, 2.0, 4.0])
    b = np.array([True, False, True])
    a = P.agg(t, p, v, b, np.array([1000, 2000, 3000, 4000], np.int64), 99)
    assert a["o"].tolist() == [100, 105, 95] and a["c"].tolist() == [105, 105, 95]      # bar 1 is empty: carries the last print
    assert a["h"].tolist() == [105, 105, 95] and a["l"].tolist() == [100, 105, 95]
    assert a["cnt"].tolist() == [2, 0, 1] and a["nbuy"].tolist() == [1, 0, 1]
    assert a["bv"].tolist() == [1.0, 0.0, 4.0] and a["sv"].tolist() == [2.0, 0.0, 0.0]


def test_agg_leading_empty_uses_carry0_and_ignores_ticks_outside():
    t = np.array([500, 2500, 9999], np.int64)
    p = np.array([1, 7, 8], np.int64)
    a = P.agg(t, p, np.ones(3), np.ones(3, bool), np.array([1000, 2000, 3000], np.int64), 42)
    assert a["c"].tolist() == [42, 7] and a["cnt"].tolist() == [0, 1]                  # tick 500 is before the grid, 9999 after it


def test_entry_aligned_seconds_exclude_the_entry_print_and_close_at_whole_ages():
    ent = 10_000
    t = np.array([ent, ent + 1, ent + 1000, ent + 1001, ent + 2000], np.int64)
    p = np.array([50, 51, 52, 53, 54], np.int64)
    i = int(np.searchsorted(t, ent, "right"))                                          # prints strictly after the entry fill
    bounds = ent + 1 + np.arange(3, dtype=np.int64) * 1000
    a = P.agg(t[i:], p[i:], np.ones(4), np.ones(4, bool), bounds, 50)
    assert a["cnt"].tolist() == [2, 2]                                                 # ages 1..1000 ms in bar 0, 1001..2000 in bar 1
    assert a["c"].tolist() == [52, 54]


def test_atr14_is_the_sum_of_true_range_over_14_bars_divided_by_14():
    rng = np.random.default_rng(1)
    c = np.cumsum(rng.integers(-5, 6, 30)) + 1000
    h = c + rng.integers(0, 4, 30)
    lo = c - rng.integers(0, 4, 30)
    tr, atr = P.atr14(h.astype(np.int64), lo.astype(np.int64), c.astype(np.int64), 1000)
    prev = np.concatenate([[1000], c[:-1]])
    want = np.maximum(h - lo, np.maximum(np.abs(h - prev), np.abs(lo - prev)))
    assert np.allclose(tr, want)
    assert np.isnan(atr[:13]).all() and np.allclose(atr[13], want[:14].sum() / 14) and np.allclose(atr[29], want[16:30].sum() / 14)
