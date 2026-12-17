"""Tests of wick_only.py / wick_kernel.py / wick_only_agg.py (v2): the settings table (5 exit rules x 11 rows + the base), the kernel copy against `levers.machines2`, the live target (re-pegged, never frozen), the fade exit,
the Kaplan-Meier time-out (censoring, minimum, walk-forward), the moving statistic (only prints before the second), the gate mask, the live rungs at multiples of the LIVE sigma, the frozen variant only, the chance rows,
the wick classes and the per-coin tables with their null. Run on srv: `cd /data/tk1125/code-wo2 && /data/tk592/venv/bin/python -m pytest test_wick_only.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import levers as lv
import wick_only as wo
import wick_kernel as wk
import wick_only_agg as wa
from test_coin_fit import make_tape, random_tape, DIP

S = wo.SETTINGS


def test_settings_table():
    NB = wo.NB
    assert len(S) == 1 + 5 * NB == 56
    assert [s["id"] for s in S] == list(range(len(S)))
    assert len({s["name"] for s in S}) == len(S)
    assert S[0]["fam"] == "base" and S[0]["lad"] == ("known", (0, 1, 2, 3, 4)) and S[0]["gate"] is None and S[0]["exit"] == -1
    assert list(S[0]["prm"]) == list(lv.BASE_P) and S[0]["fs"] == lv.FS_BASE                  # the reconcile row: frozen target, 600-s exit, the old convention
    for e in range(5):
        blk = [s for s in S if s["exit"] == e]
        assert len(blk) == NB and [s["id"] for s in blk] == list(range(wo.sid(e, 0), wo.sid(e, 0) + NB))
        assert [s["fam"] for s in blk] == ["ref"] + ["control"] * 2 + ["live"] * 8
        assert [s["k"] for s in blk] == list(range(NB))
        assert all(s["twin"] == wo.sid(0, s["k"]) for s in blk)                                 # the Kaplan-Meier history of a row is the same row under rule a
        assert all(s["prm"][lv.P_LIVE] == 1 and s["prm"][lv.P_NEW] == 1 and s["prm"][lv.P_TIMEOUT] == wo.NO_TIMEOUT and s["prm"][lv.P_LAT] == 4.0 for s in blk)   # live target, no clock
        assert all(s["fs"] == (1.0,) * 4 for s in blk)
        h = S[wo.headline_id(e)]
        assert h["fam"] == "live" and h["lad"] == ("live", (40.0, 55.0, 80.0)) and h["gate"] == ("live", 1, 1.5) and h["exit"] == e
    assert [s["kind"] for s in S if s["fam"] == "ref"] == ["none", "km", "km", "sig", "rng"]
    assert [s["q"] for s in S if s["fam"] == "ref"] == [None, 0.75, 0.9, None, None]
    live = [s for s in S if s["fam"] == "live" and s["exit"] == 0]
    assert {s["lad"][1] for s in live} == {(40.0, 55.0, 80.0), (55.0, 80.0)}
    assert {s["gate"][2] for s in live if s["gate"][1] == 1} == {1.5, 5.0} and {s["gate"][2] for s in live if s["gate"][1] == 10} == {8.0, 20.0}
    assert S[wo.sid(0, 0)]["gate"] == ("ref", 1, 0.5) and S[wo.sid(0, 0)]["lad"] == ("known", (2, 3, 4))
    assert all(s["gate"] is None for s in S if s["fam"] == "control") and all(s["gate"][0] == "live" for s in S if s["fam"] == "live")     # the live rows never use the coin's own earlier bursts
    assert wo.block_ids(2, "live") == list(range(wo.sid(2, 3), wo.sid(2, 3) + 8))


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


def one_setting(lad, gate=None, ex=0, prm=None):
    k = wo.EXITS[ex]
    return dict(id=0, name="t", fam="live", lad=("live", lad), gate=gate, exit=ex, k=3, kind=k[1], q=k[2], prm=wo._prm() if prm is None else prm, fs=(1.0,) * 4, twin=0)


def run_one(t, p, settings, vf=0, sel=None, kref=np.nan, ladder=None, to_ms=None):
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
    rows, arm, cache = wo.run_window(t, p, cn, i0, i1, w0, y, c, sg, sel, ladder, 0.01, vf, kref, r1, r10, buf, settings, to_ms)
    return rows, arm, y, c, sg


def test_live_rung_rests_at_a_multiple_of_the_live_sigma():
    t, p = make_tape(DIP)
    rows, arm, y, c, sg = run_one(t, p, [one_setting((100.0,))])
    assert len(rows) == 1
    r = rows[0]                                                                # setting, vid, sd, rung, d_sig, t_in, p_in, t_out, p_out, how, net, level, centre
    assert r[0] == 0 and r[1] == 0 and r[2] == 1 and r[3] == 0 and r[4] == 100.0
    assert r[5] == 3_600_000 and abs(r[11] - 98.0) < 1e-9                      # sigma 0.02 (the 2-bps floor of 100) -> 100 sigma = 2.00 below the centre 100.00
    assert abs(r[8] - 100.0) <= 0.011 and r[9] == 0                            # the maker exit at the LIVE centre (within a tick of 100.00: the centre moved a hair toward the dip)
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


def _rand_window(seed):
    t, p = random_tape(seed)
    w0 = int(t[0] // 1000) * 1000
    ns = int((t[-1] - w0) // 1000) - 700
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    i0 = int(np.searchsorted(t, w0 + 1_000_000))
    i1 = int(np.searchsorted(t, w0 + ns * 1000 - 100_000))
    cn = np.concatenate([[0.0], np.cumsum(np.ones(len(t)))])
    return t, p, w0, ns, y, c, sg, i0, i1, cn


def test_only_the_frozen_variant_is_run_and_the_kernel_copy_equals_machines2():
    t, p, w0, ns, y, c, sg, i0, i1, cn = _rand_window(1)
    ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
    sel = np.ones(ns + 1, np.int8)
    r1, r10 = wo.move_ranges(t, p, w0, ns + 1)
    send, smin, smax = lv.second_arrays(t, p, w0, 4.0, len(c))
    nofade = np.full(len(c), np.nan)
    prms = [lv.BASE_P, tuple(wo._prm(0.0, 0.0, 600_000.0)), tuple(wo._prm(1.0, 1.0, 30_000.0)), tuple(wo._prm(1.0, 1.0, 3_000.0)), tuple(wo._prm(0.0, 1.0, 5_000.0)), tuple(wo._prm(1.0, 0.0, 20_000.0))]
    nrows = 0
    for vf in range(4):
        for prm in prms:
            prm = np.array(prm, dtype=np.float64)
            st = [dict(S[0], prm=prm, fs=lv.FS_BASE)]
            buf = np.zeros((20000, 11))
            rows, _, _ = wo.run_window(t, p, cn, i0, i1, w0, y, c, sg, sel, ladder, 0.01, vf, np.nan, r1, r10, buf, st)
            send2, smin2, smax2 = send, smin, smax
            out = np.zeros((20000, 11))
            mode, fi = wo.VARIANT[vf]
            n = lv.machines2(t, p, cn, i0, i1, w0, y, c, sg, sel, np.zeros(len(c), np.int8), send2, smin2, smax2, ladder, 0.01, mode, lv.FS_BASE[fi], 0.0, 0, vf, prm, out, 0)
            assert n == len(rows)
            nrows += n
            if n:
                assert set(rows[:, 1]) == {float(vf)}                          # the variant column = the frozen variant, no other
                assert np.array_equal(rows[:, 3], out[:n, 2]) and np.array_equal(rows[:, 10], out[:n, 8]) and np.array_equal(rows[:, 9], out[:n, 7])   # rung, net bps, how: equal to the kernel's
                assert np.array_equal(rows[:, 5], out[:n, 3]) and np.array_equal(rows[:, 7], out[:n, 5])
    assert nrows > 40


def test_known_rung_subset_maps_back_to_the_ladder_index():
    t, p = random_tape(2)
    w0 = int(t[0] // 1000) * 1000
    ns = int((t[-1] - w0) // 1000) - 700
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    i0 = int(np.searchsorted(t, w0 + 1_000_000))
    i1 = int(np.searchsorted(t, w0 + ns * 1000 - 100_000))
    cn = np.concatenate([[0.0], np.cumsum(np.ones(len(t)))])
    ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
    st = [dict(S[0], lad=("known", (3, 4)))]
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
    """Two coins; setting ids 0 (base), 1 (ref of rule a), 4 .. 11 the live rows of rule a (as the module); the headline id 4."""
    rows = []

    def add(sym, k, setting, usd, wc):
        rows.append(dict(sym=sym, k=k, setting=setting, usd=usd, wc=wc))
    for k, (u, wc) in enumerate([(5.0, 0), (-3.0, 2), (4.0, 0), (-20.0, 2)]):
        add("AAA", k, 4, u, wc)
        add("AAA", k, 0, u + 1.0, wc)
    add("AAA", 1, 4, 2.0, 0)                                                 # a second fill in episode 1
    add("BBB", 0, 4, 1.0, 1)
    add("BBB", 0, 1, 0.5, 0)
    add("BBB", 1, 0, -1.0, 2)                                                # BBB has an episode with a base fill only
    for s in (5, 6):
        add("BBB", 0, s, 3.0, 0)
    return pd.DataFrame(rows)


def test_coin_table_rows_and_null():
    F = make_fills()
    chance = pd.DataFrame(dict(coin=["AAA", "BBB"], armed_starts=[2, 1], obs24=[2, 1], new24=[1, 0], obs72=[2, 1], new72=[2, 0], list_starts=[1, 1], list_obs24=[1, 1], list_new24=[1, 0], list_obs72=[1, 1], list_new72=[1, 0]))
    live = wo.block_ids(0, "live")
    assert live == list(range(4, 12))
    T1, det1, ps1 = wa.coin_table(F, len(S), 4, 1, live, np.random.default_rng(7), chance)
    T2, det2, ps2 = wa.coin_table(F, len(S), 4, 1, live, np.random.default_rng(7), chance)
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
        for s in wo.block_ids(0, "live"):
            rows.append(dict(sym="CCC", k=k, setting=s, usd=2.0, wc=0))
    chance = pd.DataFrame(dict(coin=["CCC"], armed_starts=[1], obs24=[1], new24=[0], obs72=[1], new72=[0], list_starts=[0], list_obs24=[0], list_new24=[0], list_obs72=[0], list_new72=[0]))
    T, det, _ = wa.coin_table(pd.DataFrame(rows), len(S), 4, 1, wo.block_ids(0, "live"), np.random.default_rng(1), chance)
    r = T.iloc[0]
    assert r["usd_headline"] == 6.0 and r["null_p5"] == 6.0 and r["null_p50"] == 6.0 and r["null_p95"] == 6.0 and r["null_share_ge"] == 1.0


def test_empty_draw_is_not_a_beat_of_a_losing_base():
    """A coin whose base lost money: a draw that does not fill (no live row of its episode traded, $ 0) is no beat of the base; the headline always has a fill (the verifier's RETURN, 17.12.2026)."""
    k = wo.block_ids(0, "live")
    rows = [dict(sym="LOSE", k=0, setting=0, usd=-5.0, wc=0), dict(sym="LOSE", k=0, setting=4, usd=2.0, wc=0)]     # one episode: base -5, headline row +2, no other live row traded
    chance = pd.DataFrame(dict(coin=["LOSE"], armed_starts=[1], obs24=[1], new24=[0], obs72=[1], new72=[0], list_starts=[0], list_obs24=[0], list_new24=[0], list_obs72=[0], list_new72=[0]))
    T, det, _ = wa.coin_table(pd.DataFrame(rows), len(S), 4, 1, k, np.random.default_rng(3), chance)
    tot, u, base, tr, nfd = det["LOSE"]
    assert tr and u == 2.0 and base == -5.0
    assert ((nfd > 0) == (tot != 0.0)).all()                                          # a draw fills exactly when its $ is not 0 here
    share = float((nfd > 0).mean())
    assert 0.0 < share < 0.4 and abs(T.iloc[0]["null_share_fills"] - share) < 1e-12   # 1 of the 8 live rows fills: about 1 draw of 8, not all
    d = wa.null_counts(det)["coins with a headline fill"]
    assert d["beat_obs"] == 1                                                         # 2 > -5 and it fills
    assert d["beat_null"][1] == 0.0                                                   # the median draw is empty -> no beat (the old count gave 1 here: 0 > -5)
    assert d["beat_draws_ge"] == int((nfd > 0).sum())                                 # a draw reaches the observed 1 only when it fills (any fill here is +2 > -5)


def test_null_counts_empty_draws_by_hand():
    """Hand-made det: two coins with a headline fill, base -5 and +1; draws 0 / 0 / 3 (the first two empty). Beat counts per draw: coin 1 only when it fills; coin 2 (base +1): 3 > 1 only."""
    n = wa.N_DRAWS
    tot1 = np.zeros(n)
    tot1[:10] = 3.0
    nf1 = np.zeros(n, int)
    nf1[:10] = 1
    tot2 = np.zeros(n)
    tot2[:10] = 3.0
    nf2 = np.zeros(n, int)
    nf2[:10] = 1
    det = {"A": (tot1, 2.0, -5.0, True, nf1), "B": (tot2, 4.0, 1.0, True, nf2), "C": (np.zeros(n), 0.0, -5.0, False, np.zeros(n, int))}
    out = wa.null_counts(det)
    h = out["coins with a headline fill"]
    assert h["coins"] == 2 and h["beat_obs"] == 2 and h["beat_null"] == (0.0, 0.0, 0.0) and h["beat_draws_ge"] == 10     # 10 of 1000 draws fill on both coins (count 2), 990 are empty (count 0)
    a = out["all coins in the table"]
    assert a["coins"] == 3 and a["beat_obs"] == 2                                     # coin C has no headline fill: not a beat although 0 > -5
    assert a["beat_null"][2] == 0.0                                                   # the empty draws of C add nothing


# ---------------------------------------------------------------------------------------------- v2: the kernel exits, the reasons
def _exit_path(prices):
    """Prints every 100 ms from t = 0: prices = [(t_from_ms, price), ...] sorted, flat between."""
    t = np.arange(0, 20_000, 100, dtype=np.int64)
    p = np.full(len(t), prices[0][1])
    for tf, pr in prices:
        p[t >= tf] = pr
    return t, p


def _exit(t, p, ie, tgt, live, gcv, timeout=1e15, tlat=1, fstat=None, fref=None, f=1.0, lref=99.0):
    fs = np.full(len(gcv), np.nan) if fstat is None else fstat
    fr = np.full(len(gcv), np.nan) if fref is None else fref
    kx, xp, how, net = wk.exit_trade3(t, p, len(t), ie, 99.0, tgt, 1.0, 1.4, 0.01, 4.0, timeout, live, f, lref, gcv, 0, tlat, fs, fr)
    return int(t[kx]), xp, how, net


def test_live_target_follows_the_centre_the_frozen_one_does_not():
    t, p = _exit_path([(0, 99.0), (3_000, 100.4), (8_000, 101.6)])
    gcv = np.where(np.arange(30) >= 1, 101.0, 100.0)                           # the live centre goes to 101.00 from the second 1
    assert _exit(t, p, 10, 100.0, 0, gcv)[:3] == (3_000, 100.0, 0)               # frozen at the fill-moment centre 100.00: the print 100.40 fills it
    tx, xp, how, net = _exit(t, p, 10, 100.0, 1, gcv)
    assert (tx, xp, how) == (8_000, 101.0, 0)                                  # live: re-pegged to 101.00, filled only when the price is through 101.00 (101.60)
    assert abs(net - ((101.0 / 99.0 - 1) * 1e4 - 2.8)) < 1e-6


def test_no_time_out_holds_and_the_clock_closes_as_a_taker():
    t, p = _exit_path([(0, 99.0), (3_000, 98.0)])                              # the price never comes back
    gcv = np.full(30, 100.0)
    tx, xp, how, net = _exit(t, p, 10, 100.0, 1, gcv)
    assert how == 3 and tx == int(t[-1])                                       # no time-out: held to the end of the tape (a mark, how 3)
    tx, xp, how, net = _exit(t, p, 10, 100.0, 1, gcv, timeout=2_000.0)
    assert how == 2 and tx == 3_100 and xp == 98.0                             # the order is sent at te + 2 000 = 3 000, arrives 4 ms later: the first print at or after 3 004


def test_fade_exit_first_print_of_a_later_second_and_target_first():
    t, p = _exit_path([(0, 99.0), (3_000, 100.4)])
    gcv = np.full(30, 101.0)                                                   # the target 101.00 is not reached
    fstat = np.full(30, 5.0)
    fstat[6:] = 1.0
    fref = np.full(30, 2.0)
    tx, xp, how, net = _exit(t, p, 10, 100.0, 1, gcv, fstat=fstat, fref=fref)
    assert how == 6 and tx == 6_100 and xp == 100.4                           # second 6 = prints from 6 004: the fade closes as a taker at the first print of that second
    fs2 = np.full(30, 5.0)
    fs2[0] = 1.0                                                              # the fill's own second never fires (s > s_fill)
    assert _exit(t, p, 10, 100.0, 1, gcv, fstat=fs2, fref=fref)[2] == 3        # never fades: held to the end of the tape
    fs3 = fstat.copy()
    fs3[6] = np.nan
    fs3[7:] = np.nan
    assert _exit(t, p, 10, 100.0, 1, gcv, fstat=fs3, fref=fref)[2] == 3         # an unknown statistic never fires
    assert _exit(t, p, 10, 100.0, 1, gcv, fstat=fstat, fref=np.full(30, np.nan))[2] == 3   # an unknown reference = no rule
    t2, p2 = _exit_path([(0, 99.0), (3_000, 100.4), (6_100, 101.6)])           # the print that makes the fade true is also through the target: the maker fill wins
    tx, xp, how, net = _exit(t2, p2, 10, 100.0, 1, gcv, fstat=fstat, fref=fref)
    assert how == 0 and tx == 6_100 and xp == 101.0


def test_km_quantile():
    u = np.arange(1.0, 11.0)
    ev = np.ones(10, bool)
    assert wo.km_quantile(u, ev, 0.9) == 9.0 and wo.km_quantile(u, ev, 0.75) == 8.0 and wo.km_quantile(u, ev, 0.5) == 5.0
    ev2 = ev.copy()
    ev2[7:] = False                                                           # the last three are censored: the curve stops at S = 0.7 -> p90 / p75 are not measured
    assert wo.km_quantile(u, ev2, 0.9) != wo.km_quantile(u, ev2, 0.9) and wo.km_quantile(u, ev2, 0.75) != wo.km_quantile(u, ev2, 0.75)
    assert wo.km_quantile(u, ev2, 0.3) == 3.0
    assert wo.km_quantile(u[:4], np.ones(4, bool), 0.5) != wo.km_quantile(u[:4], np.ones(4, bool), 0.5)     # fewer than 5 events: no rule
    # censoring early shifts the curve: with the two first fills censored the p50 of the rest is later than without them
    ev3 = np.ones(10, bool)
    ev3[:2] = False
    assert wo.km_quantile(u, ev3, 0.5) >= 5.0
    assert wo.km_quantile(np.zeros(0), np.zeros(0, bool), 0.9) != wo.km_quantile(np.zeros(0), np.zeros(0, bool), 0.9)


def test_own_timeout_is_walk_forward_censored_and_floored():
    t_in = np.array([0, 1_000, 2_000, 3_000, 4_000, 5_000, 6_000, 7_000, 8_000, 9_000], float) * 1000.0
    dur = np.array([1, 2, 3, 4, 5, 6, 7, 8, 9, 10], float) * 1000.0
    t_out = t_in + dur
    how = np.zeros(10)
    D = 100_000_000.0                                                         # every fill is over by D
    tq, nh, ne = wo.own_timeout(t_in, t_out, how, D, 0.9)
    assert tq == 9_000.0 and nh == 10 and ne == 10
    D2 = t_out[4]                                                             # at the exit of fill 4: fills 5.. are not entered yet in time? entered after D2 are excluded; fill 4 itself closes AT D2 (an event)
    tq2, nh2, ne2 = wo.own_timeout(t_in, t_out, how, D2, 0.5)
    assert nh2 == int((t_in < D2).sum()) and ne2 <= nh2
    open_how = how.copy()
    open_how[9] = 3                                                           # closed by the end of the tape: censored, not an event
    assert wo.own_timeout(t_in, t_out, open_how, D, 0.9)[2] == 9
    tq3, _, _ = wo.own_timeout(np.arange(5, dtype=float) * 1e6, np.arange(5, dtype=float) * 1e6 + 5.0, np.ones(5), 1e9, 0.9)
    assert tq3 == 1000.0                                                      # the floor of 1 s (the holding times are 5 ms)
    assert wo.own_timeout(np.zeros(0), np.zeros(0), np.zeros(0), 1e9, 0.9)[0] != wo.own_timeout(np.zeros(0), np.zeros(0), np.zeros(0), 1e9, 0.9)[0]


def test_fade_arrays_rolling_reference_known_at_the_second():
    sg = np.array([np.nan] * 5 + [3.0, 2.0, 4.0, 1.0, 5.0])
    r10 = np.zeros(10)
    fstat, fref = wo.fade_arrays("sig", sg, r10)
    assert fref[5] == 3.0 and fref[6] == 2.0 and fref[7] == 2.0 and fref[8] == 1.0 and fref[9] == 1.0     # the lowest sigma up to and including the second, never a later one
    assert fref[0] != fref[0] and np.array_equal(fstat[5:], sg[5:])
    sg2 = np.full(2000, 2.0)
    r2 = np.arange(2000, dtype=float) % 7
    fstat2, fref2 = wo.fade_arrays("rng", sg2, r2)
    assert fref2[100] != fref2[100] and fref2[400] == np.median(r2[:401] / 2.0) and abs(fstat2[10] - r2[10] / 2.0) < 1e-12       # the median needs 300 values


def test_run_window_km_uses_the_window_timeout_and_none_means_no_clock():
    t, p = make_tape([(3_600_000, 97.0)] + [(3_600_300 + 1_000 * k, 96.0) for k in range(10)])      # the dip never comes back
    st = one_setting((100.0,), ex=1)
    rows_none, *_ = run_one(t, p, [st])                                            # no entry in to_ms: no time-out
    assert len(rows_none) == 1 and rows_none[0][9] == 3
    rows_nan, *_ = run_one(t, p, [st], to_ms={0: np.nan})                          # the quantile not measured: no time-out either
    assert len(rows_nan) == 1 and rows_nan[0][9] == 3
    rows_to, *_ = run_one(t, p, [st], to_ms={0: 2_000.0})
    assert len(rows_to) == 1 and rows_to[0][9] == 2 and rows_to[0][7] == 3_602_300     # the order is sent at 3 602 000, arrives at 3 602 004: the first print after is 3 602 300
    rows_a, *_ = run_one(t, p, [one_setting((100.0,), ex=0)], to_ms={0: 2_000.0})   # rule a ignores a time-out
    assert rows_a[0][9] == 3
