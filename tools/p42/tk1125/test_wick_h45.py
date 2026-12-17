"""Tests of wick_kernel_h5.py / wick_h5.py / wick_h4.py / wick_h5q.py (TK-1125 H4, H5): the H5 kernel with gcf == gc equals `wick_kernel_h2.machines_h2` (hence `machines3`) row for row; a different centre moves only the rung levels (the position
target and the recorded centre stay the live one); the fast centre is causal; the stall entry waits for the stall, the wait control does not; the walk-forward pick uses only earlier fills; the jump-gate state reads only prints before the touch.
Run on srv: `cd /data/tk1125/code-h45 && /data/tk592/venv/bin/python -m pytest test_wick_h45.py`."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers as lv
import wick_h3 as h3
import wick_h4 as h4
import wick_h5 as h5
import wick_h5q as h5q
import wick_kernel_h2 as wk2
import wick_kernel_h5 as wk5
import wick_only as wo
from test_wick_only import _rand_window


def _inputs(seed):
    t, p, w0, ns, y, c, sg, i0, i1, cn = _rand_window(seed)
    send, smin, smax = lv.second_arrays(t, p, float(w0), wo.LAT, len(c))
    return t, p, w0, ns, y, c, sg, i0, i1, send, smin, smax


def _run5(t, p, i0, i1, w0, y, c, gcf, sg, act, send, smin, smax, lad, prm, vf=0):
    out = np.zeros((20000, 11))
    nofade = np.full(len(c), np.nan)
    mode, fi = wo.VARIANT[vf]
    n = wk5.machines_h5(t, p, i0, i1, w0, y, c, gcf, sg, act, send, smin, smax, lad, 0.01, mode, 1.0, vf, prm, nofade, nofade, out, 0)
    return out[:n].copy()


def test_equal_centres_equal_machines_h2():
    n_all = 0
    for seed in (1, 2, 3):
        t, p, w0, ns, y, c, sg, i0, i1, send, smin, smax = _inputs(seed)
        act = np.ones(len(c), np.int8)
        act[::7] = 0
        lad = np.array([5.0, 12.0, 30.0])
        for vf in range(4):
            prm = wo._prm()
            nofade = np.full(len(c), np.nan)
            mode, fi = wo.VARIANT[vf]
            out = np.zeros((20000, 11))
            n = wk2.machines_h2(t, p, i0, i1, w0, y, c, sg, act, act, send, smin, smax, lad, 0.01, mode, 1.0, vf, prm, nofade, nofade, out, 0)
            a = out[:n].copy()
            b = _run5(t, p, i0, i1, w0, y, c, c.copy(), sg, act, send, smin, smax, lad, prm, vf)
            assert np.array_equal(a, b)
            n_all += len(a)
    assert n_all > 40


def test_other_centre_moves_levels_only():
    t, p, w0, ns, y, c, sg, i0, i1, send, smin, smax = _inputs(4)
    act = np.ones(len(c), np.int8)
    lad = np.array([5.0, 12.0, 30.0])
    prm = wo._prm()
    base = _run5(t, p, i0, i1, w0, y, c, c.copy(), sg, act, send, smin, smax, lad, prm)
    gf = h5.ema_series(np.ascontiguousarray(y, dtype=np.float64), 1.0 / 3.0)
    fast = _run5(t, p, i0, i1, w0, y, c, gf, sg, act, send, smin, smax, lad, prm)
    assert len(base) and len(fast) and not np.array_equal(base, fast)
    assert np.all(np.isfinite(fast[:, 10])) and np.all(fast[:, 10] > 0)                       # the recorded centre is the live one (a price), not an average of two


def test_fast_centre_is_causal_and_ema():
    y = np.concatenate([np.full(50, 100.0), np.full(50, 110.0)])
    e = h5.ema_series(y, 1.0 / 3.0)
    assert e[49] == 100.0 and abs(e[50] - (100.0 + 10.0 / 3.0)) < 1e-9 and e[-1] < 110.0
    y2 = y.copy()
    y2[70:] += 5.0
    assert np.array_equal(h5.ema_series(y2, 1.0 / 3.0)[:70], e[:70])                       # a later print cannot change the centre before it


def test_settings_table():
    S = h5.SETTINGS
    assert [s["id"] for s in S] == [0, 1, 2] and S[0]["alpha"] is None and S[1]["alpha"] > S[2]["alpha"] > 0.05              # both faster than the Kalman (gain 0.05)
    assert S[0]["gate"] == ("live", 1, 1.5) and S[0]["lad"] == ("live", (40.0, 55.0, 80.0))
    assert len(h5.WCOLS) == 8 + 3 and len(h5.FCOLS5) == len(wo.FCOLS) + 1


def _tape():
    # a long-side touch at t = 10 000 ms (price 100 -> 99) then the price keeps falling to 97 by 12 000, no new low for 3 s after 12 100, then back up
    t = np.array([0, 9_000, 10_000, 10_500, 11_000, 12_000, 12_100, 13_500, 16_000, 16_200, 20_000, 30_000], float)
    p = np.array([100.0, 100.0, 99.0, 98.0, 97.5, 97.0, 97.2, 97.4, 97.6, 98.0, 100.0, 101.0])
    nv = np.full(len(t), 1_000.0)
    return t, p, nv


def test_stall_entry_waits_for_the_stall_and_wait_does_not():
    t, p, nv = _tape()
    i_in, i_out = 2, 11
    e1 = h3.stall_entry(t, p, i_in, i_out, 1.0, 1000)
    e3 = h3.stall_entry(t, p, i_in, i_out, 1.0, 3000)
    assert e1 == 7 and t[e1] >= 12_000 + 1_000 + 4                                           # new low 97.0 at 12 000, then 18 s without a lower one: stall 1 s over at 13 004 -> the first print at or after is 13 500
    assert e3 == 8 and t[e3] >= 12_000 + 3_000 + 4                                           # 3 s without a new low -> 15 004 -> the print at 16 000
    f = dict(sd=1.0, p_in=99.0, t_in=10_000.0, p_out=100.0, t_out=30_000.0, fee_out=1.4)
    ent, net, te, pe = h4.sim_fill(t, p, nv, f)
    assert ent[0] and abs(net[0] - ((100 - 99) / 99 * 1e4 - 1.4 - 1.4)) < 1e-9                          # touch = v2
    assert ent[1] and pe[1] == 97.4 and net[1] > net[0]                                    # entered nearer the tip of the leg
    assert ent[2] and pe[2] == 97.6
    assert ent[3] and te[3] == 12_000.0 and pe[3] == 97.0                                  # the plain 1 s wait: the first print at or after 11 004, whatever the price did
    assert ent[4] and te[4] == 13_500.0


def test_pick_uses_only_earlier_fills_and_defaults_to_touch():
    hist = [dict(t_out=100.0 * i, net=np.array([-1.0, 2.0, 0.0, 0.0, 0.0])) for i in range(1, 8)]
    assert h4.pick(hist, 50.0)[0] == 0 and h4.pick(hist, 450.0)[0] == 0                       # < 5 fills closed by D -> touch
    assert h4.pick(hist, 800.0) == (1, 7)                                                    # 7 earlier fills: stall 1 s has the largest sum
    hist2 = hist + [dict(t_out=10_000.0, net=np.array([0.0, -999.0, 0.0, 0.0, 0.0]))]
    assert h4.pick(hist2, 800.0) == (1, 7)                                                   # a fill closed after D is not seen


def test_jump_state_reads_only_prints_before_the_touch():
    t = np.arange(0, 4_000_000, 1000.0)
    p = 100.0 + np.sin(t / 7e4)
    i_in = 3_000
    m, Q, n = h5q.move_state(t, p, t[i_in], i_in, 1.0)
    assert n >= 1700 and all(np.isfinite(Q)) and Q[1] >= Q[0] >= 0
    p2 = p.copy()
    p2[i_in + 1:] += 50.0                                                                    # prints after the touch cannot change the state
    m2, Q2, n2 = h5q.move_state(t, p2, t[i_in], i_in, 1.0)
    assert (m, Q, n) == (m2, Q2, n2)
