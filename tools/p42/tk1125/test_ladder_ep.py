"""Tests of ladder_ep.py: the time-varying kernel equals levers.machines2 with a constant ladder, a rung moved by the second, a touched virtual rung surviving a refit, the causality of the ladder matrix
(a wick counts only from the first decision that knows it, never earlier), the fall-back to the base ladder, the committed-at-once sweep."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import ladder_ep as le
import levers as lv
from test_coin_fit import make_tape, random_tape, DIP


def prm0():
    return np.array(lv.BASE_P, dtype=np.float64)


def run3(t, p, lad2, mode, f, act=None):
    w0 = 0
    ns = 3650
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    i0 = int(np.searchsorted(t, 3_000_000))
    i1 = int(np.searchsorted(t, 3_650_000, side="right"))
    cn = np.concatenate([[0.0], np.cumsum(np.ones(len(t)))])
    out = np.zeros((1000, 11))
    a = np.ones(ns + 1, np.int8) if act is None else act
    so = np.zeros(ns + 1, np.int8)
    send, smin, smax = lv.second_arrays(t, p, float(w0), 4.0, len(c))
    n = le.machines3(t, p, cn, i0, i1, w0, y, c, sg, a, so, send, smin, smax, lad2, 0.01, mode, f, 0.0, 0, 0, prm0(), out, 0)
    return out[:n]


def const(depths, nsec=3651):
    return np.tile(np.array(depths, dtype=np.float64), (nsec, 1))


def test_kernel_equals_machines2_with_a_constant_ladder():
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
        soff = np.zeros(len(c), np.int8)
        send, smin, smax = lv.second_arrays(t, p, float(w0), 4.0, len(c))
        lad2 = np.tile(ladder, (len(c), 1))
        for mode in (0, 1):
            for f in (1.0, 0.5):
                o1 = np.zeros((20000, 11))
                n1 = lv.machines2(t, p, cn, i0, i1, w0, y, c, sg, act, soff, send, smin, smax, ladder, 0.01, mode, f, 0.0, 0, 0, prm0(), o1, 0)
                o2 = np.zeros((20000, 11))
                n2 = le.machines3(t, p, cn, i0, i1, w0, y, c, sg, act, soff, send, smin, smax, lad2, 0.01, mode, f, 0.0, 0, 0, prm0(), o2, 0)
                assert n1 == n2 and n1 > 0, (seed, mode, f, n1, n2)
                assert np.array_equal(o1[:n1], o2[:n2]), (seed, mode, f)


def test_a_rung_moved_by_the_second():
    t, p = make_tape(DIP)                                                        # sigma 0.02: depth 100 -> the buy level 98.00, the wick prints 97.00 at second 3 600
    assert len(run3(t, p, const([100.0]), 0, 1.0)) == 1
    far = const([100.0])
    far[3500:, 0] = 1000.0                                                       # the rung is moved far away from second 3 500: no fill at 3 600 000
    assert len(run3(t, p, far, 0, 1.0)) == 0
    late = const([1000.0])
    late[3599:, 0] = 100.0                                                       # moved to the wick depth at second 3 599 (decided at u = 3 599 000, active 4 ms later): the fill at 3 600 000 happens
    assert len(run3(t, p, late, 0, 1.0)) == 1
    late2 = const([1000.0])
    late2[3601:, 0] = 100.0                                                      # moved after the wick: no fill
    assert len(run3(t, p, late2, 0, 1.0)) == 0
    gone = const([100.0])
    gone[3590:, 0] = np.nan                                                      # NaN = no rung that second
    assert len(run3(t, p, gone, 0, 1.0)) == 0


def test_a_touched_virtual_rung_survives_a_refit():
    t, p = make_tape(DIP)
    base = run3(t, p, const([100.0]), 1, 1.0)
    assert len(base) == 1
    mid = const([100.0])
    mid[3600:, 0] = 300.0                                                        # refit at second 3 600: after the touch (3 600 000, second 3 599) and before the return print 98.00 (3 600 300, second 3 600)
    other = run3(t, p, mid, 1, 1.0)
    assert np.array_equal(base, other)                                           # the touched rung keeps its level and its extreme: the refit does not kill the trade of the wick that caused it
    before = const([100.0])
    before[3599:, 0] = 300.0                                                     # refit BEFORE the touch: the rung is at 94.00 now, never touched
    assert len(run3(t, p, before, 1, 1.0)) == 0


def test_rungs_of_and_first_second():
    d = np.array([5.0, 8.0, 12.0, 20.0, 40.0, np.nan, -1.0])
    assert np.array_equal(le.rungs_of(d, 5), cf.ladder_of(d))
    assert np.allclose(le.rungs_of(d, 10), np.quantile(d[:5], np.linspace(0.15, 0.85, 10)))
    assert le.rungs_of(np.array([3.0, np.nan]), 5) is None
    assert int(le.first_second(10_500, 0, True)) == 11 and int(le.first_second(10_000, 0, True)) == 11      # a print at the boundary is known to the NEXT decision
    assert int(le.first_second(10_000, 0, False)) == 10 and int(le.first_second(10_001, 0, False)) == 11     # a candle close at the boundary is known at it


def episode_fixture():
    """One coin: bursts 0 - 2 are earlier ones (known at D), bursts 3, 4, 5 are the episode starting at 5 000 000 ms (the chain start st)."""
    depth = np.array([6.0, 9.0, 14.0, 30.0, 50.0, 80.0])
    t_ext = np.array([100_000.0, 200_000.0, 300_000.0, 5_010_000.0, 5_300_000.0, 5_600_000.0])
    epb = np.array([-1, -1, -1, 0, 0, 0])
    st = np.array([5_000_000.0])
    kn = np.array([True, True, True, False, False, False])
    return depth, t_ext, epb, st, kn


def test_ladder_matrix_base_and_fixed():
    depth, kt, epb, st, kn = episode_fixture()
    cfg = le.SETTINGS[0]
    lad, pts = le.ladder_matrix(cfg, 4_900_000, 1000, depth, kt, epb, st, kn)
    assert pts == [0] and lad.shape == (1000, 5)
    assert np.allclose(lad[0], cf.ladder_of(depth[kn])) and np.allclose(lad[-1], lad[0])
    cfg10 = [c for c in le.SETTINGS if c["key"] == "b10"][0]
    lad10, _ = le.ladder_matrix(cfg10, 4_900_000, 1000, depth, kt, epb, st, kn)
    assert lad10.shape == (1000, 10) and np.isfinite(lad10).all()


def test_own_ladder_is_causal_and_falls_back():
    depth, kt, epb, st, kn = episode_fixture()
    a1 = [c for c in le.SETTINGS if c["key"] == "a1"][0]
    w0 = 4_900_000
    lad, pts = le.ladder_matrix(a1, w0, 1000, depth, kt, epb, st, kn)
    base = cf.ladder_of(depth[kn])
    s_b3 = 5_010_000 - w0                                                       # burst 3 is known from the decision after its extreme print
    assert np.allclose(lad[0], base)                                            # before the episode: the base
    assert np.allclose(lad[(s_b3 // 1000) + 5], base)                           # one own wick: not enough (>= 2), the base ladder
    s_b4 = (5_300_000 - w0) // 1000 + 1
    assert np.allclose(lad[s_b4], np.quantile(depth[[3, 4]], cf.QS))            # two own wicks: the ladder of the episode's wicks only
    s_b5 = (5_600_000 - w0) // 1000 + 1
    assert np.allclose(lad[s_b5], np.quantile(depth[[3, 4, 5]], cf.QS))
    assert np.allclose(lad[s_b5 - 1], np.quantile(depth[[3, 4]], cf.QS))        # one second before: the third wick is not known yet
    # causality: the depth of a wick known at second s changes nothing before s
    d2 = depth.copy()
    d2[5] = 500.0
    lad2, _ = le.ladder_matrix(a1, w0, 1000, d2, kt, epb, st, kn)
    assert np.array_equal(lad2[:s_b5], lad[:s_b5]) and not np.allclose(lad2[s_b5], lad[s_b5])


def test_close_known_is_later_than_the_instant():
    depth, kt, epb, st, kn = episode_fixture()
    a1 = [c for c in le.SETTINGS if c["key"] == "a1"][0]
    a1c = [c for c in le.SETTINGS if c["key"] == "a1c"][0]
    w0 = 4_900_000
    close = (np.floor(kt / 60_000) + 1) * 60_000
    li, _ = le.ladder_matrix(a1, w0, 1000, depth, kt, epb, st, kn)
    lc, _ = le.ladder_matrix(a1c, w0, 1000, depth, close, epb, st, kn)
    s = (5_300_000 - w0) // 1000 + 1
    assert not np.allclose(li[s], lc[s])                                        # the instant knows burst 4 at s, the candle close (5 340 000) does not yet
    assert np.allclose(lc[(5_340_000 - w0) // 1000], np.quantile(depth[[3, 4]], cf.QS))


def test_pool_and_wicks_kinds():
    depth, kt, epb, st, kn = episode_fixture()
    w0 = 4_900_000
    a2 = [c for c in le.SETTINGS if c["key"] == "a2"][0]
    lad, _ = le.ladder_matrix(a2, w0, 1000, depth, kt, epb, st, kn)
    s4 = (5_300_000 - w0) // 1000 + 1
    assert np.allclose(lad[s4], np.quantile(depth[[0, 1, 2, 3, 4]], cf.QS))     # earlier bursts + the episode's wicks so far
    a3 = [c for c in le.SETTINGS if c["key"] == "a3"][0]
    lw, _ = le.ladder_matrix(a3, w0, 1000, depth, kt, epb, st, kn)
    assert lw.shape == (1000, 20)
    assert np.isfinite(lw[0]).sum() == 5 and np.allclose(lw[0][:5], cf.ladder_of(depth[kn]))        # before two own wicks: the 5 base rungs
    s5 = (5_600_000 - w0) // 1000 + 1
    assert np.isfinite(lw[s5]).sum() == 3 and np.allclose(lw[s5][:3], np.sort(depth[[3, 4, 5]]))   # one rung at each own wick depth


def test_other_episode_wicks_do_not_count():
    depth, kt, epb, st, kn = episode_fixture()
    epb2 = epb.copy()
    epb2[3:] = [0, 0, 1]                                                         # burst 5 belongs to the next episode
    st2 = np.array([5_000_000.0, 5_550_000.0])
    a1 = [c for c in le.SETTINGS if c["key"] == "a1"][0]
    w0 = 4_900_000
    lad, _ = le.ladder_matrix(a1, w0, 1000, depth, kt, epb2, st2, kn)
    s = (5_600_000 - w0) // 1000 + 1
    assert np.allclose(lad[s], cf.ladder_of(depth[kn]))                          # episode 1 has one own wick: the base ladder again; the wicks of episode 0 are not its own
    s_mid = (5_400_000 - w0) // 1000
    assert np.allclose(lad[s_mid], np.quantile(depth[[3, 4]], cf.QS))


def test_chains_and_committed_at_once():
    st, en = le.chains(np.array([0, 100, 100_000, 100_050]), 1000)
    assert list(st) == [0, 100_000] and list(en) == [1100, 101_050]
    t_in = np.array([0.0, 5.0, 10.0])
    t_out = np.array([10.0, 15.0, 20.0])
    assert le.committed_at_once(t_in, t_out) == 1000.0                           # the exit at 10 frees before the entry at 10
    assert le.committed_at_once(np.array([0.0, 1.0, 2.0]), np.array([9.0, 9.0, 9.0])) == 1500.0
    assert le.committed_at_once(np.zeros(0), np.zeros(0)) == 0.0
