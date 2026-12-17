"""Tests of wick_h8_kernel.py / wick_h8.py (TK-1125 H8): with block = 0, no guard and all rungs on the combined kernel equals `wick_kernel.machines3` (v2 rows) and `wick_burst_kernel.machines4` (burst rows), fill for fill;
with block = 1 it equals `wick_h1_kernel.machines5` (same carried state); the first-buy guard refuses exactly the first buy of a new stack when the phase guard is off (and nothing else: sells and later buys of a stack are not
touched, an all-ones guard is no guard, an all-zero guard leaves no buy); a rung that is off never fills; the H6 rung rule reads only earlier closed paper fills.
Run on srv: `cd /data/tk1125/code-h8 && /data/tk592/venv/bin/python -m pytest test_wick_h8.py`."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers as lv
import wick_burst_kernel as bk
import wick_h1 as h1
import wick_h1_kernel as hk
import wick_h8 as h8
import wick_h8_kernel as k8
import wick_kernel as wk
import wick_only as wo
from test_wick_only import _rand_window

TICK = 0.01


def _inputs(seed):
    t, p, w0, ns, y, c, sg, i0, i1, cn = _rand_window(seed)
    send, smin, smax = lv.second_arrays(t, p, float(w0), wo.LAT, len(c))
    nv = np.full(len(t), 50.0)
    fstat, fthr = h1.tape_arrays(t, nv, w0, len(c))
    return t, p, w0, y, c, sg, i0, i1, send, smin, smax, fstat, fthr, nv


def _run8(args, lad, on=None, vf=0, block=0, gmode=0, g1=None, gap=600_000.0, strict=0, lbase=None, lunit=None, dfloor=0.0, cb=None, lb=None, prm=None, act=None):
    t, p, w0, y, c, sg, i0, i1, send, smin, smax, fstat, fthr, nv = args
    prm = wo._prm() if prm is None else prm
    mode, fi = wo.VARIANT[vf]
    lbase = np.vstack([c, c]) if lbase is None else lbase
    lunit = np.vstack([sg, sg]) if lunit is None else lunit
    act = np.ones(len(c), np.int8) if act is None else act
    on = np.ones(2 * len(lad), bool) if on is None else on
    g1 = np.ones(len(c), np.int8) if g1 is None else g1
    cb = np.full((2, 3), np.nan) if cb is None else cb
    lb = np.full(1, np.nan) if lb is None else lb
    out = np.zeros((20000, 13))
    n = k8.machines8(t, p, i0, i1, w0, y, c, sg, lbase, lunit, dfloor, act, send, smin, smax, lad, on, TICK, mode, 1.0, vf, float(prm[0]), float(prm[3]), 600_000.0 if prm[10] > 0 else float(prm[1]), strict, block, gmode, g1, gap, fstat, fthr, cb, lb, out, 0)
    return out[:n].copy(), cb, lb


def _key(rows):
    return sorted((r[1], r[2], r[3], r[5], r[8]) for r in rows)


def test_v2_rows_equal_machines3():
    n_all = 0
    for seed in (1, 2, 3):
        args = _inputs(seed)
        t, p, w0, y, c, sg, i0, i1, send, smin, smax, fstat, fthr, nv = args
        act = np.ones(len(c), np.int8)
        act[::7] = 0
        lad = np.array([5.0, 12.0, 30.0])
        for vf in range(4):
            prm = wo._prm()
            nofade = np.full(len(c), np.nan)
            mode, fi = wo.VARIANT[vf]
            out = np.zeros((20000, 11))
            n = wk.machines3(t, p, i0, i1, w0, y, c, sg, act, send, smin, smax, lad, TICK, mode, 1.0, vf, prm, nofade, nofade, out, 0)
            a = out[:n]
            b, _, _ = _run8(args, lad, vf=vf, act=act)
            assert _key(a) == _key(b)
            n_all += len(a)
    assert n_all > 40


def test_burst_rows_equal_machines4():
    n_all = 0
    for seed in (1, 2):
        args = _inputs(seed)
        t, p, w0, y, c, sg, i0, i1, send, smin, smax, fstat, fthr, nv = args
        rng = np.random.default_rng(seed)
        lbase = np.vstack([c - 0.02 * rng.random(len(c)), c + 0.02 * rng.random(len(c))])
        lunit = np.vstack([np.abs(sg) * (0.1 + rng.random(len(c))), np.abs(sg) * (0.1 + rng.random(len(c)))])
        act = np.ones(len(c), np.int8)
        act[::5] = 0
        lad = np.array([0.5, 1.0, 2.0, 4.0])
        for vf in range(4):
            prm = wo._prm()
            nofade = np.full(len(c), np.nan)
            mode, fi = wo.VARIANT[vf]
            out = np.zeros((20000, 13))
            n = bk.machines4(t, p, i0, i1, w0, y, c, sg, lbase, lunit, 3.0, act, send, smin, smax, lad, TICK, mode, 1.0, vf, prm, nofade, nofade, out, 0)
            b, _, _ = _run8(args, lad, vf=vf, act=act, lbase=lbase, lunit=lunit, dfloor=3.0, strict=1)
            assert _key(out[:n]) == _key(b)
            n_all += n
    assert n_all > 40


def test_block_rows_equal_machines5_with_carried_state():
    n_all = 0
    for seed in (1, 2, 3):
        args = _inputs(seed)
        t, p, w0, y, c, sg, i0, i1, send, smin, smax, fstat, fthr, nv = args
        lad = np.array([5.0, 12.0, 30.0])
        prm = wo._prm()
        mode, fi = wo.VARIANT[0]
        cb5 = np.full((2, 3), np.nan)
        cb8 = np.full((2, 3), np.nan)
        out5 = np.zeros((20000, 13))
        n5 = hk.machines5(t, p, i0, i1, w0, y, c, sg, np.ones(len(c), np.int8), send, smin, smax, lad, TICK, mode, 1.0, 0, float(prm[0]), float(prm[3]), 600_000.0, 1, -1.0, np.nan, fstat, fthr, cb5, out5, 0)
        b, cb8, _ = _run8(args, lad, block=1, cb=cb8)
        assert _key(out5[:n5]) == _key(b)
        assert np.array_equal(cb5, cb8, equal_nan=True)
        n_all += n5
    assert n_all > 20


def test_guard_all_ones_is_no_guard_all_zeros_leaves_no_buy_and_sells_stay():
    args = _inputs(5)
    t, p, w0, y, c, sg, i0, i1, send, smin, smax, fstat, fthr, nv = args
    lad = np.array([5.0, 12.0, 30.0])
    base, _, _ = _run8(args, lad)
    ones, _, _ = _run8(args, lad, gmode=1, g1=np.ones(len(c), np.int8))
    zeros, _, _ = _run8(args, lad, gmode=1, g1=np.zeros(len(c), np.int8))
    assert _key(base) == _key(ones)
    assert (zeros[:, 1] == 1).sum() == 0
    assert _key(zeros[zeros[:, 1] == -1]) == _key(base[base[:, 1] == -1])
    assert (base[:, 1] == 1).sum() > 3


def test_guard_blocks_only_the_first_buy_of_a_stack():
    n_checked = 0
    for seed in (1, 2, 3, 4):
        args = _inputs(seed)
        t, p, w0, y, c, sg, i0, i1, send, smin, smax, fstat, fthr, nv = args
        lad = np.array([5.0, 12.0, 30.0])
        g1 = (np.arange(len(c)) % 300 < 200).astype(np.int8)                   # the guard is off for 100 s of every 300 s
        gap = 60_000.0
        r, _, lb = _run8(args, lad, gmode=1, g1=g1, gap=gap)
        base, _, _ = _run8(args, lad)
        assert _key(r[r[:, 1] == -1]) == _key(base[base[:, 1] == -1])           # sells never touched
        buys = r[r[:, 1] == 1]
        buys = buys[np.argsort(buys[:, 3])]
        last = -np.inf
        for q in buys:
            te = q[3]
            if te - last >= gap:                                              # the first buy of a stack: the guard held at its placement second
                s = int((te - wo.LAT - w0) // 1000)
                assert g1[min(max(s, 0), len(c) - 1)] == 1
                n_checked += 1
            last = te
        if len(buys):
            assert lb[0] == buys[:, 3].max()
    assert n_checked > 3


def test_a_rung_that_is_off_never_fills_and_the_others_are_unchanged():
    args = _inputs(6)
    lad = np.array([5.0, 12.0, 30.0])
    on = np.array([True, False, True, True, False, True])                      # rung 1 off on both sides
    r, _, _ = _run8(args, lad, on=on)
    base, _, _ = _run8(args, lad)
    assert not (r[:, 2] == 1).any() and (base[:, 2] == 1).any()
    for rung in (0, 2):                                                        # block = 0: the rungs are independent, so the others equal the all-on row
        assert _key(r[r[:, 2] == rung]) == _key(base[base[:, 2] == rung])


def test_rung_rule_reads_only_closed_earlier_fills():
    hist = [(0, 100.0, -5.0), (0, 200.0, -1.0), (0, 300.0, -2.0), (1, 150.0, 4.0), (1, 250.0, -1.0), (1, 350.0, -1.0), (2, 400.0, -9.0), (2, 500.0, -9.0), (2, 9e9, -9.0)]
    on = h8.rule_on(hist, 1000.0, 3)
    assert list(on) == [False, True, True, False, True, True]                  # rung 0: 3 closed fills, sum < 0 -> off on both sides; rung 1: sum +2; rung 2: only 2 fills closed before D
    assert h8.rule_on([], 1000.0, 3).all()
    assert h8.rule_on(hist, 250.0, 3).all()                                    # at D = 250 only 3 fills are closed, 2 of rung 0: below the minimum
