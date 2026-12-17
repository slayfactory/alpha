"""TK-1125 pass 5: tests of the stack flags, the reaction columns and the fill keys (run on srv: /data/tk592/venv/bin/python -m pytest -q test_pass5.py, or plain python)."""
import numpy as np

import pass5 as p5
import wick_armed as wa


def _ev(rows):
    """rows = (side, k, ti, cls, dt) of the L 4 ms outcome -> an event block of wa.NCOL columns."""
    E = np.zeros((len(rows), wa.NCOL))
    for r, (side, k, ti, cls, dt) in enumerate(rows):
        E[r, 0], E[r, 1], E[r, 2] = side, k, ti
        E[r, 12 + 6 * 2], E[r, 12 + 6 * 2 + 2] = cls, dt
    return E


def test_stack_anchor_is_the_earliest_open_fill_of_the_same_rung():
    E = _ev([(1, 4.0, 0.0, 1, 5000.0), (1, 4.0, 1000.0, 1, 100.0), (1, 4.0, 20_000.0, 1, 10.0),   # rung (buy, 4): the second is busy (the first ends at 5004), the third is free
             (1, 8.0, 500.0, 1, 100.0),                                                            # another rung with one fill: free
             (-1, 4.0, 600.0, 1, 100.0),                                                           # the other side: free
             (1, 16.0, 0.0, 4, 0.0), (1, 16.0, 7_000_000.0, 1, 5.0)])                              # open at the day end: never closes -> the later fill is busy
    anc = p5.stack_anchor_ti(E, np.zeros(len(E), np.int64))
    assert np.isnan(anc[[0, 2, 3, 4, 5]]).all()
    assert anc[1] == 0.0 and anc[6] == 0.0


def test_stack_anchor_edge_end_plus_latency_and_two_coin_days():
    # the earlier outcome is known at ti + dt + 4 ms: a fill at exactly that ms is still busy, one ms later it is free
    E = _ev([(1, 4.0, 0.0, 1, 100.0), (1, 4.0, 104.0, 1, 10.0), (1, 4.0, 105.0, 1, 10.0)])
    anc = p5.stack_anchor_ti(E, np.zeros(3, np.int64))
    assert anc[1] == 0.0 and anc[2] == 104.0          # the second is busy (104 <= 104); the third is busy through the second (its end 118 >= 105; the first is over at 104)
    E2 = _ev([(1, 4.0, 0.0, 1, 100.0), (1, 4.0, 105.0, 1, 10.0)])
    assert np.isnan(p5.stack_anchor_ti(E2, np.zeros(2, np.int64))[1])        # 105 > 104: free
    E3 = _ev([(1, 4.0, 0.0, 1, 100.0), (1, 4.0, 50.0, 1, 10.0)])
    assert np.isnan(p5.stack_anchor_ti(E3, np.array([0, 1]))[1])             # the same rung on another coin-day is not the same rung


def test_react_columns_on_a_toy_tape():
    t = np.array([500, 700, 1000, 1200, 1300, 1700], np.int64)
    p = np.array([100.0, 99.8, 99.5, 99.6, 99.55, 99.3])
    nv = np.array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    tb = np.array([False, False, True, True, False, True])
    out = np.full((1, 8), np.nan)
    p5.react(t, p, nv, tb, np.array([1000.0]), np.array([1700.0]), np.array([1.0]), np.array([100.0]), out)
    o = out[0]
    assert o[0] == 700 and o[1] == 5.0 and o[2] == 5.0                        # (1200, 1700) holds the print at 1300 only: 5; (500, 1000] holds 700 and 1000: 2 + 3
    assert o[3] == 12.0                                                       # the 500-ms window ending at 1300 holds 1000, 1200, 1300: 3 + 4 + 5
    assert o[4] == 3 and o[5] == 3                                            # prints in (700, 1700) before the refill; prints in (0, 1000] at the earlier fill... 500, 700, 1000 -> 3
    assert abs(o[6] - 7 / 12) < 1e-12                                         # with-us (buyer) notional of the prints at 1000, 1200, 1300: 3 + 4 of 12
    assert abs(o[7] - 0.1) < 1e-12                                            # extreme 99.5 (the print at 1000), last 99.55, target 100: 0.05 / 0.5


def test_fill_keys_are_unique_and_first_of_picks_the_earliest():
    cd = np.array([0, 0, 1, 1, 1])
    side = np.array([1.0, 1.0, 1.0, -1.0, 1.0])
    k = np.array([4.0, 4.0, 4.0, 4.0, 8.0])
    ti = np.array([100.0, 50.0, 100.0, 100.0, 100.0])
    key = p5.fkey(cd, side, k, ti)
    assert len(set(key.tolist())) == 5
    rungkey = cd * 10 + (k == 8) * 1 + (side < 0) * 5
    assert sorted(p5.first_of(np.arange(5), rungkey, ti).tolist()) == [1, 2, 3, 4]     # rung (cd 0, buy, 4): the fill at 50 ms, not the one at 100


if __name__ == "__main__":
    test_stack_anchor_is_the_earliest_open_fill_of_the_same_rung()
    test_stack_anchor_edge_end_plus_latency_and_two_coin_days()
    test_react_columns_on_a_toy_tape()
    test_fill_keys_are_unique_and_first_of_picks_the_earliest()
    print("ok")
