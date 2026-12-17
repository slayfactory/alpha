"""Tests of wick_page_export.py: the GMT+4 month edges, the per-second high / low / last, the episode file round trip, the «at the wick» rule, the $ check, the window columns against levers.py."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_page_export as w


def test_parse_and_months():
    assert w.parse_ms("14.10.2026 00:00:00") == w.month_ms("2026-10")[0]
    a, b = w.month_ms("2026-10")
    assert b == w.parse_ms("14.11.2026 00:00:00") and b - a == 31 * 86_400_000
    assert w.month_ms("2026-12")[1] == w.parse_ms("14.01.2027 00:00:00")
    assert w.month_label("2026-10") == "14.10 – 13.11.2026"
    assert w.month_label("2026-09") == "14.09 – 13.10.2026"


def test_second_series_keeps_every_extreme():
    t = np.array([10_100, 10_200, 10_900, 12_500, 12_600], np.int64)
    p = np.array([100, 90, 95, 120, 110], np.int64)
    hi, lo, last = w.second_series(t, p, 10_000, 4)
    assert hi[0] == 100 and lo[0] == 90 and last[0] == 95            # second 0: prints at 100, 90, 95 -> the wick low 90 is kept
    assert hi[1] == lo[1] == last[1] == 95                           # empty second carries the last print
    assert hi[2] == 120 and lo[2] == 110 and last[2] == 110
    assert last[3] == 110


def test_pack_round_trip():
    last = np.array([5, 6, 6, 9], np.int64)
    up = np.array([0, 1, 0, 2], np.int64)
    buf = w.pack_episode({"coin": "X", "n": 4}, [("last", last, True), ("up", up, False)])
    meta, a = w.unpack_episode(buf)
    assert meta["coin"] == "X" and a["last"].tolist() == last.tolist() and a["up"].tolist() == up.tolist()


def test_nearest_wick_and_at_wick_rule():
    wt = np.array([1_000.0, 50_000.0])
    j, d = w.nearest_wick(wt, 51_500.0)
    assert j == 1 and d == 1_500.0 and abs(d) <= w.AT_WICK_MS
    j, d = w.nearest_wick(wt, 47_000.0)
    assert j == 1 and d == -3_000.0 and abs(d) > w.AT_WICK_MS        # 3 s before the extreme is NOT at the wick
    assert w.nearest_wick(np.zeros(0), 5.0) == (-1, None)


def test_usd_check_maker_and_taker():
    # a buy at 100, exit at 101 by a maker target: 1 % of 500 $ = 5 $ minus 2 x 1.4 bps of 500 $ = 0.14 $
    a, b = w.usd_check(1, 100.0, 101.0, 0)
    assert abs(a - (5.0 - 0.14)) < 1e-9 and b < a
    a, b = w.usd_check(-1, 100.0, 99.0, 2)                          # a sell, a time-out taker exit: 3.5 bps on the exit leg
    assert abs(a - (5.0 - (1.4 + 3.5) * 0.05)) < 1e-9


def test_window_columns_match_levers():
    import levers as lv
    assert tuple(lv.WCOLS) == w.WCOLS


def test_chains():
    tk = np.array([0, 1_000, 200_000_000], np.int64)
    s, e = w.chains(tk, w.H24_MS)
    assert s.tolist() == [0, 200_000_000] and e[0] == 1_000 + w.H24_MS
