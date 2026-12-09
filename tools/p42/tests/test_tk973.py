"""TK-973: cell outcomes of one break — the take fills only THROUGH T, the stop at its trigger print, the time stop at the last print
before entry + H; shorts mirror; the bar rule counts a stop in the break minute only from the close; the N-hour break keeps its cooldown."""
import os
import sys

import numpy as np
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk973"))
pytest.importorskip("numba")
import tk973 as K  # noqa: E402

E = 100_000 * 10**8


def path(points, step_ms=1_000, n_tail=4_000):
    """entry print at t = 0 then the given prices (relative bps), then a flat tail long enough for the 60-min time stop."""
    t = [0] + [step_ms * (i + 1) for i in range(len(points))]
    p = [E] + [int(E * (1 + b / 1e4)) for b in points]
    last = p[-1]
    for k in range(n_tail):
        t.append(t[-1] + 1_000)
        p.append(last)
    return np.array(t, np.int64), np.array(p, np.int64)


def cell(res, T, S, H):
    return res[K.CELLS.index((T, S, H))]


def test_take_needs_trade_through():
    t, p = path([30, 29, 30.0001])
    e, te, res, hz = K.outcomes(t, p, 0, 1)
    # exactly +30 is not through; the third print is
    assert cell(res, 30, 100, 60)[0] == K.EXIT_TAKE
    assert cell(res, 30, 100, 60)[2] == 3_000
    assert cell(res, 30, 100, 60)[1] == pytest.approx(30 - 7)


def test_take_at_exactly_T_does_not_fill():
    t, p = path([30, 30, 30])
    _, _, res, _ = K.outcomes(t, p, 0, 1)
    assert cell(res, 30, 100, 60)[0] == K.EXIT_TIME
    assert cell(res, 30, 100, 60)[1] == pytest.approx(30 - 10, abs=0.01)


def test_stop_fills_at_trigger_print_and_short_mirrors():
    t, p = path([-10, -55, 40])
    _, _, res, _ = K.outcomes(t, p, 0, 1)
    k, net, ex = cell(res, 30, 50, 60)
    assert k == K.EXIT_STOP and ex == 2_000 and net == pytest.approx(-55 - 10, abs=0.01)
    _, _, rs, _ = K.outcomes(t, p, 0, -1)          # short: −55 bps price = +55 for the short → take 30 at the second print
    assert cell(rs, 30, 50, 60)[0] == K.EXIT_TAKE and cell(rs, 30, 50, 60)[2] == 2_000


def test_time_stop_15_vs_60():
    t, p = path([5] * 10)
    _, _, res, _ = K.outcomes(t, p, 0, 1)
    k15, net15, ex15 = cell(res, 50, 100, 15)
    assert k15 == K.EXIT_TIME and ex15 == 15 * 60_000 and net15 == pytest.approx(5 - 10, abs=0.01)


def test_bar_rule_break_minute_low_ignored_close_counts():
    n = 70
    o = np.full(n, E, np.int64)
    h, l, c = o.copy(), o.copy(), o.copy()
    l[0] = int(E * (1 - 80 / 1e4))         # the low of the break minute (before the pierce) does not stop
    ok = np.ones(n, bool)
    res = K.bar_outcomes(0, 1, E, o, h, l, c, ok, 0, 0)
    assert cell(res, 30, 50, 60)[0] == K.EXIT_TIME
    c[0] = int(E * (1 - 60 / 1e4))         # the close at / beyond the stop does
    res = K.bar_outcomes(0, 1, E, o, h, l, c, ok, 0, 0)
    assert cell(res, 30, 50, 60)[0] == K.EXIT_STOP
    c[0] = E
    h[3], l[3] = int(E * (1 + 40 / 1e4)), int(E * (1 - 60 / 1e4))   # both inside a later minute → stop
    res = K.bar_outcomes(0, 1, E, o, h, l, c, ok, 0, 0)
    assert cell(res, 30, 50, 60)[0] == K.EXIT_STOP


def test_hn_cooldown():
    n = 60 * 10
    h = np.full(n, 100, np.int64)
    h[300] = 101
    h[301] = 102                             # a new high the next minute: inside the 1-h cooldown
    h[400] = 103                             # after the cooldown
    l = np.full(n, 90, np.int64)
    ok = np.ones(n, bool)
    ev = [e for e in K.hn_events(0, h, l, ok, 1) if e[1] == 1]
    assert [e[0] for e in ev] == [300, 400]
    assert ev[0][2] == 100
