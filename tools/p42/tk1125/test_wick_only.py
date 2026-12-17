"""Tests of wick_only.py / wick_only_agg.py: the settings table, the moving statistic (only prints before the second), the gate mask, the live rungs at multiples of the LIVE sigma, the frozen variant only, the plumbing equal to the kernel,
the chance rows (24 h / 72 h, censoring), the wick classes and the per-coin table with its null. Run on srv: `cd /data/tk1125/code-wo && /data/tk592/venv/bin/python -m pytest test_wick_only.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_only_agg as wa
from test_coin_fit import make_tape, random_tape, DIP

S = wo.SETTINGS


def test_settings_table():
    assert len(S) == 2 + 6 + 24
    assert [s["id"] for s in S] == list(range(len(S)))
    assert len({s["name"] for s in S}) == len(S)
    assert S[0]["fam"] == "base" and S[0]["lad"] == ("known", (0, 1, 2, 3, 4)) and S[0]["gate"] is None
    assert S[1]["fam"] == "ref" and S[1]["lad"] == ("known", (2, 3, 4)) and S[1]["gate"] == ("ref", 1, 0.5)
    assert sum(s["fam"] == "control" for s in S) == 6 and sum(s["fam"] == "live" for s in S) == 24
    assert all(s["gate"] is None for s in S if s["fam"] == "control") and all(s["gate"] is not None for s in S if s["fam"] == "live")
    assert S[wo.headline_id()]["fam"] == "live" and wo.headline_id() == 8
    live = [s for s in S if s["fam"] == "live"]
    assert {s["lad"][1] for s in live} == {(40.0, 55.0, 80.0), (55.0, 80.0)}
    assert {s["gate"][2] for s in live if s["gate"][1] == 1} == {1.5, 5.0} and {s["gate"][2] for s in live if s["gate"][1] == 10} == {8.0, 20.0}
    assert all(s["gate"][0] == "live" for s in live)                                         # the live rows never use the coin's own earlier bursts
    ex = [s for s in S if s["fam"] == "control"][:3]
    assert ex[0]["prm"][lv.P_LIVE] == 0 and ex[0]["fs"] == lv.FS_BASE
    assert ex[1]["prm"][lv.P_LIVE] == 1 and ex[1]["fs"] == (1.0,) * 4 and ex[2]["prm"][lv.P_LIVE] == 1 and ex[2]["fs"] == (0.75,) * 4
    assert all(s["prm"][lv.P_LAT] == 4.0 and s["prm"][lv.P_TIMEOUT] == 600_000.0 for s in S)  # latency 4 ms and the 600-s time-out stay as the base


def tape_flat(move=False, extra=()):
    """A flat tape at 100.00 (a print every 100 ms) up to 3 599 900, then `extra` (from 3 600 000). move = a fast move in the second 3 598 (100.00 -> 99.55 in ten prints), flat at 99.55 after it."""
    t, p = [], []
    for x in range(0, 3_600_000, 100):
        t.append(x)
        if move and x >= 3_598_000:
            k = (x - 3_598_000) // 100
            p.append(100.0 - 0.05 * k if k < 10 else 99.55)
        else:
            p.append(100.0)
    t += [x[0] for x in extra]
    p += [x[1] for x in extra]
    return np.array(t, dtype=np.int64), np.array(p, dtype=np.float64)


def test_move_ranges_use_only_prints_before_the_second():
    t = np.array([500, 900, 1_200, 1_700, 5_000], dtype=np.int64)
    p = np.array([10.0, 10.5, 11.0, 12.0, 20.0])
    r1, r10 = wo.move_ranges(t, p, 0, 8)
    assert r1[0] == 0 and r1[1] == 0.5                                       # second 0 held 10.0, 10.5; known from second 1 on
    assert r1[2] == 1.0 and r1[3] == 0.0 and r1[4] == 0.0 and r1[5] == 0.0   # second 1 held 11.0, 12.0 (range 1.0, known from second 2); seconds 2, 3, 4 are empty -> 0
    assert r1[6] == 0.0                                                      # the single print 20.0 of the second 5 has range 0
    # a print inside second s never changes r1[s] / r10[s]
    t2 = np.array([500, 900, 1_200, 1_700, 5_000, 5_900], dtype=np.int64)
    p2 = np.array([10.0, 10.5, 11.0, 12.0, 20.0, 5.0])
    a1, a10 = wo.move_ranges(t2, p2, 0, 8)
    assert a1[5] == r1[5] and a10[5] == r10[5] and a1[6] == 15.0
    assert a10[7] == 20.0 - 5.0                                              # 10-s window of the second 7 = seconds -3 .. 6: the 20.0 and 5.0 are both inside


def test_ten_second_window_is_ten_seconds():
    t = np.array([100, 5_500], dtype=np.int64)
    p = np.array([10.0, 14.0])
    _, r10 = wo.move_ranges(t, p, 0, 20)
    assert r10[6] == 4.0 and r10[10] == 4.0 and r10[11] == 0.0               # the print of the second 0 leaves the window at the second 11 (seconds 1 .. 10 only)
    assert r10[5] == 0.0 and r10[6] == 4.0                                   # the print at 5 500 (second 5) is known from the second 6


def test_gate_mask():
    sel = np.array([1, 1, 1, 1, 0], dtype=np.int8)
    r = np.array([0.5, 1.0, 2.0, 5.0, 9.0])
    sg = np.array([1.0, 1.0, np.nan, 1.0, 1.0])
    m = wo.gate_mask(sel, r, sg, 1.0)
    assert list(m) == [0, 1, 0, 1, 0]                                        # 0.5 < k; the unknown sigma never arms; the unarmed second stays off even at a large range
    assert m.dtype == np.int8


def test_burst_stat_second_of_the_extreme_and_nan():
    r1 = np.array([0.0, 2.0, 4.0, 6.0])
    r10 = np.array([0.0, 3.0, 5.0, 8.0])
    sg = np.array([np.nan, 2.0, 2.0, 0.0])
    assert wo.burst_stat(r1, r10, sg, 2_100.0, 0) == (2.0, 2.5)              # (2 100 - 4 ms) // 1000 = second 2
    assert wo.burst_stat(r1, r10, sg, 2_003.0, 0) == (1.0, 1.5)              # inside the 4-ms latency of the second 2 -> the kernel's second 1
    s, s10 = wo.burst_stat(r1, r10, sg, 500.0, 0)
    assert s != s and s10 != s10                                             # sigma not known
    s, s10 = wo.burst_stat(r1, r10, sg, 3_500.0, 0)
    assert s != s                                                            # sigma 0


def test_known_k_quantile_and_minimum():
    st = np.array([1.0, 2.0, 3.0, 4.0, 100.0, np.nan])
    kn = np.array([True, True, True, True, False, True])
    assert abs(wo.known_k(st, kn, 0.5) - 2.5) < 1e-12                        # only the known and finite ones: 1, 2, 3, 4
    assert abs(wo.known_k(st, kn, 0.25) - 1.75) < 1e-12
    assert wo.known_k(st, np.array([True, False, False, False, False, False]), 0.5) != wo.known_k(st, np.array([True, False, False, False, False, False]), 0.5)   # < 2 finite -> NaN


def one_setting(lad, gate=None, ex=0):
    return dict(id=0, name="t", fam="live", lad=("live", lad), gate=gate, exit=ex, prm=wo._prm(wo.EXITS[ex][2]), fs=wo._fs(wo.EXITS[ex][1]))


def run_one(t, p, settings, vf=0, sel=None, kref=np.nan, ladder=None):
    w0 = 0
    ns = 3650
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    i0 = int(np.searchsorted(t, 3_000_000))
    i1 = int(np.searchsorted(t, 3_650_000, side="right"))
    cn = np.concatenate([[0.0], np.cumsum(np.ones(len(t)))])
    sel = np.ones(ns + 1, np.int8) if sel is None else sel
    r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
    buf = np.zeros((1000, 11))
    ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0]) if ladder is None else ladder
    rows, arm, cache = wo.run_window(t, p, cn, i0, i1, w0, y, c, sg, sel, ladder, 0.01, vf, kref, r1, r10, buf, settings)
    return rows, arm, y, c, sg


def test_live_rung_rests_at_a_multiple_of_the_live_sigma():
    t, p = make_tape(DIP)
    rows, arm, y, c, sg = run_one(t, p, [one_setting((100.0,))])
    assert len(rows) == 1
    r = rows[0]                                                                # setting, vid, sd, rung, d_sig, t_in, p_in, t_out, p_out, how, net, level, centre
    assert r[0] == 0 and r[1] == 0 and r[2] == 1 and r[3] == 0 and r[4] == 100.0
    assert r[5] == 3_600_000 and abs(r[11] - 98.0) < 1e-9                      # sigma 0.02 (the 2-bps floor of 100) -> 100 sigma = 2.00 below the centre 100.00
    assert abs(r[8] - 100.0) < 1e-9 and r[9] == 0                              # the maker exit at the centre
    rows2, _, _, _, _ = run_one(t, p, [one_setting((150.0,))])                 # 150 sigma = 3.00 -> 97.00: the print 97.00 is not through it
    assert len(rows2) == 0


def test_gate_blocks_a_quiet_second_and_passes_a_moving_one():
    quiet_t, quiet_p = tape_flat(extra=list(DIP))
    rows, arm, *_ = run_one(quiet_t, quiet_p, [one_setting((100.0,), ("live", 1, 3.0))])
    assert len(rows) == 0                                                      # the second before the dip is flat: the 1-s range 0 < 3 sigma
    mt, mp_ = tape_flat(move=True, extra=list(DIP))
    rows2, arm2, *_ = run_one(mt, mp_, [one_setting((100.0,), ("live", 1, 3.0))])
    assert len(rows2) == 1 and rows2[0][5] == 3_600_000                        # the move of the second 3 598 (0.45 = 22 sigma) is known at 3 599 000, the order of the second 3 599 (+ 4 ms) takes the dip print of 3 600 000
    assert arm2[(1, 3.0)] > 0
    rows3, _, *_ = run_one(mt, mp_, [one_setting((100.0,), ("live", 1, 30.0))])
    assert len(rows3) == 0                                                     # 22 sigma < 30 sigma
    rows4, _, *_ = run_one(mt, mp_, [one_setting((100.0,), ("live", 10, 3.0))])
    assert len(rows4) == 1                                                     # the 10-s window sees the same move


def test_only_the_frozen_variant_is_run():
    t, p = random_tape(1)
    st = [dict(S[0])]
    for vf in range(4):
        w0 = int(t[0] // 1000) * 1000
        ns = int((t[-1] - w0) // 1000) - 700
        y, c, sg = cf.grid_filter(t, p, w0, ns)
        i0 = int(np.searchsorted(t, w0 + 1_000_000))
        i1 = int(np.searchsorted(t, w0 + ns * 1000 - 100_000))
        cn = np.concatenate([[0.0], np.cumsum(np.ones(len(t)))])
        sel = np.ones(ns + 1, np.int8)
        ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
        r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
        buf = np.zeros((20000, 11))
        rows, _, _ = wo.run_window(t, p, cn, i0, i1, w0, y, c, sg, sel, ladder, 0.01, vf, np.nan, r1, r10, buf, st)
        # the kernel directly at the same variant
        send, smin, smax = lv.second_arrays(t, p, float(w0), 4.0, len(c))
        out = np.zeros((20000, 11))
        mode, fi = wo.VARIANT[vf]
        n = lv.machines2(t, p, cn, i0, i1, w0, y, c, sg, sel, np.zeros(len(c), np.int8), send, smin, smax, ladder, 0.01, mode, lv.FS_BASE[fi], 0.0, 0, vf, np.array(lv.BASE_P, dtype=np.float64), out, 0)
        assert n == len(rows) and n > 0
        assert set(rows[:, 1]) == {float(vf)}                                  # the variant column = the frozen variant, no other
        assert np.array_equal(rows[:, 3], out[:n, 2]) and np.array_equal(rows[:, 10], out[:n, 8])     # rung index and net bps equal the kernel's


def test_known_rung_subset_maps_back_to_the_ladder_index():
    t, p = random_tape(2)
    w0 = int(t[0] // 1000) * 1000
    ns = int((t[-1] - w0) // 1000) - 700
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    i0 = int(np.searchsorted(t, w0 + 1_000_000))
    i1 = int(np.searchsorted(t, w0 + ns * 1000 - 100_000))
    cn = np.concatenate([[0.0], np.cumsum(np.ones(len(t)))])
    ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
    st = [dict(id=0, name="r", fam="ref", lad=("known", (3, 4)), gate=None, exit=0, prm=wo._prm(0.0), fs=wo._fs(None))]
    r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
    rows, _, _ = wo.run_window(t, p, cn, i0, i1, w0, y, c, sg, np.ones(ns + 1, np.int8), ladder, 0.01, 0, np.nan, r1, r10, np.zeros((20000, 11)), st)
    assert len(rows) > 0 and set(rows[:, 3]) <= {0.0, 1.0}                       # the position inside the passed subset
    assert set(rows[:, 4]) <= {70.0, 150.0}                                     # the depth of the rung in sigma: only the two deepest, none shallower


def test_chance_rows_window_and_censoring():
    day = 86_400_000
    t0 = lv.T0_MS + 10 * day
    tk = np.array([t0, t0 + 3_600_000, t0 + 30 * 3_600_000, t0 + 10 * day, t0 + 10 * day + 70 * 3_600_000, wo.T_END_MS - 3_600_000], dtype=np.int64)
    # chains (each wick within 24 h of the previous): [t0, t0+1h] | [t0+30h] | [t0+10d, t0+10d+70h? no: 70 h > 24 h -> a new chain] | [t0+10d+70h] | [T_END - 1h]
    rank = np.zeros((lv.NH, 1), np.int16)
    out = wa.chance_rows({"AAA": np.sort(tk)}, rank, {"AAA": 0}, ["AAA"])
    r = out.iloc[0]
    assert r["armed_starts"] == 5                                              # 5 chains
    assert r["obs24"] == 4 and r["obs72"] == 4                                 # the last start has no full 24 h left before 13.11.2026
    assert r["new24"] == 1                                                     # only the chain [t0, t0 + 1 h] has a second wick within 24 h of its start
    assert r["new72"] == 2                                                     # + the start t0 + 30 h?  no: its next wick is 8 days later; the chain of t0+10d: its next is 70 h later -> within 72 h
    assert r["list_starts"] == 0 and r["list_obs24"] == 0
    rank[:, 0] = 5                                                             # on the list at every hour
    out2 = wa.chance_rows({"AAA": np.sort(tk)}, rank, {"AAA": 0}, ["AAA"])
    r2 = out2.iloc[0]
    assert r2["list_starts"] == 5 and r2["list_new24"] == 1 and r2["list_new72"] == 2
    out3 = wa.chance_rows({"AAA": np.sort(tk)}, rank, {"AAA": 0}, ["AAA"], since=t0 + 5 * day)
    assert out3.iloc[0]["armed_starts"] == 3


def test_wick_class_boundaries():
    d = np.array([0.0, 2.0, 2.01, 600.0, 600.01, np.nan])
    assert list(wa.wick_class(d)) == [0, 0, 1, 1, 2, 2]


def make_fills():
    """Two coins; setting ids 0 (base), 1 (ref), 2 .. 25 the live rows (as the module); the headline id 8."""
    rows = []

    def add(sym, k, setting, usd, wc):
        rows.append(dict(sym=sym, k=k, setting=setting, usd=usd, wc=wc))
    for k, (u, wc) in enumerate([(5.0, 0), (-3.0, 2), (4.0, 0), (-20.0, 2)]):
        add("AAA", k, 8, u, wc)
        add("AAA", k, 0, u + 1.0, wc)
    add("AAA", 1, 8, 2.0, 0)                                                 # a second fill in episode 1
    add("BBB", 0, 8, 1.0, 1)
    add("BBB", 0, 1, 0.5, 0)
    add("BBB", 1, 0, -1.0, 2)                                                # BBB has an episode with a base fill only
    for s in (9, 10):
        add("BBB", 0, s, 3.0, 0)
    return pd.DataFrame(rows)


def test_coin_table_rows_and_null():
    F = make_fills()
    chance = pd.DataFrame(dict(coin=["AAA", "BBB"], armed_starts=[2, 1], obs24=[2, 1], new24=[1, 0], obs72=[2, 1], new72=[2, 0], list_starts=[1, 1], list_obs24=[1, 1], list_new24=[1, 0], list_obs72=[1, 1], list_new72=[1, 0]))
    live = [s["id"] for s in S if s["fam"] == "live"]
    T1, det1, ps1 = wa.coin_table(F, len(S), 8, 1, live, np.random.default_rng(7), chance)
    T2, det2, ps2 = wa.coin_table(F, len(S), 8, 1, live, np.random.default_rng(7), chance)
    pd.testing.assert_frame_equal(T1, T2)                                      # the same seed, the same table
    a = T1[T1["coin"] == "AAA"].iloc[0]
    assert a["episodes_headline"] == 4 and a["fills_headline"] == 5 and abs(a["usd_headline"] - (5 - 3 + 2 + 4 - 20)) < 1e-9
    assert a["eps_up"] == 2 and a["eps_down"] == 2 and a["worst_episode"] == -20.0     # episode 1: -3 + 2 = -1 (down); episode 3: -20 (down)
    assert a["n0"] == 3 and abs(a["u0"] - (5 + 2 + 4)) < 1e-9 and a["n2"] == 2 and abs(a["u2"] - (-3 - 20)) < 1e-9
    assert a["fills_base"] == 4 and abs(a["usd_base"] - (6 - 2 + 5 - 19)) < 1e-9
    assert a["null_p5"] <= a["null_p50"] <= a["null_p95"]
    b = T1[T1["coin"] == "BBB"].iloc[0]
    assert b["episodes_any"] == 2 and b["episodes_base"] == 1 and b["episodes_headline"] == 1 and b["fills_ref"] == 1 and abs(b["usd_ref"] - 0.5) < 1e-9
    assert abs(b["worst_fill"] - 1.0) < 1e-9
    assert T1.iloc[0]["coin"] == "AAA"                                         # the coin with >= 5 headline episodes first; here neither has 5, ordered by episodes then name
    cnt = wa.headline_counts(T1)
    assert cnt["coins_h"] == 2 and cnt["up"] == 1 and cnt["down"] == 1 and cnt["at_coins"] == 1 and cnt["far_coins"] == 1
    nc = wa.null_counts(det1)
    d = nc["coins with a headline fill"]
    assert d["coins"] == 2 and d["up_obs"] == 1 and d["up_null"][0] <= d["up_null"][1] <= d["up_null"][2]


def test_null_of_identical_settings_equals_the_observed():
    rows = []
    for k in range(3):
        for s in [s["id"] for s in S if s["fam"] == "live"]:
            rows.append(dict(sym="CCC", k=k, setting=s, usd=2.0, wc=0))
    chance = pd.DataFrame(dict(coin=["CCC"], armed_starts=[1], obs24=[1], new24=[0], obs72=[1], new72=[0], list_starts=[0], list_obs24=[0], list_new24=[0], list_obs72=[0], list_new72=[0]))
    T, det, _ = wa.coin_table(pd.DataFrame(rows), len(S), 8, 1, [s["id"] for s in S if s["fam"] == "live"], np.random.default_rng(1), chance)
    r = T.iloc[0]
    assert r["usd_headline"] == 6.0 and r["null_p5"] == 6.0 and r["null_p50"] == 6.0 and r["null_p95"] == 6.0 and r["null_share_ge"] == 1.0
