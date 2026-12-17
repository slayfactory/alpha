"""TK-1125 pass 3: tests of the continuation kernel and the month allocation (run on srv: /data/tk592/venv/bin/python -m pytest -q test_unpicked.py, or plain python)."""
import numpy as np

import unpicked as up


def _rev(t, p, side, target, ti=0):
    t = np.array(t, np.int64)
    p = np.array(p, np.float64)
    out = np.zeros((1, 4))
    up.rev_all(t, p, np.array([ti], np.int64), np.array([float(side)]), np.array([float(target)]), 0.01, 4, 600_000, out)
    return out[0]


def test_continuation_enters_after_L_and_exits_on_the_centre_print():
    # buy fill (side +1) at print 0 (99.0), centre 100.5: the print at 3 ms is inside L 4, the entry is the first print later than 4 ms (98.0 at 10 ms); stop = the first print through 100.5 (100.6 at 50 ms)
    r = _rev([0, 3, 10, 50, 700_000], [99.0, 98.5, 98.0, 100.6, 90.0], 1, 100.5)
    assert tuple(r) == (1.0, 98.0, 100.6, 50.0)


def test_continuation_no_trade_when_already_through_the_centre_at_the_entry():
    r = _rev([0, 3, 10], [99.0, 100.6, 100.7], 1, 100.5)
    assert r[0] == -1.0 and r[1] == 100.7


def test_continuation_time_out_and_day_end():
    assert tuple(_rev([0, 10, 700_000], [99.0, 98.0, 97.0], 1, 100.5)) == (3.0, 98.0, 97.0, 700_000.0)
    assert tuple(_rev([0, 10, 100], [99.0, 98.0, 97.0], 1, 100.5)) == (4.0, 98.0, 97.0, 100.0)
    assert _rev([0, 3], [99.0, 98.0], 1, 100.5)[0] == 0.0                     # no print later than L: no data


def test_continuation_sell_side_mirrors():
    # sell fill (side -1) at 101.0, centre 99.5 (below); entry 102.0; the stop = a print below 99.5 - half a tick
    r = _rev([0, 10, 50], [101.0, 102.0, 99.4], -1, 99.5)
    assert tuple(r) == (1.0, 102.0, 99.4, 50.0)


def test_alloc_is_proportional_and_sums_to_n():
    got = up.alloc({"2026-06": 2000, "2026-07": 1000, "2026-08": 1000}, 1000)
    assert got == {"2026-06": 500, "2026-07": 250, "2026-08": 250}
    got = up.alloc({"a": 3, "b": 3, "c": 4}, 5)
    assert sum(got.values()) == 5 and got["c"] == 2


if __name__ == "__main__":
    test_continuation_enters_after_L_and_exits_on_the_centre_print()
    test_continuation_no_trade_when_already_through_the_centre_at_the_entry()
    test_continuation_time_out_and_day_end()
    test_continuation_sell_side_mirrors()
    test_alloc_is_proportional_and_sums_to_n()
    print("ok")
