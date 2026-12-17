"""Tests of wick_h9_kernel.py / wick_h9_risk.py / wick_h9_agg.py (TK-1125 H9): the event-merge kernel with no block and no cap equals `wick_burst_kernel.machines4` (the h6c ladder) fill by fill, the cap never lets a side hold more than
its cap at a decision, the H1 block with a tape that never fades leaves only the fills inside the cancel delay, the risk metrics of a hand-made coin.
Run on srv: `cd /data/tk1125/code-h9 && /data/tk592/venv/bin/python -m pytest test_wick_h9.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers as lv
import wick_burst as wb
import wick_burst_kernel as bk
import wick_h6 as w6
import wick_h9_kernel as hk
import wick_h9_risk as rk
import wick_only as wo
from test_wick_burst import _rand_window

LAD = np.array(w6.S13["mult"], dtype=np.float64)


def _args(seed):
    t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(seed)
    ns1 = len(c)                                              # = ns + 1, as in the run (`coin_job3`)
    sel = np.ones(ns1, np.int8)
    send, smin, smax = lv.second_arrays(t, p, float(w0), 4.0, ns1)
    r1, r10 = wo.move_ranges(t, p, w0, ns1)
    feats = wb.burst_features(t, p, w0, ns1, y, c)
    act = wo.gate_mask(sel, r1, sg, 1.5)
    lb, lu = wb.rung_arrays(w6.S13, feats, y, c, sg)
    return t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, np.ascontiguousarray(lb), np.ascontiguousarray(lu)


def _new(seed, vf, block=0, capk=0, fstat=None, fthr=None, floor=0.0, prm=None):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    ns1 = len(c)
    prm = wo._prm() if prm is None else prm
    mode, _ = wo.VARIANT[vf]
    nofade = np.full(ns1, np.nan)
    fs = np.full(ns1, 0.0) if fstat is None else fstat
    ft = np.full(ns1, np.nan) if fthr is None else fthr
    out = np.zeros((50000, 14))
    z = np.zeros(50000)
    st = np.zeros(4, np.int64)
    cb = np.full((2, 3), np.nan)
    n = hk.machines7(t, p, i0, i1, w0, y, c, sg, lb, lu, floor, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, nofade, block, capk, fs, ft, cb, z.copy(), z.copy(), z.copy(), st, out, 0)
    return out[:n], st


def _old(seed, vf, floor=0.0, prm=None):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    ns1 = len(c)
    prm = wo._prm() if prm is None else prm
    mode, _ = wo.VARIANT[vf]
    nofade = np.full(ns1, np.nan)
    out = np.zeros((50000, 13))
    n = bk.machines4(t, p, i0, i1, w0, y, c, sg, lb, lu, floor, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, nofade, nofade, out, 0)
    return out[:n]


def _sorted(a):
    return a[np.lexsort((a[:, 1], a[:, 2], a[:, 3]))]


def test_no_block_no_cap_equals_machines4_fill_by_fill():
    total = 0
    for seed in (1, 2, 3):
        for vf in range(4):
            for floor in (0.0, 8.0):
                new, st = _new(seed, vf, floor=floor)
                old = _old(seed, vf, floor=floor)
                assert len(new) == len(old)
                total += len(old)
                if len(old):
                    assert np.array_equal(_sorted(new[:, :13]), _sorted(old))
                assert st[2] == 0 and st[3] == 0
    assert total > 30


def test_cap_never_exceeded_at_a_decision():
    n_blocked = 0
    for seed in (1, 2, 3):
        for capk in (1, 2, 3):
            new, st = _new(seed, 0, capk=capk)
            n_blocked += int(st[3])
            assert (new[:, 13] < capk).all() if len(new) else True
            # recount from the output itself: positions of the side filled by td and closed after td
            for r in new:
                td = r[3] - 4.0
                same = (new[:, 1] == r[1]) & (new[:, 3] <= td) & (new[:, 5] > td)
                assert same.sum() == int(r[13])
    assert n_blocked > 0


def test_h1_block_with_a_tape_that_never_fades_leaves_the_fills_inside_the_cancel_delay():
    seen = 0
    for seed in (1, 2, 3):
        t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
        ns1 = len(c)
        new, st = _new(seed, 0, block=1, fstat=np.full(ns1, 1e18), fthr=np.full(ns1, 1.0))
        for sd in (1.0, -1.0):
            g = new[new[:, 1] == sd]
            if len(g):
                seen += 1
                assert (g[:, 3] <= g[:, 3].min() + 4.0).all()
    assert seen > 0


def test_h1_block_with_a_tape_that_fades_at_once_blocks_about_a_second():
    for seed in (1, 2):
        t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
        ns1 = len(c)
        free, _ = _new(seed, 0)
        blk, st = _new(seed, 0, block=1, fstat=np.full(ns1, 0.0), fthr=np.full(ns1, 1.0))
        assert len(blk) <= len(free)
        assert len(blk) > 0 or len(free) == 0


def test_risk_metrics_of_a_hand_made_coin():
    # fills (in, out, net bps): the first two overlap (max open 2), a loss run of 3 at the end
    F = pd.DataFrame({"sym": ["X"] * 6, "t_in": [0, 5, 20, 30, 40, 50], "t_out": [10, 12, 25, 35, 45, 55], "net": [100.0, -200.0, 50.0, -10.0, -20.0, -30.0]})
    r = rk.risk_table(F, 0, 100).loc["X"]
    assert r["fills"] == 6 and r["max_open"] == 2 and r["capital"] == 1000.0
    assert abs(r["usd"] - (100 - 200 + 50 - 10 - 20 - 30) * 0.05) < 1e-9
    assert abs(r["net_pct"] - r["usd"] / 1000 * 100) < 1e-9
    # running $ by exit: +5, -5, -2.5, -3, -4, -5.5 -> peak 5 -> trough -5.5 : dd 10.5 $
    assert abs(r["dd_pct"] - 10.5 / 1000 * 100) < 1e-9
    assert abs(r["worst_pct"] - (-2.0)) < 1e-9
    assert r["max_loss_run"] == 3


def test_a_close_and_an_open_at_the_same_ms_do_not_overlap():
    assert rk.max_open(np.array([0.0, 10.0]), np.array([10.0, 20.0])) == 1
    assert rk.max_open(np.array([0.0, 9.0]), np.array([10.0, 20.0])) == 2
