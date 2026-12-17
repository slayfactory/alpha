"""Tests of wick_h2.py / wick_kernel_h2.py / wick_h2_agg.py (TK-1125 H2): the per-side kernel equals `wick_kernel.machines3` when both masks are equal, the sides are independent (switching the buy mask off leaves the sells
row for row), the phase guard is causal (a print of the second s or later cannot change the state at s) and not falling means what it says, the settings table, the stack of the table.
Run on srv: `cd /data/tk1125/code-h2 && /data/tk592/venv/bin/python -m pytest test_wick_h2.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_h2 as wh
import wick_h2_agg as ha
import wick_kernel as wk
import wick_kernel_h2 as wk2
import wick_only as wo
from test_wick_only import _rand_window


def _inputs(seed):
    t, p, w0, ns, y, c, sg, i0, i1, cn = _rand_window(seed)
    send, smin, smax = lv.second_arrays(t, p, float(w0), wo.LAT, len(c))
    return t, p, w0, ns, y, c, sg, i0, i1, send, smin, smax


def _run(k, t, p, i0, i1, w0, y, c, sg, ab, as_, send, smin, smax, lad, prm, vf=0):
    out = np.zeros((20000, 11))
    nofade = np.full(len(c), np.nan)
    mode, fi = wo.VARIANT[vf]
    if k == "h2":
        n = wk2.machines_h2(t, p, i0, i1, w0, y, c, sg, ab, as_, send, smin, smax, lad, 0.01, mode, 1.0, vf, prm, nofade, nofade, out, 0)
    else:
        n = wk.machines3(t, p, i0, i1, w0, y, c, sg, ab, send, smin, smax, lad, 0.01, mode, 1.0, vf, prm, nofade, nofade, out, 0)
    return out[:n].copy()


def test_equal_masks_equal_machines3():
    n_all = 0
    for seed in (1, 2, 3):
        t, p, w0, ns, y, c, sg, i0, i1, send, smin, smax = _inputs(seed)
        act = np.ones(len(c), np.int8)
        act[::7] = 0
        lad = np.array([5.0, 12.0, 30.0])
        for vf in range(4):
            prm = wo._prm()
            a = _run("m3", t, p, i0, i1, w0, y, c, sg, act, None, send, smin, smax, lad, prm, vf)
            b = _run("h2", t, p, i0, i1, w0, y, c, sg, act, act, send, smin, smax, lad, prm, vf)
            assert np.array_equal(a, b)
            n_all += len(a)
    assert n_all > 40


def test_sides_are_independent():
    t, p, w0, ns, y, c, sg, i0, i1, send, smin, smax = _inputs(4)
    act = np.ones(len(c), np.int8)
    zero = np.zeros(len(c), np.int8)
    lad = np.array([5.0, 12.0, 30.0])
    prm = wo._prm()
    both = _run("h2", t, p, i0, i1, w0, y, c, sg, act, act, send, smin, smax, lad, prm)
    sell = _run("h2", t, p, i0, i1, w0, y, c, sg, zero, act, send, smin, smax, lad, prm)
    buy = _run("h2", t, p, i0, i1, w0, y, c, sg, act, zero, send, smin, smax, lad, prm)
    assert len(sell) and len(buy) and set(sell[:, 1]) == {-1.0} and set(buy[:, 1]) == {1.0}
    assert np.array_equal(both[both[:, 1] < 0], sell) and np.array_equal(both[both[:, 1] > 0], buy)


def test_guard_not_falling_and_causal():
    y = np.concatenate([np.full(400, 100.0), np.linspace(100.0, 90.0, 400), np.linspace(90.0, 95.0, 400)])
    g = wh.guard_state(y, 1.0 / 20.0, 50)
    assert g[:50].sum() == 0                                           # unknown before the look-back = not armed
    assert g[100:400].all()                                            # flat: slow[s] == slow[s - lag] -> not falling (>=)
    assert g[500:780].sum() == 0                                       # the fall: the slow centre is below its value 50 s ago
    assert g[1000:].all()                                              # the rise back
    y2 = y.copy()
    y2[600:] += 7.0                                                    # a change from the second 600 on cannot move the state before 600
    assert np.array_equal(wh.guard_state(y2, 1.0 / 20.0, 50)[:600], g[:600])


def test_settings_table():
    S = wh.SETTINGS
    assert [s["id"] for s in S] == list(range(5)) and len({s["name"] for s in S}) == 5
    assert S[0]["fam"] == "base" and S[0]["gate"] is None and S[1]["gate"] == ("live", 1, 1.5) and S[1]["lad"] == ("live", (40.0, 55.0, 80.0))
    assert [s["sides"] for s in S] == ["both", "both", "sell", "guard", "guard"] and S[3]["guard"] == wh.G1 and S[4]["guard"] == wh.G2
    assert wo.SETTINGS[S[1]["v2_id"]]["exit"] == 0 and wo.SETTINGS[S[1]["v2_id"]]["gate"] == ("live", 1, 1.5)       # the v2 headline, rule a
    assert len(wh.WCOLS) == 8 + 10


def test_worst_stack_groups_within_600_s():
    f = pd.DataFrame(dict(t_in=[0, 100_000, 200_000, 2_000_000, 2_100_000], usd=[-1.0, -2.0, 1.0, -5.0, 1.0]))
    assert ha.worst_stack(f) == (-4.0, 2)
    assert ha.worst_stack(f.iloc[:0]) == (0.0, 0)


def test_count_of_coins():
    T = pd.DataFrame(dict(coin=["A", "B", "C"], h2_usd=[1.0, 2.0, 3.0], v2_usd=[0.0, 2.0, 5.0]))
    for c in ("base", "sellonly", "h2slow"):
        T[f"{c}_usd"] = 0.0
    for c in ("h2", "v2"):
        T[f"{c}_buy_usd"] = 0.0
        T[f"{c}_sell_usd"] = 0.0
        T[f"{c}_worst_stack"] = 0.0
    r = ha.count_of_coins(T).iloc[0]
    assert (r["a_above"], r["a_below"], r["tie"]) == (1, 1, 1)
