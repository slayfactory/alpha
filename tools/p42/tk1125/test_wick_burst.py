"""Tests of wick_burst.py / wick_burst_kernel.py (v3: rungs from the live burst): the kernel with the v2 base / unit equals `wick_kernel.machines3`, the burst measures use only prints before the second, the rung level is
base - side x multiple x unit, the depth floor, the settings table, the v2 row of the burst module equals the v2 row of `wick_only.run_window`. Run on srv: `cd <code dir> && /data/tk592/venv/bin/python -m pytest test_wick_burst.py`."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_kernel as wk
import wick_burst as wb
import wick_burst_kernel as bk
from test_coin_fit import make_tape, random_tape, DIP


def _rand_window(seed):
    t, p = random_tape(seed)
    w0 = int(t[0] // 1000) * 1000
    ns = int((t[-1] - w0) // 1000) - 700
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    i0 = int(np.searchsorted(t, w0 + 1_000_000))
    i1 = int(np.searchsorted(t, w0 + ns * 1000 - 100_000))
    return t, p, w0, ns, y, c, sg, i0, i1


def test_kernel_with_v2_base_and_unit_equals_machines3():
    t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(1)
    ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
    sel = np.ones(ns + 1, np.int8)
    send, smin, smax = lv.second_arrays(t, p, w0, 4.0, len(c))
    nofade = np.full(len(c), np.nan)
    prms = [tuple(wo._prm(1.0, 1.0, wo.NO_TIMEOUT)), tuple(wo._prm(1.0, 1.0, 30_000.0)), tuple(wo._prm(0.0, 1.0, 5_000.0)), tuple(wo._prm(1.0, 0.0, 20_000.0))]
    lb, lu = np.vstack([c, c]), np.vstack([sg, sg])
    nrows = 0
    for vf in range(4):
        mode, fi = wo.VARIANT[vf]
        for prm in prms:
            prm = np.array(prm, dtype=np.float64)
            o3 = np.zeros((20000, 11))
            n3 = wk.machines3(t, p, i0, i1, w0, y, c, sg, sel, send, smin, smax, ladder, 0.01, mode, 1.0, vf, prm, nofade, nofade, o3, 0)
            o4 = np.zeros((20000, 13))
            n4 = bk.machines4(t, p, i0, i1, w0, y, c, sg, lb, lu, 0.0, sel, send, smin, smax, ladder, 0.01, mode, 1.0, vf, prm, nofade, nofade, o4, 0)
            assert n3 == n4
            nrows += n3
            assert np.array_equal(o3[:n3], o4[:n4, :11])
            if n4:
                assert np.all(o4[:n4, 11] > 0) and np.all(o4[:n4, 12] == o4[:n4, 11])            # sigma and unit are the same number in a v2 row
    assert nrows > 40


def test_burst_row_of_the_module_equals_wick_only_headline():
    t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(2)
    cn = np.zeros(1)
    sel = np.ones(ns + 1, np.int8)
    r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
    st = dict(wo.SETTINGS[wo.headline_id(0)])
    st["gate"] = ("live", 1, 0.0)
    ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
    st["lad"] = ("live", (12.0, 30.0, 70.0))
    for vf in range(4):
        buf = np.zeros((20000, 11))
        rows2, _, _ = wo.run_window(t, p, cn, i0, i1, w0, y, c, sg, sel, ladder, 0.01, vf, np.nan, r1, r10, buf, [st])
        feats = wb.burst_features(t, p, w0, ns + 1, y, c)
        v2row = dict(id=0, name="v2", fam="v2", W=0, gate=("g1", 1, 0.0), mult=(12.0, 30.0, 70.0))
        buf3 = np.zeros((20000, 13))
        rows3, _ = wb.run_window3(t, p, i0, i1, w0, y, c, sg, sel, 0.01, vf, r1, r10, buf3, feats, [v2row])
        assert len(rows2) == len(rows3)
        if len(rows2):
            assert np.array_equal(rows2[:, 3], rows3[:, 3]) and np.array_equal(rows2[:, 5], rows3[:, 5]) and np.array_equal(rows2[:, 10], rows3[:, 10]) and np.array_equal(rows2[:, 9], rows3[:, 9])


def test_burst_features_use_only_prints_before_the_second():
    t = np.array([500, 900, 1_200, 1_700, 5_000], dtype=np.int64)
    p = np.array([10.0, 10.5, 11.0, 12.0, 20.0])
    ns1 = 12
    y = np.full(ns1, 10.0)
    c = np.full(ns1, 10.0)
    f = wb.burst_features(t, p, 0, ns1, y, c)
    low, high, R, V = f[10]
    assert R[0] == 0 and R[1] == 0.5 and V[1] == 0.5                         # second 0 held 10.0, 10.5 -> known from second 1
    assert R[2] == 2.0 and V[2] == 1.0                                       # + second 1 (11.0, 12.0): low 10.0 high 12.0, the fastest second 1.0
    assert R[5] == 2.0                                                       # the print 20.0 at 5 000 is in second 5: not known in second 5 ...
    assert high[6] == 20.0 and R[6] == 10.0 and V[6] == 1.0                  # ... known from second 6; the single print of second 5 has range 0, the fastest second of the window is still second 1 (1.0)
    t2 = np.array([500, 900, 1_200, 1_700, 5_000, 5_900], dtype=np.int64)
    p2 = np.array([10.0, 10.5, 11.0, 12.0, 20.0, 5.0])
    f2 = wb.burst_features(t2, p2, 0, ns1, y, c)
    assert f2[10][2][5] == f[10][2][5] and f2[10][2][6] == 15.0               # a print inside second 5 never changes the features of second 5
    assert f2[10][3][6] == 15.0


def test_window_length_and_quiet_seconds():
    t = np.array([100, 5_500], dtype=np.int64)
    p = np.array([10.0, 14.0])
    ns1 = 80
    y = np.full(ns1, 10.0)
    f = wb.burst_features(t, p, 0, ns1, y, y.copy())
    _, high, R, V = f[10]
    assert R[6] == 4.0 and R[15] == 4.0 and R[16] == 0.0                     # the print of second 5 is in the window of seconds 6 .. 15 and leaves it at 16
    _, high60, R60, V60 = f[60]
    assert R60[6] == 4.0 and R60[65] == 4.0 and R60[66] == 0.0               # a window of 60 s


def test_rung_arrays_by_family():
    ns1 = 5
    c = np.full(ns1, 100.0)
    sg = np.full(ns1, 0.5)
    y = np.full(ns1, 100.0)
    low = np.array([99.0, 98.0, 100.5, 100.0, 97.0])
    high = np.array([100.0, 100.0, 101.0, 103.0, 100.0])
    feats = {10: (low, high, high - low, np.array([0.5, 1.0, 0.25, 2.0, 3.0])), 60: (low, high, high - low, np.zeros(ns1))}
    lb, lu = wb.rung_arrays(dict(fam="E", W=10), feats, y, c, sg)
    assert np.array_equal(lb, np.vstack([c, c]))
    assert list(lu[0]) == [1.0, 2.0, 0.0, 0.0, 3.0] and list(lu[1]) == [0.0, 0.0, 1.0, 3.0, 0.0]      # the excursion of the low below the centre, of the high above it, floored at 0
    lb, lu = wb.rung_arrays(dict(fam="R", W=10), feats, y, c, sg)
    assert list(lb[0]) == list(low) and list(lb[1]) == list(high) and list(lu[0]) == [1.0, 2.0, 0.5, 3.0, 3.0] and np.array_equal(lu[0], lu[1])
    lb, lu = wb.rung_arrays(dict(fam="V", W=10), feats, y, c, sg)
    assert list(lu[0]) == [0.5, 1.0, 0.25, 2.0, 3.0]
    lb, lu = wb.rung_arrays(dict(fam="v2", W=0), feats, y, c, sg)
    assert np.array_equal(lb, np.vstack([c, c])) and np.array_equal(lu, np.vstack([sg, sg]))


def _flat_arrays(t, p, ns=3650):
    y, c, sg = cf.grid_filter(t, p, 0, ns)
    i0 = int(np.searchsorted(t, 3_000_000))
    i1 = int(np.searchsorted(t, 3_650_000, side="right"))
    send, smin, smax = lv.second_arrays(t, p, 0.0, 4.0, len(c))
    return y, c, sg, i0, i1, send, smin, smax


def _run4(t, p, lb, lu, ladder, dfloor=0.0, sel=None):
    y, c, sg, i0, i1, send, smin, smax = _flat_arrays(t, p)
    sel = np.ones(len(c), np.int8) if sel is None else sel
    nofade = np.full(len(c), np.nan)
    out = np.zeros((100, 13))
    n = bk.machines4(t, p, i0, i1, 0, y, c, sg, lb(c, sg), lu(c, sg), dfloor, sel, send, smin, smax, np.array(ladder, dtype=np.float64), 0.01, 0, 1.0, 0, wo._prm(), nofade, nofade, out, 0)
    return out[:n], c, sg


def test_rung_level_is_base_minus_side_multiple_unit():
    t, p = make_tape(DIP)                                                      # flat 100.00, then 97.00 at 3 600 000, 98.00, 99.50, 100.05
    # base 99.0 on the buy side, unit 0.5, multiple 2 -> the level 99.0 - 2 x 0.5 = 98.00: the print 97.00 is through it, the fill at 98.00; the sell side rung is far above (base 101, 101 + 1.00 = 102.00): no print
    rows, c, sg = _run4(t, p, lambda c, sg: np.vstack([np.full(len(c), 99.0), np.full(len(c), 101.0)]), lambda c, sg: np.full((2, len(c)), 0.5), [2.0])
    assert len(rows) == 1 and rows[0][1] == 1.0 and rows[0][3] == 3_600_000 and abs(rows[0][9] - 98.0) < 1e-9
    assert abs(rows[0][12] - 0.5) < 1e-12 and rows[0][11] == sg[3599] and abs(rows[0][8] - ((rows[0][6] - 98.0) / 98.0 * 1e4 - 1.4 - 1.4)) < 1.0
    rows2, _, _ = _run4(t, p, lambda c, sg: np.vstack([np.full(len(c), 99.0), np.full(len(c), 101.0)]), lambda c, sg: np.full((2, len(c)), 0.5), [3.0])
    assert len(rows2) == 1 and abs(rows2[0][9] - 97.5) < 1e-9 and rows2[0][3] == 3_600_000 and rows2[0][4] == 97.5   # 97.50: the print 97.00 is through it
    rows3, _, _ = _run4(t, p, lambda c, sg: np.vstack([np.full(len(c), 99.0), np.full(len(c), 101.0)]), lambda c, sg: np.full((2, len(c)), 0.5), [4.0])
    assert len(rows3) == 0                                                    # 97.00 level: the print 97.00 does not go through it by more than half a tick


def test_nan_or_zero_unit_means_no_rung_and_the_floor_blocks_shallow_rungs():
    t, p = make_tape(DIP)
    base = lambda c, sg: np.vstack([np.full(len(c), 99.0), np.full(len(c), 101.0)])
    rows, _, _ = _run4(t, p, base, lambda c, sg: np.full((2, len(c)), np.nan), [2.0])
    assert len(rows) == 0
    rows, _, _ = _run4(t, p, base, lambda c, sg: np.zeros((2, len(c))), [2.0])
    assert len(rows) == 0
    # the level 98.00 is 2.00 below the centre 100.00 = 100 sigma (sigma 0.02): a floor of 50 sigma lets it be, a floor of 150 sigma removes it
    rows, c, sg = _run4(t, p, base, lambda c, sg: np.full((2, len(c)), 0.5), [2.0], dfloor=50.0)
    assert len(rows) == 1
    rows, c, sg = _run4(t, p, base, lambda c, sg: np.full((2, len(c)), 0.5), [2.0], dfloor=150.0)
    assert len(rows) == 0


def test_settings_table_and_headline():
    S = wb.SETTINGS
    assert len(S) == 1 + 3 * 2 * 2 == 13 and [s["id"] for s in S] == list(range(13)) and len({s["name"] for s in S}) == 13
    assert S[0]["fam"] == "v2" and S[0]["mult"] == (40.0, 55.0, 80.0) and S[0]["gate"] == ("g1", 1, 1.5)
    assert {s["fam"] for s in S[1:]} == {"E", "R", "V"} and {s["W"] for s in S[1:]} == {10, 60} and {s["gate"][0] for s in S[1:]} == {"g1", "g10"}
    assert all(len(s["mult"]) == 10 for s in S[1:])
    h = S[wb.headline_id()]
    assert (h["fam"], h["W"], h["gate"][0]) == ("E", 60, "g1")
    assert wb.DFLOOR == 15.0


def test_null_counts_only_draws_that_fill():
    import pandas as pd
    import wick_burst_agg as ba
    # two episodes, rows 1 and 2: row 1 fills in episode 0 (+5), row 2 fills in episode 1 (-3); the draw (row 2, row 1) is empty
    g = pd.DataFrame({"n": [1, 1], "usd": [5.0, -3.0]}, index=pd.MultiIndex.from_tuples([(0, 1), (1, 2)], names=["k", "setting"]))
    co = ba.Coin(g)
    p5, p50, p95, empty = ba.null_rows(co, [1, 2], np.random.default_rng(7))
    assert abs(empty - 0.25) < 0.05                                           # one draw in four is empty
    assert p5 == -3.0 and p95 == 5.0 and p50 == 2.0                           # over the filling draws only {5, -3, 2}: with the empty draws as 0 the median would be 0 / 2 mixed
    p = ba.null_rows(co, [], np.random.default_rng(7))
    assert p[0] != p[0]
    g2 = pd.DataFrame({"n": [1], "usd": [-2.0]}, index=pd.MultiIndex.from_tuples([(0, 1)], names=["k", "setting"]))
    q5, q50, q95, e2 = ba.null_rows(ba.Coin(g2), [1, 2], np.random.default_rng(3))
    assert 0.4 < e2 < 0.6 and q5 == -2.0 and q95 == -2.0                      # a losing coin: the empty draws (0 $) no longer pull the p95 up to 0
