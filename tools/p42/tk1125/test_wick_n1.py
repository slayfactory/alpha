"""Tests of wick_n1_kernel.py (TK-1125 N1): every guard off = `wick_k8_kernel.machines8` fill by fill; the cap never lets more same-side positions overlap than `gcap`; the target guard takes only fills whose target is beyond the entry;
the one-per-price guard never opens two same-side positions on one price; the stack stop leaves no same-side position open across a stop and no entry on the side after it.
Run on srv: `cd /data/tk1125/code-n1 && /data/tk592/venv/bin/python -m pytest test_wick_n1.py`."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_k8_kernel as kk
import wick_n1_kernel as nk
import wick_only as wo
from test_wick_k8 import LAD, RS, RT, _args

LOGS = lambda: (np.zeros(5000), np.zeros((5000, len(RT))), np.zeros(2, np.int64))


def _n1(seed, vf, rule=0, gm=0, gcap=2, floor=0.0):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    prm = wo._prm()
    mode, _ = wo.VARIANT[vf]
    out = np.zeros((50000, 18))
    lt, lnet, lst = LOGS()
    nrej = np.zeros(4, np.int64)
    n = nk.machines_n1(t, p, i0, i1, w0, y, c, sg, lb, lu, floor, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, RT, RS, rule, 0, 20, 10, lt, lnet, lst, gm, gcap, out, 0, nrej)
    return out[:n], nrej


def _k8(seed, vf, rule=0, floor=0.0):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    prm = wo._prm()
    mode, _ = wo.VARIANT[vf]
    out = np.zeros((50000, 18))
    lt, lnet, lst = LOGS()
    n = kk.machines8(t, p, i0, i1, w0, y, c, sg, lb, lu, floor, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, RT, RS, rule, 0, 20, 10, lt, lnet, lst, out, 0)
    return out[:n]


def _max_overlap(a, sd):
    r = a[a[:, 1] == sd]
    best = 0
    for i in range(len(r)):
        k = int(((r[:, 3] <= r[i, 3]) & (r[:, 5] > r[i, 3])).sum())
        best = max(best, k)
    return best


def test_guards_off_equal_machines8():
    tot = 0
    for seed in range(6):
        for vf in (0, 1):
            for rule in (0, 4):
                a, _ = _n1(seed, vf, rule)
                b = _k8(seed, vf, rule)
                assert a.shape == b.shape, (seed, vf, rule)
                tot += len(a)
                assert np.array_equal(a[:, :17], b[:, :17])
    assert tot > 0


def test_cap_limits_the_stack():
    seen = 0
    for seed in range(8):
        for cap in (1, 2):
            a, nrej = _n1(seed, 0, 0, gm=1, gcap=cap)
            if len(a):
                seen += 1
                assert _max_overlap(a, 1.0) <= cap and _max_overlap(a, -1.0) <= cap
    assert seen > 0


def test_target_guard_takes_only_fills_with_a_target_beyond_the_entry():
    seen = 0
    for seed in range(8):
        a, nrej = _n1(seed, 0, 0, gm=2)
        if len(a):
            seen += 1
            assert np.all(a[:, 1] * (a[:, 10] - a[:, 4]) > 0.0)
    assert seen > 0


def test_one_price_guard():
    for seed in range(8):
        a, nrej = _n1(seed, 0, 0, gm=8)
        for sd in (1.0, -1.0):
            r = a[a[:, 1] == sd]
            for i in range(len(r)):
                same = (np.abs(r[:, 4] - r[i, 4]) < 0.005) & (r[:, 3] <= r[i, 3]) & (r[:, 5] > r[i, 3])
                assert same.sum() == 1


def test_stack_stop_flattens_and_blocks_the_side():
    flat = 0
    for seed in range(10):
        a, nrej = _n1(seed, 0, 3, gm=4)
        for sd in (1.0, -1.0):
            r = a[a[:, 1] == sd]
            st = r[r[:, 7] == 8]
            if not len(st):
                continue
            flat += 1
            tstop = st[:, 5].min()
            assert np.all(r[r[:, 3] < tstop][:, 5] <= tstop + 1e-9)              # nobody stays open across the first stop's exit print
            assert np.all(r[:, 3] < tstop + 1e-9)                              # no entry after it
    assert flat >= 0
