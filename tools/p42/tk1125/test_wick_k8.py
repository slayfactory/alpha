"""Tests of wick_k8_kernel.py (TK-1125 K8 / K4 / switch): the exit with no take and no stop equals `wick_kernel.exit_trade3`, the event-merge kernel with the far rule equals `wick_burst_kernel.machines4` (the h6c ladder) fill by fill,
a hand-made tape for the take (how 7) and the stop (how 8), the switch's rule pick (only fills resolved at the decision time, rule 0 unless another rule wins strictly).
Run on srv: `cd /data/tk1125/code-k8 && /data/tk592/venv/bin/python -m pytest test_wick_k8.py`."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers as lv
import wick_burst as wb
import wick_burst_kernel as bk
import wick_h6 as w6
import wick_k8_kernel as kk
import wick_only as wo
from wick_kernel import exit_trade3
from test_wick_burst import _rand_window

LAD = np.array(w6.S13["mult"], dtype=np.float64)
RT = np.array([0.0, 1.0, 2.0, 0.0, 1.0, 2.0])
RS = np.array([0.0, 0.0, 0.0, 2.0, 2.0, 2.0])


def _args(seed):
    t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(seed)
    ns1 = len(c)
    sel = np.ones(ns1, np.int8)
    send, smin, smax = lv.second_arrays(t, p, float(w0), 4.0, ns1)
    r1, r10 = wo.move_ranges(t, p, w0, ns1)
    feats = wb.burst_features(t, p, w0, ns1, y, c)
    act = wo.gate_mask(sel, r1, sg, 1.5)
    lb, lu = wb.rung_arrays(w6.S13, feats, y, c, sg)
    return t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, np.ascontiguousarray(lb), np.ascontiguousarray(lu)


def _k8(seed, vf, rule=0, swmode=0, swn=20, nmin=10, floor=0.0, logs=None, guard=0, tick=0.01):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    ns1 = len(c)
    prm = wo._prm()
    mode, _ = wo.VARIANT[vf]
    out = np.zeros((50000, 18))
    lt, lnet, lst = logs if logs is not None else (np.zeros(5000), np.zeros((5000, len(RT))), np.zeros(2, np.int64))
    n = kk.machines8(t, p, i0, i1, w0, y, c, sg, lb, lu, floor, act, send, smin, smax, LAD, tick, mode, 1.0, vf, prm, RT, RS, rule, swmode, swn, nmin, guard, lt, lnet, lst, out, 0)
    return out[:n]


def _old(seed, vf, floor=0.0):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    ns1 = len(c)
    prm = wo._prm()
    mode, _ = wo.VARIANT[vf]
    nofade = np.full(ns1, np.nan)
    out = np.zeros((50000, 13))
    n = bk.machines4(t, p, i0, i1, w0, y, c, sg, lb, lu, floor, act, send, smin, smax, LAD, 0.01, mode, 1.0, vf, prm, nofade, nofade, out, 0)
    return out[:n]


def test_far_rule_equals_h6c_ladder():
    tot = 0
    for seed in range(6):
        for vf in (0, 1):
            a, b = _k8(seed, vf), _old(seed, vf)
            assert len(a) == len(b), (seed, vf)
            tot += len(a)
            if len(a):
                a = a[np.lexsort((a[:, 3], a[:, 2], a[:, 1]))]               # machines4 writes rung by rung, the event merge in time order: compare by (side, rung, t_in)
                b = b[np.lexsort((b[:, 3], b[:, 2], b[:, 1]))]
                assert np.array_equal(a[:, 3], b[:, 3])                      # t_in
                assert np.allclose(a[:, 8], b[:, 8], atol=1e-9)              # net
                assert np.array_equal(a[:, 5], b[:, 5])                      # t_out
    assert tot > 0


def test_exit_without_take_and_stop_equals_exit_trade3():
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(3)
    n = len(t)
    nofade = np.full(len(c), np.nan)
    prm = wo._prm()
    cnt = 0
    for ie in range(i0, min(i1, i0 + 400), 7):
        for sd in (1.0, -1.0):
            tgt = p[ie] + sd * 0.5
            a = exit_trade3(t, p, n, ie, p[ie], tgt, sd, 1.4, 0.01, 4.0, prm[1], 1, 1.0, p[ie], c, w0, 1, nofade, nofade)
            b = kk.exit_k8(t, p, n, ie, p[ie], tgt, sd, 1.4, 0.01, 4.0, prm[1], 1, 1.0, p[ie], c, w0, 1, 0.0, 0.0)
            assert b[6] >= 1
            assert a[0] == b[0] and a[2] == b[2] and abs(a[3] - b[3]) < 1e-9
            assert b[4] >= 0.0 >= b[5]
            cnt += 1
    assert cnt > 20


def _tape(prices, dt=10):
    t = np.arange(len(prices), dtype=np.int64) * dt + 1_000_000
    return t, np.array(prices, dtype=np.float64)


def test_take_fills_at_its_level_and_stop_cuts_loss():
    # buy at 100.00 at print 0; the centre (target) is far at 105; tick 0.01
    up = [100.0, 100.0, 100.2, 100.5, 101.0, 101.4, 102.0, 105.2, 105.3]
    t, p = _tape(up)
    gc = np.full(40, 105.0)
    w0 = int(t[0]) - 5000
    far = kk.exit_k8(t, p, len(t), 0, 100.0, 105.0, 1.0, 1.4, 0.01, 4.0, 1e12, 1, 1.0, 100.0, gc, w0, 1, 0.0, 0.0)
    assert far[2] == 0 and abs(far[1] - 105.0) < 1e-9
    tk = kk.exit_k8(t, p, len(t), 0, 100.0, 105.0, 1.0, 1.4, 0.01, 4.0, 1e12, 1, 1.0, 100.0, gc, w0, 1, 1.0, 0.0)   # take at 101.00
    assert tk[2] == 7 and abs(tk[1] - 101.0) < 1e-9
    assert abs(tk[3] - (1.0 / 100.0 * 1e4 - 2.8)) < 1e-6
    # a fall through the stop: the market order arrives 4 ms later = the next print 10 ms later
    dn = [100.0, 100.0, 99.9, 99.5, 99.0, 98.5, 98.0, 97.0]
    t, p = _tape(dn)
    st = kk.exit_k8(t, p, len(t), 0, 100.0, 105.0, 1.0, 1.4, 0.01, 4.0, 1e12, 1, 1.0, 100.0, gc, w0, 1, 0.0, 1.0)     # stop at 99.00
    assert st[2] == 8 and st[0] == 5                                                     # first print at 99.0 is idx 4; the next print after +4 ms = idx 5
    assert abs(st[1] - 98.5) < 1e-9
    assert st[5] < 0.0                                                                  # mae


def test_pick_rule_only_resolved_fills_and_strict_win():
    lt = np.array([10.0, 20.0, 30.0, 1000.0])
    lnet = np.array([[-5.0, 3.0, 0.0, 0.0, 0.0, 0.0], [-5.0, 3.0, 0.0, 0.0, 0.0, 0.0], [5.0, 3.0, 0.0, 0.0, 0.0, 0.0], [-100.0, 100.0, 0.0, 0.0, 0.0, 0.0]])
    assert kk.pick_rule(lt, lnet, 4, 25.0, 1, 20, 2) == 1          # fills 0, 1 resolved: far -10, take 1 V +6 -> rule 1
    assert kk.pick_rule(lt, lnet, 4, 25.0, 1, 20, 3) == 0          # only 2 resolved, nmin 3 -> far
    assert kk.pick_rule(lt, lnet, 4, 35.0, 1, 20, 2) == 1          # fills 0-2: far -5 vs take 1 V +9 -> rule 1; the 4th fill (resolved at 1000) is not used


def test_pick_rule_tie_keeps_far():
    lt = np.array([10.0, 20.0])
    lnet = np.zeros((2, 6))
    assert kk.pick_rule(lt, lnet, 2, 100.0, 1, 20, 2) == 0
    lnet2 = lnet.copy()
    lnet2[:, 4] = 1.0
    assert kk.pick_rule(lt, lnet2, 2, 100.0, 1, 20, 2) == 4
    # swmode 2: only the latest swn resolved fills count
    lt3 = np.array([1.0, 2.0, 3.0, 4.0])
    ln3 = np.zeros((4, 6))
    ln3[0, 0] = 100.0           # an old fill that far won
    ln3[1:, 1] = 5.0            # the latest three: take 1 V wins
    assert kk.pick_rule(lt3, ln3, 4, 10.0, 1, 3, 2) == 0           # all four: far +100 vs take +15
    assert kk.pick_rule(lt3, ln3, 4, 10.0, 2, 3, 2) == 1           # the latest three only: take
    assert kk.pick_rule(lt3, ln3, 4, 2.5, 2, 3, 2) == 0            # at td = 2.5 only two resolved: far +100 > take +5


def test_switch_runs_and_logs():
    logs = (np.zeros(5000), np.zeros((5000, len(RT))), np.zeros(2, np.int64))
    a = _k8(2, 0, swmode=1, nmin=3, logs=logs)
    b = _k8(2, 0, rule=0)
    assert len(a) > 0 and len(b) > 0
    assert int(logs[2][0]) == len(a) and logs[2][1] == 0
    assert (a[:, 13] >= 0).all() and (a[:, 13] < len(RT)).all()
    assert (a[:, 16] >= a[:, 5]).all()                              # t_res = the last rule resolved >= the chosen exit


def test_take_and_stop_rearm_on_the_next_grid_second():
    """A rung freed by a take (how 7), a stop (how 8) or a taker exit at arrival (how 1) under a take / stop rule fills again no earlier than the next decision second: the grid second of the next entry (t_in - lat - w0) // 1000 > that of the exit."""
    t_, p_, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(2)
    seen = 0
    for rule in (1, 3, 4, 5):
        a = _k8(2, 0, rule=rule)
        for sd in (1.0, -1.0):
            for rg in range(len(LAD)):
                x = a[(a[:, 1] == sd) & (a[:, 2] == rg)]
                x = x[np.argsort(x[:, 3])]
                for k in range(len(x) - 1):
                    if x[k, 7] in (7.0, 8.0, 1.0):
                        seen += 1
                        assert int((x[k + 1, 3] - 4.0 - w0) // 1000) > int((x[k, 5] - 4.0 - w0) // 1000)
    assert seen > 0


def _dup_groups(a, w0):
    """Groups of fills of one side with the same entry price in the same grid second of the decision (the doubled / tripled fills of the owner: different rungs)."""
    seen = {}
    for row in a:
        key = (row[1], round(float(row[4]), 9), int((row[3] - 4.0 - w0) // 1000))
        seen.setdefault(key, set()).add(int(row[2]))                  # DIFFERENT rungs on one price (the same rung re-filled after an exit is the other problem, not this guard)
    return sum(1 for v in seen.values() if len(v) > 1)


def test_guard_one_order_per_price():
    """guard = 0 leaves rungs that land on one tick (a limit entry, vf 0) or fire on one print (a reaction entry, vf 2) as several fills at one price in one second; guard = 1 leaves none (fewer fills overall)."""
    for vf in (0, 2):
        d0 = d1 = n0 = n1 = 0
        for seed in range(6):
            for tick in (0.05, 0.2):
                w0 = _args(seed)[2]
                a0 = _k8(seed, vf, tick=tick)
                a1 = _k8(seed, vf, guard=1, tick=tick)
                d0 += _dup_groups(a0, w0)
                d1 += _dup_groups(a1, w0)
                n0 += len(a0)
                n1 += len(a1)
        assert d0 > 0
        assert d1 == 0
        assert n1 < n0
