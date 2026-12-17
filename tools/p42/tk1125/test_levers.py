"""Tests of levers.py: the parametrised kernel equals coin_fit.machines at the base setting, every lever on hand-computed tapes, the gate masks, the armed windows, the watchlist rank."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
from test_coin_fit import make_tape, random_tape, DIP

IDX = {"lat": 0, "timeout": 1, "cancel": 2, "turn": 3, "trig": 4, "thr": 5, "lag": 6, "live": 7, "stopk": 8, "sideoff": 9, "new": 10, "stopw": 11, "coinq": 12}


def prm(**kw):
    p = list(lv.BASE_P)
    for k, v in kw.items():
        p[IDX[k]] = v
    return np.array(p, dtype=np.float64)


def run2(t, p, ladder, mode, f, nv=None, fixed=0.0, act=None, soff=None, tf=0, **kw):
    w0 = 0
    ns = 3650
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    i0 = int(np.searchsorted(t, 3_000_000))
    i1 = int(np.searchsorted(t, 3_650_000, side="right"))
    nv = np.ones(len(t)) if nv is None else nv
    cn = np.concatenate([[0.0], np.cumsum(nv)])
    out = np.zeros((1000, 11))
    a = np.ones(ns + 1, np.int8) if act is None else act
    so = np.zeros(ns + 1, np.int8) if soff is None else soff
    pr = prm(**kw)
    send, smin, smax = lv.second_arrays(t, p, float(w0), float(pr[0]), len(c))
    n = lv.machines2(t, p, cn, i0, i1, w0, y, c, sg, a, so, send, smin, smax, np.array(ladder), 0.01, mode, f, fixed, tf, 0, pr, out, 0)
    return out[:n]


def test_kernel_equals_the_old_one_at_the_base_setting():
    for seed in range(4):
        t, p = random_tape(seed)
        w0 = int(t[0] // 1000) * 1000
        ns = int((t[-1] - w0) // 1000) - 700
        y, c, sg = cf.grid_filter(t, p, w0, ns)
        i0 = int(np.searchsorted(t, w0 + 1_000_000))
        i1 = int(np.searchsorted(t, w0 + ns * 1000 - 100_000))
        ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
        cn = np.concatenate([[0.0], np.cumsum(np.ones(len(t)))])
        act = np.ones(len(c), np.int8)
        soff = lv.run_flags(y, c, sg, lv.RUN_SECONDS)
        for mode in (0, 1):
            for f in (1.0, 0.5):
                for tf in ((0, 1) if mode == 0 else (0,)):
                    o1 = np.zeros((20000, 11))
                    n1 = cf.machines(t, p, i0, i1, w0, y, c, sg, ladder, 0.01, mode, f, tf, 0, o1, 0)
                    o2 = np.zeros((20000, 11))
                    send, smin, smax = lv.second_arrays(t, p, float(w0), 4.0, len(c))
                    n2 = lv.machines2(t, p, cn, i0, i1, w0, y, c, sg, act, soff, send, smin, smax, ladder, 0.01, mode, f, 0.0, tf, 0, prm(), o2, 0)
                    assert n1 == n2 and n1 > 0, (seed, mode, f, tf, n1, n2)
                    assert np.array_equal(o1[:n1], o2[:n2]), (seed, mode, f, tf)


def test_gate_off_places_no_order_and_off_then_on_works():
    t, p = make_tape(DIP)
    assert len(run2(t, p, [100.0], 0, 1.0)) == 1
    assert len(run2(t, p, [100.0], 0, 1.0, act=np.zeros(3651, np.int8))) == 0
    on_late = np.zeros(3651, np.int8)
    on_late[3601:] = 1                                                           # armed only after the wick (second 3 601): the fill at 3 600.000 is missed
    assert len(run2(t, p, [100.0], 0, 1.0, act=on_late)) == 0
    on_early = np.zeros(3651, np.int8)
    on_early[3500:3601] = 1
    assert len(run2(t, p, [100.0], 0, 1.0, act=on_early)) == 1


def test_far_side_off_flags_and_effect():
    y = np.full(40, 100.0)
    c = np.full(40, 100.0)
    sg = np.full(40, 1.0)
    y[5:20] = 90.0                                                               # 15 s below the centre by 10 sigma (> the clip 4)
    so = lv.run_flags(y, c, sg, 10)
    assert so[:14].sum() == 0 and (so[14:20] == 1).all() and so[20] == 0         # off from the 10th second of the run (index 14), buys off
    y2 = np.full(40, 100.0)
    y2[5:20] = 110.0
    assert (lv.run_flags(y2, c, sg, 10)[14:20] == -1).all()                      # an up-run: sells off
    t, p = make_tape(DIP)
    off_buys = np.zeros(3651, np.int8)
    off_buys[3000:] = 1
    assert len(run2(t, p, [100.0], 0, 1.0, soff=off_buys, sideoff=1.0)) == 0     # the lever on: the buy rung is off
    assert len(run2(t, p, [100.0], 0, 1.0, soff=off_buys)) == 1                  # the lever off: the flags are ignored


def test_exit_fixed_bps_and_the_timeout():
    t, p = make_tape(DIP)
    tr = run2(t, p, [100.0], 0, 1.0, fixed=100.0)                                # the buy fills at 98.00; the target 98.00 x 1.01 = 98.98, reached by the print 99.50 at +600 ms
    assert len(tr) == 1 and tr[0][7] == 0 and abs(tr[0][6] - 98.98) < 1e-9 and tr[0][5] == 3_600_600
    assert abs(tr[0][8] - ((98.98 / 98.0 - 1) * 1e4 - 2.8)) < 1e-6
    t, p = make_tape([(3_600_000, 97.0)] + [(3_600_000 + 1000 * k, 97.5) for k in range(1, 700)])
    tr = run2(t, p, [100.0], 0, 1.0, timeout=30_000.0)
    b = [x for x in tr if x[1] == 1]
    assert len(b) == 1 and b[0][7] == 2 and 30_000 < b[0][5] - b[0][3] <= 31_000


def test_latency_two_ms_arms_the_exit_earlier():
    t, p = make_tape([(3_600_000, 97.0), (3_600_003, 100.5), (3_600_010, 100.5)])
    a = run2(t, p, [100.0], 0, 1.0)                                               # lat 4: armed at +4 ms, the last print before it (+3 ms) is already through the target -> taker at the arming instant
    b = run2(t, p, [100.0], 0, 1.0, lat=2.0)                                      # lat 2: armed at +2 ms, the print at +3 ms fills the maker exit
    assert a[0][7] == 1 and b[0][7] == 0


def test_cancel_and_exit_on_a_break_and_not_on_a_bounce():
    brk = [(3_600_000, 97.0), (3_600_100, 96.8), (3_600_300, 96.5), (3_601_000, 96.4)] + [(3_601_000 + 1000 * k, 96.4) for k in range(1, 20)]
    t, p = make_tape(brk)
    base = sorted([x for x in run2(t, p, [100.0], 0, 1.0) if x[1] == 1], key=lambda x: x[3])
    cut = sorted([x for x in run2(t, p, [100.0], 0, 1.0, cancel=200.0) if x[1] == 1], key=lambda x: x[3])
    b = cut[0]                                                                    # at +200 ms the last print is 96.8 < 98.00: the market exit arrives at +204 ms, the first print at or after is 96.5 at +300 ms
    assert base[0][7] == 3 and b[7] == 4 and b[5] == 3_600_300 and abs(b[6] - 96.5) < 1e-9
    assert abs(b[8] - ((96.5 / 98.0 - 1) * 1e4 - 1.4 - 3.5)) < 1e-6
    bounce = [(3_600_000, 97.0), (3_600_050, 98.5), (3_600_300, 99.5), (3_600_900, 100.05)]
    t, p = make_tape(bounce)
    keep = run2(t, p, [100.0], 0, 1.0, cancel=200.0)                             # at +200 ms the last print is 98.5 >= 98.00: no cancel, the maker exit at the centre
    assert len(keep) == 1 and keep[0][7] == 0 and abs(keep[0][6] - 100.0) < 1e-9


def test_hard_stop_beyond_k_sigma():
    t, p = make_tape([(3_600_000, 97.0), (3_600_300, 96.9), (3_600_500, 96.8)])
    base = [x for x in run2(t, p, [100.0], 0, 1.0) if x[1] == 1][0]
    stop = [x for x in run2(t, p, [100.0], 0, 1.0, stopk=4.0) if x[1] == 1][0]    # sigma floor 2 bps of 100 = 0.02 -> the stop 0.08 beyond 98.00: the print 96.9 at +300 ms -> the market order arrives at +304 ms, the first print at or after is 96.8 at +500 ms
    assert base[7] == 3 and stop[7] == 5 and stop[5] == 3_600_500 and abs(stop[6] - 96.8) < 1e-9
    assert abs(stop[8] - ((96.8 / 98.0 - 1) * 1e4 - 1.4 - 3.5)) < 1e-6


def test_exit_target_on_the_live_centre():
    t = np.array([0, 500, 1500, 2500], dtype=np.int64)
    p = np.array([97.0, 97.5, 98.9, 99.1])
    gc = np.array([100.0, 99.0, 98.8, 98.8])                                      # the centre falls: second 0 -> 100, second 1 -> 99.0, second 2 -> 98.8
    kx, xp, how, net = lv.exit_trade2(t, p, 4, 0, 98.0, 100.0, 1.0, 1.4, 0.01, 4.0, 600_000.0, 0.0, 0.0, 1, 1.0, 98.0, gc, 0)
    assert how == 0 and kx == 3 and abs(xp - 98.8) < 1e-9                         # the target 98 + (98.8 - 98) = 98.8 at second 2: the print 99.1 at +2 500 ms fills it
    kx, xp, how, net = lv.exit_trade2(t, p, 4, 0, 98.0, 100.0, 1.0, 1.4, 0.01, 4.0, 600_000.0, 0.0, 0.0, 0, 1.0, 98.0, gc, 0)
    assert how == 3                                                               # the frozen target 100 is never reached


def test_reaction_price_turn_parameter():
    t, p = make_tape([(3_600_000, 97.0), (3_600_300, 98.0), (3_600_600, 99.5), (3_600_900, 100.05)])
    a = run2(t, p, [100.0], 1, 1.0, turn=0.25)
    b = run2(t, p, [100.0], 1, 1.0, turn=0.5)                                    # 50 % of 3.00 = 1.50 -> 98.50: first reached by the print 99.50; the order arrives +604 ms, the first print at or after is 100.05 > the target 100.00: skipped
    c = run2(t, p, [100.0], 1, 1.0, turn=0.10)                                   # 10 % = 0.30 -> 97.30: the print 98.00 at +300 ms; the order arrives +304 ms, the first print at or after it is 99.50 at +600 ms
    assert len(a) == 1 and a[0][3] == 3_600_600 and len(b) == 0 and len(c) == 1 and c[0][3] == 3_600_600


def _wick_with_volume(before, after_a, after_b):
    """An extreme at 3 600 000 with prints (t, price, notional): 0.5 s before and the 2 s after carry notional."""
    ev = [(3_600_000 - 400, 98.0, before), (3_600_000, 97.0, 1.0), (3_600_100, 97.2, after_a), (3_600_450, 97.4, after_a), (3_601_200, 97.6, after_b), (3_601_700, 97.8, after_b), (3_602_100, 98.0, 1.0), (3_602_500, 99.9, 1.0), (3_603_000, 100.1, 1.0)]
    base_t = np.arange(0, 3_600_000 - 500, 100, dtype=np.int64)
    t = np.append(base_t, [e[0] for e in ev])
    p = np.append(np.full(len(base_t), 100.0), [e[1] for e in ev])
    nv = np.append(np.full(len(base_t), 1.0), [e[2] for e in ev])
    return t, p, nv


def test_reaction_volume_repeat_fires_only_when_the_volume_repeats():
    t, p, nv = _wick_with_volume(before=50.0, after_a=40.0, after_b=1.0)         # after = 80 >= before 50: repeats
    r = run2(t, p, [100.0], 1, 1.0, nv=nv, trig=1.0, thr=1.0, lag=500.0)
    assert len(r) == 1 and r[0][3] >= 3_600_500
    t, p, nv = _wick_with_volume(before=500.0, after_a=40.0, after_b=1.0)        # after = 80 < before 500: no repeat, no order
    assert len(run2(t, p, [100.0], 1, 1.0, nv=nv, trig=1.0, thr=1.0, lag=500.0)) == 0


def test_reaction_tape_decay_fires_when_the_tape_goes_quiet():
    t, p, nv = _wick_with_volume(before=50.0, after_a=40.0, after_b=1.0)
    r = run2(t, p, [100.0], 1, 1.0, nv=nv, trig=2.0, thr=0.5, lag=2000.0)
    assert len(r) == 1 and r[0][3] >= 3_602_000
    t, p, nv = _wick_with_volume(before=50.0, after_a=40.0, after_b=60.0)        # still loud in s 1-2: no order
    assert len(run2(t, p, [100.0], 1, 1.0, nv=nv, trig=2.0, thr=0.5, lag=2000.0)) == 0


def test_gate_masks():
    tk = np.array([1_000_000, 5_000_000, 9_000_000], dtype=np.int64)
    us = np.arange(0, 12_000_000, 1000, dtype=np.int64)
    rank_c = np.zeros(lv.NH, np.int16)
    ret = np.array([True, False, True])
    sel1 = dict(name="x", n=0, k=1, w=15, extra="")
    m = lv.gate_masks(us, tk, tk, ret, rank_c, sel1, True)
    assert m[999] == 0 and m[1000] == 1 and m[1899] == 1 and m[1900] == 0 and m[5000] == 1 and m[9000] == 1
    sel2 = dict(name="x", n=0, k=2, w=60, extra="")
    tk2 = np.array([1_000_000, 1_600_000, 9_000_000], dtype=np.int64)
    m2 = lv.gate_masks(us, tk2, tk2, ret, rank_c, sel2, True)
    assert m2[1599] == 0 and m2[1600] == 1 and m2[4599] == 1 and m2[4600] == 0     # two wicks within 60 min: from the second one until the first is older than 60 min
    sel3 = dict(name="x", n=20, k=1, w=15, extra="")
    assert lv.gate_masks(us, tk, tk, ret, rank_c, sel3, True).sum() == 0            # nobody on the list
    rank_c2 = np.zeros(lv.NH, np.int16)
    rank_c2[0] = 5
    rank_c2[1] = 25
    us2 = lv.T0_MS + np.arange(0, 7_200_000, 1000, dtype=np.int64)
    tk2 = np.array([lv.T0_MS + 1_000_000], dtype=np.int64)
    m4 = lv.gate_masks(us2, tk2, tk2, np.array([True]), rank_c2, sel3, True)
    assert m4[1000] == 1 and m4[1899] == 1 and m4[1900] == 0                         # hour 0 on the list (rank 5)
    tk3 = np.array([lv.T0_MS + 3_700_000], dtype=np.int64)
    assert lv.gate_masks(us2, tk3, tk3, np.array([True]), rank_c2, sel3, True).sum() == 0     # hour 1: rank 25 > 20
    selA = dict(name="x", n=0, k=1, w=15, extra="A")
    assert lv.gate_masks(us, tk, tk, ret, rank_c, selA, False).sum() == 0
    selR = dict(name="x", n=0, k=1, w=60, extra="R")
    retk = np.array([1_000_000 + 5_000, 5_000_000, 9_000_000 + 4_000])
    mR = lv.gate_masks(us, tk, retk, ret, rank_c, selR, True)
    assert mR[1004] == 0 and mR[1005] == 1 and mR[4599] == 1 and mR[4600] == 0 and mR[5000] == 0 and mR[9004] == 1   # the last wick's return is known 5 s after the first wick; the second wick did not return


def test_armed_windows():
    t0 = lv.T0_MS
    rank_c = np.zeros(lv.NH, np.int16)
    tk = np.array([t0 + 10 * 3_600_000 + 60_000 * 7], dtype=np.int64)
    w = lv.build_windows(tk, rank_c, t0 + 10 ** 12)
    assert w[0][0] == t0 + 10 * 3_600_000 + 60_000 * 7 and 0 <= w[-1][1] - (tk[0] + 24 * 3_600_000) <= 60_000          # the 24-h arm, no list needed (the end is rounded up to the minute)
    assert all(b - a <= lv.MAXSPAN for a, b in w) and all(w[i][1] == w[i + 1][0] for i in range(len(w) - 1)) and len(w) in (12, 13)
    rank_c[10:20] = 7                                                                                                # the coin is on the top-20 list from hour 10 to hour 19
    rank_c[40:50] = 7
    w = lv.build_windows(tk, rank_c, t0 + 10 ** 12)
    assert w[-1][1] == t0 + 50 * 3_600_000                                    # hours 40 - 49 are inside the 72-h arm (hour 10 + 72 = 82) and on the list
    assert any(a == t0 + 40 * 3_600_000 for a, b in w)
    far = lv.build_windows(tk, rank_c, t0 + 15 * 3_600_000)
    assert far[-1][1] == t0 + 15 * 3_600_000                                                                        # clamped to the end of the data


def test_rank_table():
    NAT = np.array([[0.01, 0.05, 0.03, np.nan], [0.02, 0.01, 0.09, 0.04]], dtype=np.float32)
    Q = np.array([[2e6, 2e6, 5e5, 9e9], [2e6, 2e6, 2e6, 2e6]])
    r = lv.rank_table(NAT, Q)
    assert r[0].tolist() == [2, 1, 0, 0]               # coin 2 has too little volume, coin 3 no NATR
    assert r[1].tolist() == [3, 4, 1, 2]


def test_exit_family_timeout_counts_the_latency_and_the_old_one_does_not():
    t, p = make_tape([(3_600_000, 97.0), (3_600_900, 97.4), (3_601_000, 97.5), (3_601_002, 97.2), (3_601_003, 97.1), (3_601_004, 97.0), (3_601_100, 96.9)] + [(3_601_100 + 1000 * k, 96.9) for k in range(1, 30)])
    old = [x for x in run2(t, p, [100.0], 0, 1.0, timeout=1_000.0) if x[1] == 1][0]                  # the old convention: the first print more than 1 000 ms after the fill (+1 000 is not enough) = the print at +1 002
    new = [x for x in run2(t, p, [100.0], 0, 1.0, timeout=1_000.0, new=1.0) if x[1] == 1][0]         # the exit family: ordered at +1 000, arrives at +1 004: the first print at or after is 97.0 at +1 004
    assert old[7] == 2 and old[5] == 3_601_002 and abs(old[6] - 97.2) < 1e-9
    assert new[7] == 2 and new[5] == 3_601_004 and abs(new[6] - 97.0) < 1e-9


def test_price_stop_in_wick_depth_past_the_fill():
    t, p = make_tape([(3_600_000, 97.0), (3_600_300, 96.5), (3_600_900, 95.6), (3_601_000, 95.5)])  # the buy at 98.00 with the centre 100.00: wick depth 2.00
    base = [x for x in run2(t, p, [100.0], 0, 1.0) if x[1] == 1][0]
    s1 = [x for x in run2(t, p, [100.0], 0, 1.0, new=1.0, stopw=1.0) if x[1] == 1][0]               # the stop 2.00 beyond the fill = 96.00: the print 95.6 at +900 ms breaks it, the order arrives +904 ms, the first print at or after is 95.5
    s2 = [x for x in run2(t, p, [100.0], 0, 1.0, new=1.0, stopw=2.0) if x[1] == 1][0]               # the stop 4.00 beyond = 94.00: never reached
    assert base[7] == 3 and s1[7] == 5 and s1[5] == 3_601_000 and abs(s1[6] - 95.5) < 1e-9 and s2[7] == 3


def test_new_convention_equals_the_base_without_a_timeout_or_a_stop():
    for seed in range(3):
        t, p = random_tape(seed)
        w0 = int(t[0] // 1000) * 1000
        ns = int((t[-1] - w0) // 1000) - 700
        y, c, sg = cf.grid_filter(t, p, w0, ns)
        i0 = int(np.searchsorted(t, w0 + 1_000_000))
        i1 = int(np.searchsorted(t, w0 + ns * 1000 - 100_000))
        ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
        cn = np.concatenate([[0.0], np.cumsum(np.ones(len(t)))])
        act = np.ones(len(c), np.int8)
        soff = lv.run_flags(y, c, sg, lv.RUN_SECONDS)
        for mode in (0, 1):
            res = []
            for kw in ({}, {"new": 1.0}):
                pr = prm(**kw)
                send, smin, smax = lv.second_arrays(t, p, float(w0), float(pr[0]), len(c))
                out = np.zeros((4000, 11))
                n = lv.machines2(t, p, cn, i0, i1, w0, y, c, sg, act, soff, send, smin, smax, ladder, 0.01, mode, 1.0, 0.0, 0, 0, pr, out, 0)
                res.append(out[:n].copy())
            assert res[0].shape == res[1].shape and np.allclose(res[0][np.isfinite(res[0])], res[1][np.isfinite(res[1])]), (seed, mode)


def test_coin_return_times_use_only_the_wicks_whose_600_s_are_over():
    tk = np.arange(10, dtype=np.int64) * 1_000_000
    half = np.array([0.5, 2.0, 4.0, 1.0, np.nan, 3.0, 8.0, 2.0, 1.0, 1.0])
    p50, p90 = lv.coin_return_times(tk, half, 6_000_000 + 600_000)                                  # the wicks 0..6 are over (7 >= MINKNOWN): [0.5, 2, 4, 1, 600, 3, 8] s
    assert abs(p50 - 3000.0) < 1e-6 and 8000.0 < p90 <= 600_000.0
    assert lv.coin_return_times(tk, half, 3_000_000) == (600_000.0, 600_000.0)                      # fewer than 5 known: no rule


def test_grid_filter2_equals_the_original_at_the_default_and_changes_with_the_gain():
    t, p = random_tape(1)
    w0 = int(t[0] // 1000) * 1000
    ns = int((t[-1] - w0) // 1000) - 10
    y1, c1, s1 = cf.grid_filter(t, p, w0, ns)
    y2, c2, s2 = lv.grid_filter2(t, p, float(w0), ns, cf.KG, float(cf.NW))
    assert np.array_equal(y1, y2) and np.allclose(c1, c2, equal_nan=True) and np.allclose(s1, s2, equal_nan=True)
    y3, c3, s3 = lv.grid_filter2(t, p, float(w0), ns, 0.10, 600.0)
    assert not np.allclose(c1, c3) and np.nanmax(np.abs(s1 - s3)) > 0


def test_gate_burst_side_and_moving():
    ns = 4000
    w0 = 0
    y = np.full(ns + 1, 100.0)
    y[3000:] = 100.0 + 0.5 * np.arange(ns + 1 - 3000)                     # a move from second 3000: the 60-s range grows 30 per minute
    sg = np.full(ns + 1, 0.1)
    act = np.ones(ns + 1, np.int8)
    tk = np.array([1_000_000, 2_000_000], dtype=np.int64)                  # two wicks known at 1 000 s (up, side 0) and 2 000 s (down, side 1)
    side = np.array([0, 1])
    a, so = lv.apply_gate((True, 0.0), act, np.zeros(ns + 1, np.int8), y, sg, w0, ns, tk, side)
    assert a[999] == 0 and a[1000] == 1 and so[1500] == 1 and a[2500] == 1 and so[2500] == -1      # before the first wick nothing; after an up wick the buys are off (+1), after a down wick the sells (-1)
    a2, _ = lv.apply_gate((False, 30.0), act, np.zeros(ns + 1, np.int8), y, sg, w0, ns, tk, side)
    assert a2[2999] == 0 and a2[3100] == 1                                  # the range of 60 s = 30 -> 300 sigma from the move on, a flat tape is not armed
    a3, _ = lv.apply_gate((True, 30.0), act, np.zeros(ns + 1, np.int8), y, sg, w0, ns, tk, side)
    assert a3[1500] == 0 and a3[3100] == 1


# ---------------------------------------------------------------------------------------------- TK-1125 item 9 (turbo-critic L4): cool-down, side stop, gate units, own-sigma ladder
IDX["cool"], IDX["sidestop"] = 13, 14


def test_kernel_with_the_two_new_zero_settings_equals_the_old_one():
    for seed in range(3):
        t, p = random_tape(seed)
        w0 = int(t[0] // 1000) * 1000
        ns = int((t[-1] - w0) // 1000) - 700
        y, c, sg = cf.grid_filter(t, p, w0, ns)
        i0 = int(np.searchsorted(t, w0 + 1_000_000))
        i1 = int(np.searchsorted(t, w0 + ns * 1000 - 100_000))
        ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
        cn = np.concatenate([[0.0], np.cumsum(np.ones(len(t)))])
        act = np.ones(len(c), np.int8)
        soff = lv.run_flags(y, c, sg, lv.RUN_SECONDS)
        send, smin, smax = lv.second_arrays(t, p, float(w0), 4.0, len(c))
        for mode in (0, 1):
            o_old, o_new = np.zeros((20000, 11)), np.zeros((20000, 11))
            p13 = prm()[:13].copy()
            n1 = lv.machines2(t, p, cn, i0, i1, w0, y, c, sg, act, soff, send, smin, smax, ladder, 0.01, mode, 1.0, 0.0, 0, 0, p13, o_old, 0)
            n2 = lv.machines2(t, p, cn, i0, i1, w0, y, c, sg, act, soff, send, smin, smax, ladder, 0.01, mode, 1.0, 0.0, 0, 0, prm(), o_new, 0)
            assert n1 == n2 and n1 > 0 and np.array_equal(o_old[:n1], o_new[:n2]), (seed, mode)


def test_rearm_cooldown_after_a_break_exit():
    # a 12-s cycle: 7 s at 97.5 (the buy rung at 98.00 fills at the first print, then the 5-s time-out exit), 5 s at 98.5 (the rung is placed again), the centre stays near 100
    t, p = make_tape([(3_600_000, 97.0)] + [(3_600_000 + 1000 * k, 97.5 if k % 12 < 7 else 98.5) for k in range(1, 49)])
    buys = lambda tr: sorted([x for x in tr if x[1] == 1], key=lambda x: x[3])
    base = buys(run2(t, p, [100.0], 0, 1.0, timeout=5000.0))
    c20 = buys(run2(t, p, [100.0], 0, 1.0, timeout=5000.0, cool=20_000.0))
    cw = buys(run2(t, p, [100.0], 0, 1.0, timeout=5000.0, cool=-1.0))
    assert len(base) == 5 and all(x[7] == 2 for x in base[:-1])             # the rung re-arms at once after every time-out exit: fills at 0, 12, 24, 36, 48 s
    assert [x[3] - 3_600_000 for x in c20] == [0, 36_000] and c20[1][3] - c20[0][5] >= 20_000      # 20 s off after the first break exit at +6 s: the fills at 12 and 24 s are skipped; the second exit at +42 s keeps it off at 48 s
    assert len(cw) == 1 and cw[0][3] == base[0][3]                          # the price never comes back to the centre inside the window: the rung stays off
    cv = buys(run2(t, p, [100.0], 1, 1.0, timeout=5000.0, cool=-1.0))      # the virtual rung too: never more than without the cool-down
    cv0 = buys(run2(t, p, [100.0], 1, 1.0, timeout=5000.0))
    assert len(cv) <= len(cv0) and len(cv) <= 1


def test_side_stop_past_the_deepest_rung_is_one_price_level_for_every_rung():
    t, p = make_tape([(3_600_000, 97.0), (3_600_300, 96.9), (3_600_500, 96.8)])
    for ladder in ([100.0], [50.0, 100.0]):
        base = [x for x in run2(t, p, ladder, 0, 1.0) if x[1] == 1]
        st = [x for x in run2(t, p, ladder, 0, 1.0, sidestop=1.25) if x[1] == 1]    # level = centre - 1.25 x 100 x 0.02 = 97.5; the print 96.9 is past it -> the market order arrives at +304 ms
        assert len(base) == len(ladder) and all(x[7] == 3 for x in base)
        assert len(st) == len(ladder) and all(x[7] == 5 and x[5] == 3_600_500 and abs(x[6] - 96.8) < 1e-9 for x in st), st
    keep = [x for x in run2(t, p, [100.0], 0, 1.0, sidestop=1.01) if x[1] == 1]      # level 97.98: already past at the fill print itself; stopd = 0.02 x ... still a stop
    assert len(keep) == 1


def test_gate_units_rung_distance_and_rest_range():
    ns = 4000
    w0 = 0
    y = np.full(ns + 1, 100.0)
    y[:3000] += 0.1 * (np.arange(3000) % 2)                               # rest: a 60-s range of 0.1
    y[3000:] = 100.0 + 0.5 * np.arange(ns + 1 - 3000)                     # from 3000 s a move of 30 per minute
    sg = np.full(ns + 1, 0.1)
    act = np.ones(ns + 1, np.int8)
    tk, side = np.array([], dtype=np.int64), np.array([], dtype=np.int64)
    lad = np.array([50.0, 100.0])                                         # rung 1 = 50 sigma = 5.0 in price
    a1, _ = lv.apply_gate((False, 1.0, 1), act, np.zeros(ns + 1, np.int8), y, sg, w0, ns, tk, side, lad)
    assert a1[2500] == 0 and a1[3005] == 0 and a1[3100] == 1               # 0.1 and 2.5 are under 5.0, 30 is over
    a2, _ = lv.apply_gate((False, 3.0, 2), act, np.zeros(ns + 1, np.int8), y, sg, w0, ns, tk, side)
    assert a2[2500] == 0 and a2[3100] == 1 and a2[200] == 0                # at rest r = 0.1 < 3 x 0.1; no rest range before 300 s -> not armed


def test_own_sigma_levers_are_listed_with_their_setting():
    own = [l for l in lv.LEVERS if l["own"]]
    assert len(own) == len(lv.KAL_SET) == 8 and all(l["kal"] in lv.KAL_SET for l in own)
    assert len(lv.RUNS) == len(set(lv.RUNS)) and lv.RUNS.index(("H", -1, lv.N_LEV_V1)) > lv.RUNS.index(("T", lv.MAIN_SEL, lv.N_LEV_V1 - 1))
