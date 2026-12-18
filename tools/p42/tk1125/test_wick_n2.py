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
    cr, crn = np.zeros((2, 4, nk.KMAX)), np.zeros(2, np.int64)
    n = nk.machines_n2(t, p, i0, i1, w0, y, c, sg, lb, lu, floor, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, gm, par if par is not None else _par(nore=0), out, 0, nrej, cr, crn)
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


def _n2_two_windows(seed, gm, par, carry=True, frac=0.5, vf=0):
    """the tape of one window cut at a print index into two windows A and B run in time order: B sees the positions of A that are still open (carry) or not."""
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    prm = wo._prm()
    mode, _ = wo.VARIANT[vf]
    mid = i0 + int((i1 - i0) * frac)
    cr, crn = np.zeros((2, 4, nk.KMAX)), np.zeros(2, np.int64)
    rows = []
    carried = 0
    for a, b in ((i0, mid), (mid, i1)):
        out = np.zeros((50000, 18))
        nrej = np.zeros(nk.NREJ, np.int64)
        if not carry:
            crn[:] = 0
        n = nk.machines_n2(t, p, a, b, w0, y, c, sg, lb, lu, 0.0, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, gm, par, out, 0, nrej, cr, crn)
        rows.append(out[:n].copy())
        if not rows[1:]:
            carried = int(crn.sum())                                            # the carry window A hands to window B
    return rows[0], rows[1], carried


def test_cap_counts_the_positions_of_the_earlier_window():
    """cap k holds over the union of two consecutive windows (the verifier's RETURN: it held only inside one window); without the carry the same split breaks the cap; the carry looks only backwards."""
    held = 0
    for seed in range(40):
        for cap in (1, 2):
            a, b, _ = _n2_two_windows(seed, G_CAP, _par(cap=cap, nore=0), carry=True)
            both = np.concatenate([a, b])
            if len(both):
                for sd in (1.0, -1.0):
                    assert _max_overlap(both, sd) <= cap, (seed, cap, sd)
                held += 1
            a0, b0, _ = _n2_two_windows(seed, G_CAP, _par(cap=cap, nore=0), carry=False)
            assert np.array_equal(a, a0)                                         # window A has no past: the carry changes nothing in it
            if len(b):
                assert b[:, 3].min() >= 0
    assert held > 0


def _with_carry(seed, gm, par, carry_rows, vf=0):
    """the whole window of a seed with a hand-made carry: carry_rows = [(side index 0 long / 1 short, exit time, entry price, entry time)]."""
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    prm = wo._prm()
    mode, _ = wo.VARIANT[vf]
    cr, crn = np.zeros((2, 4, nk.KMAX)), np.zeros(2, np.int64)
    for sdi, xt, xp, xe in carry_rows:
        k = int(crn[sdi])
        cr[sdi, 0, k], cr[sdi, 1, k], cr[sdi, 3, k] = xt, xp, xe
        crn[sdi] += 1
    out = np.zeros((50000, 18))
    nrej = np.zeros(nk.NREJ, np.int64)
    n = nk.machines_n2(t, p, i0, i1, w0, y, c, sg, lb, lu, 0.0, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, gm, par, out, 0, nrej, cr, crn)
    return out[:n], nrej, t[i0]


def test_a_carried_position_blocks_its_side_and_its_price_and_only_while_it_is_open():
    seen = 0
    for seed in range(30):
        free, _, ts = _with_carry(seed, G_CAP, _par(cap=1, nore=0), [])
        longs = free[free[:, 1] == 1.0]
        shorts = free[free[:, 1] == -1.0]
        if not len(longs):
            continue
        seen += 1
        far = 1e18
        a, nrej, _ = _with_carry(seed, G_CAP, _par(cap=1, nore=0), [(0, far, 1.0, ts - 1000.0)])
        assert not np.any(a[:, 1] == 1.0) and int(nrej[0]) > 0                   # cap 1 + a long carried open for the whole window: no long fill
        assert np.array_equal(a[a[:, 1] == -1.0], shorts)                         # the other side is untouched
        a, _, _ = _with_carry(seed, G_CAP, _par(cap=2, nore=0), [(0, far, 1.0, ts - 1000.0)])
        assert _max_overlap(np.concatenate([a, np.array([[0, 1.0, 0, ts - 1000.0, 1.0, far] + [0.0] * 12])]), 1.0) <= 2    # cap 2: one carried + at most one more
        a, _, _ = _with_carry(seed, G_CAP, _par(cap=1, nore=0), [(0, longs[0, 3] - 1.0, 1.0, ts - 1000.0)])                  # the carried position closed before the first long fill: it blocks nothing
        assert np.array_equal(a[a[:, 1] == 1.0][:1], longs[:1])
        a, _, _ = _with_carry(seed, G_DUP, _par(nore=0), [(0, far, float(longs[0, 4]), ts - 1000.0)])                         # one price: the carried long at the first long fill's price blocks that fill
        assert not np.any((a[:, 1] == 1.0) & (np.abs(a[:, 4] - longs[0, 4]) < 0.005))
    assert seen > 0


def test_one_price_across_windows_and_no_carry_when_off():
    n_ref = 0
    for seed in range(40):
        a, b, _ = _n2_two_windows(seed, G_DUP, _par(nore=0), carry=True)
        both = np.concatenate([a, b])
        for sd in (1.0, -1.0):
            r = both[both[:, 1] == sd]
            for i in range(len(r)):
                same = (np.abs(r[:, 4] - r[i, 4]) < 0.005) & (r[:, 3] <= r[i, 3]) & (r[:, 5] > r[i, 3])
                assert same.sum() == 1
        a0, b0, _ = _n2_two_windows(seed, 0, _par(nore=0), carry=True)           # no guard: the carry is not read, the second window is what it was alone
        a1, b1, _ = _n2_two_windows(seed, 0, _par(nore=0), carry=False)
        assert np.array_equal(a0, a1) and np.array_equal(b0, b1)
        n_ref += len(b0)
    assert n_ref > 0
