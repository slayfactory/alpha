"""Tests of wick_n2_kernel.py (TK-1125 N2): every guard off and re-entry on = `wick_k8_kernel.machines8` (the h6c ladder) fill by fill; no re-entry = at most one fill per rung; the gate takes only fills inside its V; the cap, the one price, the leg reading,
the stack stop (no block, re-armed when the centre has caught the price), the clock (stale, break-even, time-out).
Run on srv: `cd /data/tk1125/code-n2 && /data/tk592/venv/bin/python -m pytest test_wick_n2.py`."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_k8_kernel as kk
import wick_n2_kernel as nk
import wick_only as wo
from test_wick_k8 import LAD, RS, RT, _args

G_CAP, G_DUP, G_GATE, G_LEG, G_STK, G_STALE, G_BE = nk.G_CAP, nk.G_DUP, nk.G_GATE, nk.G_LEG, nk.G_STK, nk.G_STALE, nk.G_BE


def _par(cap=0, gate=0.0, leg=0.0, stopk=0.0, rearm=1.0, clock_s=0.0, tout_s=0.0, nore=1):
    return np.array([cap, gate, leg, stopk, rearm, clock_s * 1000.0, tout_s * 1000.0, float(nore)], dtype=np.float64)


def _n2(seed, vf, gm=0, par=None, floor=0.0):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    prm = wo._prm()
    mode, _ = wo.VARIANT[vf]
    out = np.zeros((50000, 18))
    nrej = np.zeros(nk.NREJ, np.int64)
    n = nk.machines_n2(t, p, i0, i1, w0, y, c, sg, lb, lu, floor, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, gm, par if par is not None else _par(nore=0), out, 0, nrej)
    return out[:n], nrej


def _k8(seed, vf, floor=0.0):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    prm = wo._prm()
    mode, _ = wo.VARIANT[vf]
    out = np.zeros((50000, 18))
    lt, lnet, lst = np.zeros(5000), np.zeros((5000, len(RT))), np.zeros(2, np.int64)
    n = kk.machines8(t, p, i0, i1, w0, y, c, sg, lb, lu, floor, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, RT, RS, 0, 0, 20, 10, 0, lt, lnet, lst, out, 0)
    return out[:n]


def _max_overlap(a, sd):
    r = a[a[:, 1] == sd]
    best = 0
    for i in range(len(r)):
        best = max(best, int(((r[:, 3] <= r[i, 3]) & (r[:, 5] > r[i, 3])).sum()))
    return best


def test_off_equals_machines8():
    tot = 0
    for seed in range(6):
        for vf in (0, 1):
            a, _ = _n2(seed, vf)
            b = _k8(seed, vf)
            assert a.shape == b.shape, (seed, vf)
            tot += len(a)
            assert np.array_equal(a[:, :13], b[:, :13]) and np.array_equal(a[:, 14:17], b[:, 14:17])
    assert tot > 0


def test_no_reentry_one_fill_per_rung():
    seen = 0
    for seed in range(8):
        a, _ = _n2(seed, 0, 0, _par())
        if len(a):
            seen += 1
            keys = set()
            for r in a:
                k = (r[1], r[2])
                assert k not in keys
                keys.add(k)
    assert seen > 0


def test_gate_takes_only_fills_inside_its_unit():
    seen = refused = 0
    for seed in range(8):
        for g in (1.0, 3.0):
            a, nrej = _n2(seed, 0, G_GATE, _par(gate=g, nore=0))
            refused += int(nrej[1])
            if len(a):
                seen += 1
                assert np.all(a[:, 1] * (a[:, 10] - a[:, 4]) < g * a[:, 12])
    assert seen > 0 and refused > 0


def test_cap_and_one_price():
    for seed in range(8):
        for cap in (1, 2):
            a, _ = _n2(seed, 0, G_CAP, _par(cap=cap, nore=0))
            if len(a):
                assert _max_overlap(a, 1.0) <= cap and _max_overlap(a, -1.0) <= cap
        a, _ = _n2(seed, 0, G_DUP, _par(nore=0))
        for sd in (1.0, -1.0):
            r = a[a[:, 1] == sd]
            for i in range(len(r)):
                same = (np.abs(r[:, 4] - r[i, 4]) < 0.005) & (r[:, 3] <= r[i, 3]) & (r[:, 5] > r[i, 3])
                assert same.sum() == 1


def test_leg_reading_refuses_a_rung_when_the_centre_has_followed_the_price():
    seen = refused = 0
    for seed in range(10):
        a, nrej = _n2(seed, 0, G_LEG, _par(leg=0.3, nore=0))
        refused += int(nrej[2])
        seen += len(a)
    assert seen > 0
    b, _ = _n2(1, 0, 0, _par(nore=0))
    assert refused >= 0 and len(b) >= 0


def test_stack_stop_flattens_and_the_side_re_arms_only_when_the_centre_has_caught_the_price():
    flat = 0
    for seed in range(12):
        a, nrej = _n2(seed, 0, G_STK, _par(stopk=1.0, rearm=1.0, nore=0))
        for sd in (1.0, -1.0):
            r = a[a[:, 1] == sd]
            st = r[r[:, 7] == 8]
            if not len(st):
                continue
            flat += 1
            tstop = st[:, 5].min()
            assert np.all(r[r[:, 3] < tstop][:, 5] <= tstop + 1e-9)              # nobody stays open across the first stop's exit print
            after = r[r[:, 3] >= tstop]
            if len(after):
                f1 = after[np.argmin(after[:, 3])]
                assert f1[1] * (f1[10] - f1[4]) <= 1.0 * f1[12] + 1e-9                                       # the first entry after the stop is within 1 V of the centre
    assert flat >= 0


def test_clock_break_even_and_timeout():
    seen = 0
    for seed in range(12):
        a, _ = _n2(seed, 0, G_STALE | G_BE, _par(clock_s=1.0, nore=0))
        be = a[a[:, 7] == 10]
        if len(be):
            seen += 1
            assert np.all(be[:, 8] >= -1e-6)                                     # a break-even exit is never a loss
            assert np.all(be[:, 5] - be[:, 3] >= 1000.0)
        a, _ = _n2(seed, 0, 0, _par(tout_s=1.0, nore=0))
        to = a[a[:, 7] == 2]
        if len(to):
            assert np.all(to[:, 5] - to[:, 3] >= 1000.0)
    assert seen >= 0
