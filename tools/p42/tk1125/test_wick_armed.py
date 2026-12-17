"""TK-1125 pass 2: tests of the armed exit kernel and the last-10 key (run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_armed.py, or plain python)."""
import numpy as np

import wick_armed as wa


def test_armed_exit_latencies_and_taker_flag():
    # buy fill at print 0 (price 99), target 100.5, tick 0.01
    t = np.array([0, 1, 3, 10, 300, 700_000], np.int64)
    p = np.array([99.0, 100.6, 99.5, 100.7, 99.0, 98.0])
    res = np.empty((4, 7))
    j0 = wa.armed(t, p, 0, 100.5, 1, 0.01, wa.LATS, res)
    assert j0 == 1
    assert (res[0, 0], res[0, 2], res[0, 3]) == (1.0, 1.0, 0.0)          # L 0: first print through, dt 1
    assert (res[1, 0], res[1, 2], res[1, 3]) == (1.0, 10.0, 1.0)         # L 2: the print at dt 1 is inside the latency; last print <= 2 ms (100.6) is through -> taker; exit at dt 10
    assert (res[2, 0], res[2, 2], res[2, 3]) == (1.0, 10.0, 0.0)         # L 4: last print <= 4 ms is 99.5 (not through) -> maker; exit at dt 10
    assert (res[3, 0], res[3, 1], res[3, 2]) == (3.0, 98.0, 700_000.0)   # L 230: no print through after 230 ms -> time-out at the first print later than 600 s
    assert res[2, 4] == 99.0                                             # farthest print against the fill before the exit (for L 4: 99.0 is the fill print itself)


def test_open_at_day_end_is_kept():
    t = np.array([0, 5, 100], np.int64)
    p = np.array([99.0, 99.2, 99.1])
    res = np.empty((4, 7))
    j0 = wa.armed(t, p, 0, 100.5, 1, 0.01, wa.LATS, res)
    assert j0 == 3 and all(res[l, 0] == 4.0 and res[l, 1] == 99.1 and res[l, 2] == 100.0 for l in range(4))


def test_last10_counts_only_late_returns_and_visible_outcomes():
    n = 13
    E = np.zeros((n, wa.NCOL + 1))
    E[:, 0] = 1
    E[:, 1] = 4
    E[:, 2] = np.arange(n) * 1000.0
    E[:, 12] = 1                      # first-passage class: return
    E[:, 14] = 3.0                    # ... at dt 3 ms
    cd = np.zeros(n)
    r_l0 = wa.last10(E, cd, 0)        # L 0: every return counts
    assert np.isnan(r_l0[:10]).all() and r_l0[10] == 1.0
    r_l4 = wa.last10(E, cd, 4)        # L 4: returns at 3 ms are not later than L -> share 0
    assert r_l4[10] == 0.0
    # strict visibility: a fill every 9 ms, first-passage return at dt 5 (> L 4): the outcome of fill j is visible at ti_j + 5 + 4 = ti_(j+1) -> NOT yet (end + L < fill time is strict)
    E[:, 2] = np.arange(n) * 9.0
    E[:, 14] = 5.0
    r = wa.last10(E, cd, 4)
    assert np.isnan(r[10]) and r[11] == 1.0     # fill 10 sees outcomes 0..8 only (9 of them); fill 11 sees 0..9 (10)


if __name__ == "__main__":
    test_armed_exit_latencies_and_taker_flag()
    test_open_at_day_end_is_kept()
    test_last10_counts_only_late_returns_and_visible_outcomes()
    print("ok")
