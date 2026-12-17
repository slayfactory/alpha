"""Tests of wick_kernel4.py / wick_v3.py (v3, the return-reaction exits): rule a equals the v2 kernel on the same inputs, every reaction rule fires at the start of a grid second from the prints before it with the 4 ms order delay,
only after the price made a new best above the entry, a print through the target wins, the unfired rule equals rule a, the longest pause, the coin's own stall time (walk-forward), the tape arrays, the random cuts of the null,
the null of the agg. Run on srv: `cd /data/tk1125/code-wo3 && /data/tk592/venv/bin/python -m pytest test_wick_v3.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_kernel as wk
import wick_kernel4 as wk4
import wick_v3 as w3
from test_wick_only import _rand_window

NAN = np.nan


def path(prices, n_ms=20_000, step=100):
    """Prints every `step` ms from 0; prices = [(t_from_ms, price), ...] sorted, flat between."""
    t = np.arange(0, n_ms, step, dtype=np.int64)
    p = np.full(len(t), prices[0][1])
    for tf, pr in prices:
        p[t >= tf] = pr
    return t, p


def last_before(t, p, ns):
    """y[s] = the last print before u_s = 1000 s (grid_filter semantics)."""
    return np.array([p[np.searchsorted(t, 1000 * s, side="left") - 1] if np.searchsorted(t, 1000 * s, side="left") > 0 else p[0] for s in range(ns)])


def ex(t, p, ie=10, entry=99.0, tgt=101.0, kinds=(1,), par=(3000.0,), sd=1.0, gcv=None, sg=0.1, tstat=None, tref=None, gy=None, tref_val=NAN):
    ns = 30
    gcv = np.full(ns, tgt) if gcv is None else gcv
    gy = last_before(t, p, ns) if gy is None else gy
    gsg = np.full(ns, sg)
    tstat = np.full(ns, NAN) if tstat is None else tstat
    tref = np.full(ns, tref_val) if tref is None else tref
    res = np.zeros((len(kinds) + 1, 4))
    wk4.exit_trade4(t, p, len(t), ie, entry, tgt, sd, 1.4, 0.01, 4.0, 1, 1.0, entry, gcv, gy, gsg, 0, np.array(kinds, dtype=np.int64), np.array(par, dtype=np.float64), tstat, tref, res)
    return res


def tx(t, res, r):
    return int(t[int(res[r, 0])]), res[r, 1], int(res[r, 2]), res[r, 3]


UP = [(0, 99.0), (1000, 98.9), (2000, 99.2), (3000, 99.4)]            # fill at 1 000 (print 98.9 through the limit 99.00), above the entry from 2 000, best 99.40 from 3 000, flat after


def taker(entry, xp, fee_in=1.4):
    return (xp - entry) / entry * 1e4 - fee_in - 3.5


def test_stall_fires_at_the_second_after_x_without_a_new_best_with_the_4_ms_delay():
    t, p = path(UP)
    res = ex(t, p)
    assert tx(t, res, 0)[2] == 3                                                       # rule a: target 101.00 never reached = end of the tape
    ti, xp, how, net = tx(t, res, 1)
    assert (ti, xp, how) == (6_100, 99.4, 7)                                           # lastb = 3 000, X = 3 000: decided at u = 6 000, the order arrives at 6 004, the first print at or after is 6 100
    assert abs(net - taker(99.0, 99.4)) < 1e-9


def test_stall_uses_only_prints_before_the_second():
    t, p = path(UP + [(6000, 99.5)])                                                    # a new best AT the decision instant is not known to the decision
    assert tx(t, ex(t, p), 1)[2] == 7
    t, p = path(UP + [(5900, 99.5)])                                                    # a new best one print earlier is known: the pause restarts
    ti, xp, how, net = tx(t, ex(t, p), 1)
    assert (ti, how) == (9_100, 7)                                                      # lastb = 5 900 -> u = 9 000


def test_nothing_fires_before_the_price_is_above_the_entry():
    t, p = path([(0, 99.0), (1000, 98.9), (2000, 98.95)])                               # a bounce that never takes the price above the entry limit 99.00
    res = ex(t, p, kinds=(1, 2, 3), par=(1000.0, 1.0, 0.0), tstat=np.full(30, 1.0), tref=np.full(30, 100.0))
    assert [tx(t, res, r)[2] for r in range(4)] == [3, 3, 3, 3]                         # no reaction rule: all equal rule a (end of tape)


def test_target_through_wins_over_the_rule_on_the_same_print():
    t, p = path(UP + [(6100, 101.6)])
    res = ex(t, p)
    assert tx(t, res, 0) == (6_100, 101.0, 0, res[0, 3])                                # the maker limit at the live centre fills on the print
    assert tx(t, res, 1)[:3] == (6_100, 101.0, 0)                                       # the stall would fire on the same print: the resting maker wins


def test_unknown_x_is_no_rule():
    t, p = path(UP)
    res = ex(t, p, par=(NAN,))
    assert tx(t, res, 1)[2] == 3


def test_trail_closes_when_the_close_of_the_previous_second_is_k_sigma_under_the_best():
    t, p = path([(0, 99.0), (1000, 98.9), (2000, 99.2), (3000, 100.0), (5000, 99.0)])
    res = ex(t, p, kinds=(2,), par=(8.0,), sg=0.1)                                       # 8 sigma = 0.80: y[6] = 99.00 is 1.00 under the best 100.00
    ti, xp, how, net = tx(t, res, 1)
    assert (ti, xp, how) == (6_100, 99.0, 8) and abs(net - taker(99.0, 99.0)) < 1e-9
    res = ex(t, p, kinds=(2,), par=(20.0,), sg=0.1)                                      # 20 sigma = 2.00: never
    assert tx(t, res, 1)[2] == 3


def test_tape_rule_needs_a_known_reference_and_the_armed_state():
    t, p = path(UP)
    tstat = np.full(30, 50.0)
    tstat[6:] = 8.0
    res = ex(t, p, kinds=(3,), par=(0.0,), tstat=tstat, tref_val=10.0)
    assert tx(t, res, 1)[:3] == (6_100, 99.4, 9)
    assert tx(t, ex(t, p, kinds=(3,), par=(0.0,), tstat=tstat, tref_val=NAN), 1)[2] == 3          # unknown pre-burst level = no rule
    ts2 = np.full(30, 50.0)
    ts2[0:2] = 1.0                                                                       # a quiet tape in the fill's own second and the next, before the bounce: not armed, and s > s_fill is needed
    assert tx(t, ex(t, p, kinds=(3,), par=(0.0,), tstat=ts2, tref_val=10.0), 1)[2] == 3
    tsn = tstat.copy()
    tsn[6] = NAN
    tsn[7:] = NAN
    assert tx(t, ex(t, p, kinds=(3,), par=(0.0,), tstat=tsn, tref_val=10.0), 1)[2] == 3          # an unknown statistic never fires


def test_unfired_rules_equal_rule_a_and_rules_are_independent():
    t, p = path(UP + [(8000, 101.6)])
    res = ex(t, p, kinds=(1, 1), par=(3000.0, 9_000.0))                                  # the 9-s stall never gets its time before the target at 8 000
    assert tx(t, res, 1)[2] == 7 and tx(t, res, 0)[:3] == (8_000, 101.0, 0) and tx(t, res, 2)[:3] == (8_000, 101.0, 0)


def test_short_side_mirrors_the_long():
    t, p = path([(0, 100.0), (1000, 100.1), (2000, 99.8), (3000, 99.6)])                # a short entered at 100.00 (the print 100.10 through it), below the entry from 2 000
    res = ex(t, p, entry=100.0, tgt=98.0, sd=-1.0)
    ti, xp, how, net = tx(t, res, 1)
    assert (ti, xp, how) == (6_100, 99.6, 7) and abs(net - ((100.0 - 99.6) / 100.0 * 1e4 - 1.4 - 3.5)) < 1e-9


def test_already_through_at_arrival_is_a_taker_for_every_rule():
    t = np.concatenate([np.arange(0, 1000, 100), [1000, 1002], np.arange(1100, 20_000, 100)]).astype(np.int64)
    p = np.where(t < 1000, 99.0, np.where(t == 1000, 98.9, 101.5))                       # the print at 1 002 (before the order arrives at 1 004) is through the target 101.00
    res = ex(t, p)
    assert [tx(t, res, r)[2] for r in range(2)] == [1, 1] and res[0, 3] == res[1, 3]


def test_max_pause_longest_gap_between_new_bests_and_last_gap_counts():
    t, p = path([(0, 99.0), (1000, 98.9), (2000, 99.2), (3000, 99.4), (7000, 99.6), (8000, 101.5)])
    ie = 10
    kx = int(np.searchsorted(t, 8000))
    assert wk4.max_pause(t, p, ie, kx, 1.0, 99.0) == 4000.0                              # 3 000 -> 7 000
    kx2 = int(np.searchsorted(t, 12_000))
    assert wk4.max_pause(t, p, ie, kx2, 1.0, 99.0) == 4000.0                             # last new best 8 000 (101.5), exit at 12 000: 4 000
    assert wk4.max_pause(t, p, ie, int(np.searchsorted(t, 6000)), 1.0, 99.0) == 3000.0     # exit at 6 000: the last gap 3 000 -> 6 000
    t2, p2 = path([(0, 99.0), (1000, 98.9), (2000, 98.95)])
    assert wk4.max_pause(t2, p2, 10, 150, 1.0, 99.0) == 0.0                              # never above the entry


def test_own_stall_is_walk_forward_and_needs_five_winners():
    t_out = [1e3, 2e3, 3e3, 4e3, 5e3, 9e9]
    how = [0, 1, 0, 0, 0, 0]
    mp = [1e3, 2e3, 3e3, 4e3, 5e3, 99e3]
    x, n = w3.own_stall(t_out, how, mp, 6e3, 0.9)
    assert n == 5 and x == 5e3                                                           # the fill closed after D is never used
    x, n = w3.own_stall(t_out, how, mp, 4.5e3, 0.9)
    assert n == 4 and np.isnan(x)                                                        # 4 winners = no rule
    how2 = [0, 3, 0, 2, 0, 0]
    assert np.isnan(w3.own_stall(t_out, how2, mp, 6e3, 0.9)[0])                          # only how 0 / 1 count
    x, n = w3.own_stall(t_out, how, [10.0] * 6, 6e3, 0.75)
    assert x == 1000.0                                                                   # floor: the grid is a second


def test_tape_arrays_counts_the_ten_seconds_before_and_the_reference_is_lagged():
    base = np.arange(0, 4000 * 1000, 500, dtype=np.int64)                                # two prints a second
    t = np.sort(np.concatenate([base, 3_990_000 + 1 + np.arange(40) * 10]))              # a burst of 40 prints inside the second 3 990
    ns1 = 4001
    stat, ref = w3.tape_arrays(t, 0, ns1)
    assert np.isnan(stat[9]) and stat[10] == 20.0 and stat[1000] == 20.0                 # prints with t < u_s only, ten seconds
    assert np.isnan(ref[100]) and ref[3700] == 20.0                                      # the reference: the median 1 800 .. 3 600 s earlier
    assert stat[3990] == 20.0 and stat[3991] == 60.0                                     # the burst enters the statistic only from the second after it happened


def test_machines4_rule_a_equals_machines3_and_the_fills_are_the_same_for_every_rule():
    t, p, w0, ns, y, c, sg, i0, i1, cn = _rand_window(1)
    ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
    sel = np.ones(ns + 1, np.int8)
    send, smin, smax = lv.second_arrays(t, p, w0, 4.0, len(c))
    nofade = np.full(len(c), np.nan)
    tstat, tref = w3.tape_arrays(t, w0, len(c))
    kinds = w3.KINDS
    par = np.array([20_000.0, 60_000.0, 8.0, 20.0, 3.0, 6.0, 0.0])
    total = 0
    for vf in range(4):
        mode, fi = wo.VARIANT[vf]
        prm = wo._prm()
        buf3 = np.zeros((50000, 11))
        n3 = wk.machines3(t, p, i0, i1, w0, y, c, sg, sel, send, smin, smax, ladder, 0.01, mode, 1.0, vf, prm, nofade, nofade, buf3, 0)
        buf4 = np.zeros((50000, w3.OUTW))
        n4 = wk4.machines4(t, p, i0, i1, w0, y, c, sg, sel, send, smin, smax, ladder, 0.01, mode, 1.0, vf, prm, kinds, par, tstat, tref, buf4, 0)
        assert n3 == n4
        total += n4
        if n4:
            a, b = buf3[:n3], buf4[:n4]
            assert np.array_equal(a[:, 2], b[:, 2]) and np.array_equal(a[:, 3], b[:, 5]) and np.array_equal(a[:, 5], b[:, 9])         # rung, t_in, t_out of rule a = v2
            assert np.array_equal(a[:, 7], b[:, 11]) and np.array_equal(a[:, 8], b[:, 12]) and np.array_equal(a[:, 6], b[:, 10])     # how, net, p_out
            for q in range(1, w3.R + 1):
                tout, how = b[:, 9 + 4 * q], b[:, 11 + 4 * q]
                assert (tout <= b[:, 9]).all()                                                                                        # a reaction rule never closes later than rule a
                same = how == b[:, 11]
                assert (b[same, 9 + 4 * q:13 + 4 * q] == b[same, 9:13]).all()                                                        # an unfired rule IS rule a
                assert set(np.unique(how[~same])) <= {6.0 + float(KD) for KD in kinds}
    assert total > 40


def test_random_cuts_never_later_than_rule_a_deterministic_and_taker_priced():
    t, p = path([(0, 99.0), (1000, 98.9), (2000, 99.2), (3000, 99.4), (8000, 101.5)])
    ie, kxa = 10, int(np.searchsorted(t, 8000))
    out1, out2 = np.zeros(500), np.zeros(500)
    wk4.seed_rng(7)
    wk4.random_cuts(t, p, len(t), ie, kxa, 1.0, 99.0, 1.4, 4.0, 1234.0, out1)
    wk4.seed_rng(7)
    wk4.random_cuts(t, p, len(t), ie, kxa, 1.0, 99.0, 1.4, 4.0, 1234.0, out2)
    assert np.array_equal(out1, out2)
    allowed = {taker(99.0, v) for v in (98.9, 99.2, 99.4)} | {1234.0}
    assert all(any(abs(x - a) < 1e-9 for a in allowed) for x in out1)                    # a print inside the hold, taker priced, or rule a's own net
    assert 0.2 < np.mean(out1 == taker(99.0, 99.4)) < 0.8                                # most of the hold (3 000 .. 8 000 of 1 000 .. 8 000) is at 99.40
    out3 = np.zeros(10)
    wk4.random_cuts(t, p, len(t), ie, ie + 1, 1.0, 99.0, 1.4, 4.0, 55.0, out3)           # a hold shorter than the delay: nothing to cut
    assert (out3 == 55.0).all()


def test_run_window3_same_fills_for_every_rule_and_the_null_rows_of_the_headline():
    t, p, w0, ns, y, c, sg, i0, i1, cn = _rand_window(2)
    ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
    sel = np.ones(ns + 1, np.int8)
    r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
    tstat, tref = w3.tape_arrays(t, w0, len(c))
    buf = np.zeros((20000, w3.OUTW))
    st = [dict(s, lad=("live", (5.0, 12.0))) for s in w3.S3 if s["id"] in (3, w3.HEAD_ID)]
    fl, meta, rn, arm = w3.run_window3(t, p, i0, i1, w0, y, c, sg, sel, ladder, 0.01, 0, np.nan, r1, r10, buf, tstat, tref, {3: (20_000.0, 60_000.0, 3.0, 6.0), w3.HEAD_ID: (NAN, NAN, NAN, NAN)}, st, seed=5, nd=50)
    assert fl.shape[1] == w3.NFC - 2 and len(fl) == len(meta)
    nh = int((fl[:, 0] == w3.HEAD_ID).sum())
    assert nh > 0 and rn.shape == (nh, 50) and rn.dtype == np.float32
    h = fl[fl[:, 0] == w3.HEAD_ID]
    assert np.all(np.isnan(rn) == False)
    assert np.isfinite(fl).all()
    assert np.array_equal(h[:, 9 + 4 * 1 + 2], h[:, 9 + 2])                              # no stall time known on the headline row: s75 = rule a


def test_max_giveback_in_sigma_at_second_starts_only_after_arming():
    t, p = path([(0, 99.0), (1000, 98.9), (2000, 99.2), (3000, 100.0), (5000, 99.0), (9000, 101.5)])
    gy = last_before(t, p, 30)
    gsg = np.full(30, 0.1)
    kx = int(np.searchsorted(t, 9000))
    g = wk4.max_giveback(t, p, len(t), 10, kx, 1.0, 99.0, 4.0, gy, gsg, 0)
    assert abs(g - 10.0) < 1e-9                                                        # best 100.00, the close of the seconds 6 .. 8 is 99.00: 1.00 / 0.10 sigma
    t2, p2 = path([(0, 99.0), (1000, 98.9), (2000, 98.95), (6000, 98.5), (9000, 101.5)])
    assert wk4.max_giveback(t2, p2, len(t2), 10, int(np.searchsorted(t2, 9000)), 1.0, 99.0, 4.0, last_before(t2, p2, 30), gsg, 0) == 0.0    # never above the entry: not armed


def test_own_quantile_giveback_and_trail_rule_with_the_coin_own_size():
    x, n = w3.own_quantile([1e3] * 6, [0, 0, 1, 0, 0, 3], [2.0, 4.0, 6.0, 8.0, 10.0, 99.0], 2e3, 0.9, floor=1.0)
    assert n == 5 and x == 10.0
    x, n = w3.own_quantile([1e3] * 6, [0] * 6, [0.1] * 6, 2e3, 0.9, floor=1.0)
    assert x == 1.0                                                                    # floor: 1 sigma
    t, p = path([(0, 99.0), (1000, 98.9), (2000, 99.2), (3000, 100.0), (5000, 99.0)])
    res = ex(t, p, kinds=(2, 2), par=(5.0, NAN), sg=0.1)                               # a coin-own size of 5 sigma fires, an unknown one does not
    assert tx(t, res, 1)[2] == 8 and tx(t, res, 2)[2] == 3


def test_null_has_no_empty_draw_every_draw_carries_the_coin_fills():
    """The verifier's flaw of the v2 null (a draw that fills nothing counted as a beat on a coin whose base lost money) cannot arise here: a draw only moves the cut of the coin's OWN headline fills."""
    import wick_v3_agg as wa3
    n = 6
    Fh = pd.DataFrame(dict(sym=["A"] * n, k=[0, 0, 1, 1, 2, 2], usd_a=[-5.0, -4.0, -3.0, -6.0, -2.0, -1.0], t_in=np.arange(n, dtype=float)))
    for key in w3.RK[1:]:
        Fh[f"usd_{key}"] = Fh["usd_a"]
        Fh[f"how_{key}"] = 0
    B = pd.DataFrame(dict(sym=["A"], k=[0], d_sig=[50.0], usd=[-100.0]))                 # the base's deep fills on the coin lost 100 $; the row lost 21 $
    RN = np.full((n, wa3.N_DRAWS), -1000.0, np.float32)                                  # a random cut = -1000 bps = -50 $
    T, det = wa3.coin_tables(Fh, RN, B, np.random.default_rng(1))
    C = wa3.counts(T, det)
    assert (C["coins"] == 1).all() and (C["beat_a"] == 0).all() and (C["beat_null_p95"] == 0).all()                  # nothing cut: no beat of rule a in any draw
    assert (C["beat_base_deep"] == 1).all() and (C["bdeep_null_p5"] == 1).all() and (C["bdeep_null_p95"] == 1).all()  # -21 $ > -100 $ on the same fills, in the observation and in every draw: nothing changes with a draw
    Fh["how_s75"] = [7, 7, 0, 0, 0, 0]
    Fh["usd_s75"] = Fh["usd_a"] - 10.0
    T, det = wa3.coin_tables(Fh, RN, B, np.random.default_rng(2))
    C = wa3.counts(T, det).set_index("rule")
    assert C.loc["s75", "below_a"] == 1 and C.loc["s75", "beat_null_p95"] == 0                                       # two cuts, observed -20 $; random cuts at -50 $ each: never a beat
    assert C.loc["s75", "beat_base_deep"] == 1 and C.loc["s75", "bdeep_null_p95"] == 0                              # -41 $ above -100 $, but a random-cut draw lands at -111 $ (below): counted only from the fills it has
    assert (det["A"]["s75"][0] < 0).all()
