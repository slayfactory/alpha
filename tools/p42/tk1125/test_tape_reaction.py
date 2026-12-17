"""TK-1125 tape_reaction.py: the reaction instants, the virtual entries and the exit on small synthetic tapes (run: PYTHONPATH=tools/p42/tk1125 python -m pytest -q test_tape_reaction.py)."""
import numpy as np

import tape_reaction as tr_

TICK = 0.5
PL, TG = 96.0, 100.0


def tape(rows):
    """rows = (t ms, price, notional, taker_buy)."""
    t = np.array([r[0] for r in rows], np.int64)
    p = np.array([r[1] for r in rows], float)
    nv = np.array([r[2] for r in rows], float)
    tb = np.array([bool(r[3]) for r in rows])
    return t, p, nv, tb


def day(rows, touches=(1000,)):
    t, p, nv, tb = tape(rows)
    nt = len(touches)
    st = np.zeros(nt, np.int8)
    rest = np.full((nt, 6), np.nan)
    endi = np.full((nt, 2), np.nan)
    tr = np.full((nt, 4), np.nan)
    var = np.full((nt, tr_.NV, tr_.NF), np.nan)
    tr_.day_kernel(t, p, nv, tb, np.array(touches, np.int64), np.full(nt, PL), np.full(nt, TG), TICK, st, rest, endi, tr, var)
    return t, st, rest, endi, tr, var


HEAD = [(0, 100.0, 1, 0), (1000, 95.0, 10, 0)]                      # the touch: a print under the level after one above it


def test_resting_exit_class_time_and_net():
    rows = HEAD + [(1002, 95.5, 1, 0), (3000, 100.5, 1, 1)]
    t, st, rest, endi, tr, var = day(rows)
    assert st[0] == 0
    assert rest[0, 0] == 1.0 and rest[0, 2] == 3000 and rest[0, 3] == 0.0           # the centre, at the first print strictly through it; the last print at 1004 ms was not through
    assert abs(rest[0, 5] - ((TG - PL) / PL * 1e4 - 2.8)) < 1e-9                    # entry at the level, maker both legs
    assert endi[0, 0] == 2000 and endi[0, 1] == 1.0


def test_exit_is_taker_when_the_print_at_arming_is_through():
    rows = HEAD + [(1003, 100.6, 1, 1), (3000, 100.6, 1, 1)]                       # through the centre 3 ms after the entry: the sell limit is marketable
    t, st, rest, endi, tr, var = day(rows)
    assert rest[0, 0] == 1.0 and rest[0, 3] == 1.0 and rest[0, 2] == 3000          # exit print later than 4 ms; taker flag from the print at the arming instant
    assert endi[0, 0] == 3                                                           # but the episode (the virtual entries) ended with the first print through the centre


def test_time_out_is_600_s_after_the_touch():
    rows = HEAD + [(5000, 95.2, 1, 0), (601_000, 95.3, 1, 0), (601_500, 95.4, 1, 0), (900_000, 95.4, 1, 0)]
    t, st, rest, endi, tr, var = day(rows)
    assert rest[0, 0] == 3.0 and rest[0, 2] == 601_500 and rest[0, 1] == 95.4       # the first print later than 600 s after the touch (601 000 is exactly 600 s: not later)
    assert endi[0, 1] == 3.0


def test_decay_fires_when_the_old_prints_leave_the_window():
    rows = [(600, 96.0, 100, 0), (700, 96.0, 100, 0), (800, 96.0, 100, 0), (900, 96.5, 100, 0), (1000, 95.0, 100, 0)]
    rows = [(0, 100.0, 1, 0)] + rows + [(1100, 95.2, 1, 0), (1300, 95.2, 1, 0), (5000, 95.2, 1, 0), (700_000, 95.2, 1, 0)]
    t, st, rest, endi, tr, var = day(rows, touches=(1000,))
    assert tr[0, 0] == 500.0                                                         # at 1500 ms the touch's own print leaves the window: 2 against a peak of 500
    assert np.isnan(var[0, 0, 0]) and np.isnan(var[0, 1, 0])                         # no taker-buy print and no print under the last one (95.2) follow: no entry


def test_decay_not_before_500_ms_and_not_when_the_tape_is_busy():
    rows = [(0, 100.0, 1, 0), (1000, 95.0, 100, 0)] + [(1000 + 100 * k, 95.1, 100, 0) for k in range(1, 30)] + [(3950, 100.6, 100, 1)]
    t, st, rest, endi, tr, var = day(rows)
    assert np.isnan(tr[0, 0])                                                        # the last 500 ms are as heavy as the peak until the episode ends at 3950 ms
    rows = rows[:-1] + [(700_000, 95.1, 1, 0)]
    t, st, rest, endi, tr, var = day(rows)
    assert tr[0, 0] == 3300.0                                                        # the tape stops at 3900 ms: at 4300 ms one print is left in the window against a peak of 500 - 600


def test_flip_fires_on_the_fourth_taker_buy():
    rows = HEAD + [(1100, 95.1, 10, 1), (1200, 95.1, 10, 1), (1300, 95.1, 10, 1), (1400, 95.1, 10, 1), (1500, 95.1, 10, 1), (2000, 94.8, 1, 0), (4000, 100.6, 1, 1)]
    t, st, rest, endi, tr, var = day(rows)
    assert tr[0, 1] == 400.0                                                         # 5 prints in the last 1 s (the touch and four buys), buy share 40 / 50 >= 60 %
    v = 1 * 2 + 0                                                                    # flip / taker
    assert var[0, v, 0] == 1500 and var[0, v, 1] == 95.1                             # the first taker-buy print at >= 1404 ms
    assert var[0, v, 2] == 1.0 and var[0, v, 3] == 4000
    assert abs(var[0, v, 4] - ((TG - 95.1) / 95.1 * 1e4 - 3.5 - 1.4)) < 1e-9        # taker entry, maker exit
    v = 1 * 2 + 1                                                                    # flip / maker: a limit at the print of the decision (95.1), filled by the print at 94.8
    assert var[0, v, 0] == 2000 and var[0, v, 1] == 95.1
    assert abs(var[0, v, 4] - ((TG - 95.1) / 95.1 * 1e4 - 1.4 - 1.4)) < 1e-9


def test_centre_passed_before_the_reaction_earns_nothing():
    rows = HEAD + [(1100, 95.1, 10, 1), (1200, 95.1, 10, 1), (1250, 100.6, 1, 1), (1300, 95.1, 10, 1), (1400, 95.1, 10, 1), (1500, 95.1, 10, 1)]
    t, st, rest, endi, tr, var = day(rows)
    assert np.isnan(tr[0, 1]) and np.isnan(var[0, 2, 0])                             # the episode ended at 1250: no later print is a reaction or an entry
    assert endi[0, 0] == 250 and endi[0, 1] == 1.0


def test_turn_and_the_wait_twin():
    rows = HEAD + [(1100, 95.2, 1, 0), (3000, 96.5, 1, 1), (4000, 96.5, 1, 1), (9000, 100.6, 1, 1)]
    t, st, rest, endi, tr, var = day(rows)
    assert tr[0, 3] == 2000.0                                                        # retrace (96.5 - 95) / (100 - 95) = 0.3 >= 0.25
    g = list(tr_.WAITS).index(2000)
    assert var[0, 16 + g * 2, 0] == 4000 and var[0, 16 + g * 2, 1] == 96.5           # the wait twin at 2 s (decision at 3 000 ms): the first taker-buy print at >= 3004 ms is the one of 4 000
    assert var[0, 16 + g * 2, 2] == 1.0 and var[0, 16 + g * 2, 3] == 9000


def test_shifted_twin_uses_the_delay_of_another_touch():
    rows = [(0, 100.0, 1, 0), (1000, 95.0, 10, 0), (1100, 95.1, 10, 1), (1200, 95.1, 10, 1), (1300, 95.1, 10, 1), (1400, 95.1, 10, 1), (1500, 95.1, 10, 1),
            (20_000, 100.0, 1, 0), (21_000, 95.0, 10, 0), (21_500, 95.1, 1, 1), (24_000, 95.1, 1, 1), (30_000, 100.6, 1, 1)]
    t, st, rest, endi, tr, var = day(rows, touches=(1000, 21_000))
    assert tr[0, 1] == 400.0 and np.isnan(tr[1, 1])                                  # the second touch has no flip
    v = 8 + 1 * 2 + 0                                                                # flip / taker shifted: the second touch enters 400 ms after its touch
    assert var[1, v, 0] == 21_500 and var[1, v, 1] == 95.1
    assert np.isnan(var[0, v, 0])                                                    # the first touch has no other touch with a flip to borrow from
