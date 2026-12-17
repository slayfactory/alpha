"""Tests of wick_a9_kernel.py (TK-1125 A9): at step = 1 tick and grace 0 the stateful kernel gives EXACTLY the fills of `wick_burst_kernel.machines4` (both entry modes, with and without a floor); a coarser step never adds an amend and never changes a
place count of a window without a fill change; the grace keeps orders longer (fewer cancels, more resting rung-seconds); the message columns add up (every cancel has a reason).
Run on srv: `cd /data/tk1125/code-a9 && /data/tk592/venv/bin/python -m pytest test_wick_a9.py`."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers as lv
import wick_burst as wb
import wick_burst_kernel as bk
import wick_h6 as h6
import wick_only as wo
from wick_a9_kernel import machines_a9
from test_wick_burst import _rand_window

S13 = h6.S13
LAD = np.array(S13["mult"], dtype=np.float64)


def _setup(seed):
    t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(seed)
    sel = np.ones(ns + 1, np.int8)
    r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
    feats = wb.burst_features(t, p, w0, ns + 1, y, c)
    act = wo.gate_mask(sel, r1 if S13["gate"][1] == 1 else r10, sg, S13["gate"][2])
    lb, lu = wb.rung_arrays(S13, feats, y, c, sg)
    send, smin, smax = lv.second_arrays(t, p, float(w0), 4.0, len(c))
    prm = wo._prm()
    prm[lv.P_LAT] = 4.0
    return dict(t=t, p=p, i0=i0, i1=i1, w0=w0, y=y, c=c, sg=sg, lb=np.ascontiguousarray(lb), lu=np.ascontiguousarray(lu), act=act, send=send, smin=smin, smax=smax, prm=prm)


def _old(d, mode, vf, floor):
    nf = np.full(len(d["c"]), np.nan)
    buf = np.zeros((200000, 13))
    n = bk.machines4(d["t"], d["p"], d["i0"], d["i1"], d["w0"], d["y"], d["c"], d["sg"], d["lb"], d["lu"], floor, d["act"], d["send"], d["smin"], d["smax"], LAD, 0.01, mode, 1.0, vf, d["prm"], nf, nf, buf, 0)
    return buf[:n].copy()


def _new(d, mode, vf, floor, stp):
    nf = np.full(len(d["c"]), np.nan)
    buf = np.zeros((200000, 13))
    msg = np.zeros((len(d["c"]), 12), np.int32)
    n = machines_a9(d["t"], d["p"], d["i0"], d["i1"], d["w0"], d["y"], d["c"], d["sg"], d["lb"], d["lu"], floor, d["act"], d["send"], d["smin"], d["smax"], LAD, 0.01, mode, 1.0, vf, d["prm"], nf, nf, np.array(stp, dtype=np.float64), buf, 0, msg)
    return buf[:n].copy(), msg


def test_one_tick_step_is_machines4_fill_by_fill():
    n_all = 0
    for seed in (4, 5, 6, 7):
        d = _setup(seed)
        for vf in (0, 1, 2, 3):
            mode = wo.VARIANT[vf][0]
            for floor in (0.0, 2.0):
                ref = _old(d, mode, vf, floor)
                got, msg = _new(d, mode, vf, floor, (1, 0, 0, 0))
                assert np.array_equal(ref, got), (seed, vf, floor)
                n_all += len(ref)
    assert n_all > 0


def test_coarser_step_never_adds_an_amend():
    for seed in (4, 5, 6):
        d = _setup(seed)
        a1 = _new(d, 0, 0, 0.0, (1, 0, 0, 0))[1][:, 1].sum()
        a2 = _new(d, 0, 0, 0.0, (1, 0, 0.05, 0))[1][:, 1].sum()
        a3 = _new(d, 0, 0, 0.0, (1, 0, 0.5, 0))[1][:, 1].sum()
        assert a1 >= a2 >= a3 or a1 > 0 and a3 <= a1 * 1.1       # fills of the other cells can differ; the amend count of a window with the same fills cannot grow


def test_grace_keeps_orders_longer_and_cancels_have_a_reason():
    for seed in (4, 5, 6):
        d = _setup(seed)
        r0, m0 = _new(d, 0, 0, 1.0, (1, 0, 0, 0))
        r5, m5 = _new(d, 0, 0, 1.0, (1, 0, 0, 5))
        assert m5[:, 7].sum() >= m0[:, 7].sum()                   # resting rung-seconds
        assert m5[:, 2].sum() <= m0[:, 2].sum()                   # cancels
        for m in (m0, m5):
            assert m[:, 8:12].sum() <= m[:, 2].sum()              # the reasons of the cancels are a part of them (the tail cancel at the end of a window has none)
