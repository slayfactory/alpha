"""TK-1044 gate G1 (causality) and the definitions of the sensors / row builder, on SYNTHETIC data only.

  PYTHONUTF8=1 python -m pytest tools/p42/tests/test_tk1044.py -q

Covered: a planted bar of the signal minute (and later) does not move NW / LB / BV; an absent bar-store day is «no value»; the hand-counted toy base; a planted print at D + 1 ms does not move
HANG / BURST / ret10; a planted print after the found BT time does not move it; BT needs BURST(t) >= cut by print INDEX; the stale / next fill pair of a short (src/breakout/tick/xe.rs).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk1044"))
import probe_base as PB  # noqa: E402
import probe_tape as PT  # noqa: E402

E8 = 100_000_000


def day_fn_factory(price=1.0, plant_from=None):
    """flat 1.0 coin, volume 1e5 units a minute (quote volume 1.0 per the 1e5 scaling); `plant_from` = absolute minute from which every bar is an extreme plant."""
    def fn(d):
        a = np.zeros((5, 1440), np.int64)
        a[0], a[1], a[2], a[3] = int(price * E8), int(price * E8), int(price * E8), int(price * E8)
        a[4] = 100_000
        if plant_from is not None:
            for c in range(1440):
                if d * 1440 + c >= plant_from:
                    a[0, c], a[1, c], a[2, c], a[3, c], a[4, c] = 5 * E8, 9 * E8, 1 * E8, 5 * E8, 10**12
        return a
    return fn


def test_a_scores_ignore_signal_minute_and_later():
    sig = (20_000 * 1440 + 700) * 60000 + 31_000          # inside minute 700 of the day
    m = sig // 60000
    base = PB.a_scores(day_fn_factory(), lambda d: True, sig, 10.0, 1e6)
    planted = PB.a_scores(day_fn_factory(plant_from=m), lambda d: True, sig, 10.0, 1e6)
    assert base == planted and base[3] == ""
    one_before = PB.a_scores(day_fn_factory(plant_from=m - 1), lambda d: True, sig, 10.0, 1e6)
    assert one_before != base                               # the last closed minute IS read (the plant at m - 1 moves the score)


def test_a_scores_toy_values():
    sig = (20_000 * 1440 + 900) * 60000
    m = sig // 60000

    def fn(d):
        a = day_fn_factory()(d)
        for c in range(1440):
            ab = d * 1440 + c
            if m - 360 <= ab < m - 100:                       # wide stretch earlier: high 1.2, low 0.9
                a[1, c], a[2, c] = int(1.2 * E8), int(0.9 * E8)
            if m - 100 <= ab <= m - 1:                        # the last 100 minutes tight: 1.0 .. 1.001
                a[1, c] = int(1.001 * E8)
        return a
    nw, lb, bv, why = PB.a_scores(fn, lambda d: True, sig, 10.0, 1e6)
    assert why == ""
    assert abs(nw - (1.2 - 0.9) / 0.9 * 100 / 10.0) < 1e-9
    assert abs(bv - 360 * 1.0 / (1e6 / 4)) < 1e-9
    # thr = 0.25 * 10 = 2.5 %: the last 100 minutes give 0.1 %; going back into the wide stretch the range reaches 33 % > 2.5 %
    assert lb == 100


def test_a_scores_absent_day_and_missing_units_are_no_value():
    sig = (20_000 * 1440 + 100) * 60000
    r = PB.a_scores(day_fn_factory(), lambda d: d != 19_999, sig, 10.0, 1e6)
    assert r[3] == "absent_day" and r[0] != r[0]
    r = PB.a_scores(day_fn_factory(), lambda d: True, sig, float("nan"), 1e6)
    assert r[3] == "no_unit"


def test_a_scores_no_trade_minutes_count_inside_the_range():
    sig = (20_000 * 1440 + 900) * 60000

    def fn(d):
        a = day_fn_factory()(d)
        a[:, 700:760] = 0                                    # an hour without a trade inside the base
        return a
    nw, lb, bv, why = PB.a_scores(fn, lambda d: True, sig, 10.0, 1e6)
    assert why == "" and nw == 0.0 and lb == 1440


def toy_tape():
    """prints (ms, price, taker_buy): quiet 300 s, hang 60 s with 3 prints, burst 10 s with 20 taker sells; D = 400_000."""
    t = list(range(0, 100_000, 1000))                            # 100 prints in (D-400 s, D-300 s]: outside the 370-s span
    t += list(range(40_000, 330_000, 3000))                      # 97 prints in the 300-s base
    t += [331_000, 345_000, 360_000]                             # 3 prints in (D-70 s, D-10 s]
    t += [391_000 + 400 * k for k in range(20)]                  # 20 prints in (D-10 s, D]
    t = np.array(sorted(set(t)), np.int64)
    p = np.full(len(t), 100 * E8, np.int64)
    b = np.zeros(len(t), bool)
    return t, p, b


def test_tape_scores_counts_and_causality():
    t, p, b = toy_tape()
    D = 400_000
    s = PT.tape_scores(t, b, D)
    assert s["n_sell10"] == 20 and s["n_all60"] == 3
    # the 3 prints at 331 / 345 / 360 s are sells (b False): n_sell60 = 3, so BURST = (20/10 + eps) / (3/60 + eps)
    assert abs(s["burst"] - (20 / 10 + 0.01) / (3 / 60 + 0.01)) < 1e-9
    assert s["n_sell60"] == 3
    # planted print at D + 1 ms: scores unchanged
    t2, p2, b2 = np.append(t, D + 1), np.append(p, 7 * E8), np.append(b, False)
    s2 = PT.tape_scores(t2, b2, D)
    assert s == s2
    assert PT.ret10(t2, p2, D) == PT.ret10(t, p, D)
    # a print exactly AT D is inside (T <= D)
    s3 = PT.tape_scores(np.append(t, D), np.append(b, False), D)
    assert s3["n_sell10"] == 21


def test_bt_first_index_causal_and_planting():
    D = 1_000_000
    quiet = np.arange(D - 70_000 + 500, D, 2000)                # 35 sells in the minute before D (a rate of ~0.5 / s)
    burst = D + 5_000 + np.arange(0, 60) * 50                    # 60 sells within 3 s starting D + 5 s
    ts = np.concatenate([quiet, burst]).astype(np.int64)
    t = PT.bt_first(ts, D, cut=3.0)
    assert t is not None and D + 5_000 <= t <= burst[-1]
    # raising the cut beyond reach: no burst, no trade
    assert PT.bt_first(ts, D, cut=1e6) is None
    # a planted print AFTER the found time cannot move it
    ts2 = np.sort(np.append(ts, t + 1))
    assert PT.bt_first(ts2, D, cut=3.0) == t
    # prints with index <= j only: a later print at the SAME ms is not counted for an earlier index
    ts3 = np.sort(np.concatenate([ts, np.full(500, t, np.int64)]))
    t3 = PT.bt_first(ts3, D, cut=3.0)
    assert t3 is not None and t3 <= t
    # the wait cap: nothing after D + 60 s is read
    late = np.concatenate([quiet, D + 61_000 + np.arange(0, 200) * 10]).astype(np.int64)
    assert PT.bt_first(late, D, cut=3.0) is None


def test_fill_pair_short():
    arr = 10_000
    t = np.array([9_500, 9_700, 10_100], np.int64)
    p = np.array([100, 98, 90], np.int64)
    b = np.array([False, True, False])                           # seller print 100 at 9.5 s, BUYER print 98 at 9.7 s (newer), seller print 90 at 10.1 s
    stale, nxt = PT.fill_pair(t, p, b, arr)
    assert stale == 98 and nxt == 90                             # stale: the buyer print is newer -> the lower of 100 and 98; next: the first seller print after the arrival
    # no seller print after the arrival within 1 s: next = the last seller print before
    stale2, nxt2 = PT.fill_pair(t[:2], p[:2], b[:2], arr)
    assert nxt2 == 100 and stale2 == 98
    # nothing within 1 s before and after
    assert PT.fill_pair(np.array([5_000], np.int64), np.array([100], np.int64), np.array([False]), arr) == (None, None)
