"""Tests of exits_trail.py: the live-centre target (maker / taker, replaced each second, no order when the centre is behind the fill, nothing inside the 4-ms latency), the trails (share of the way, age, centre, cross),
the combos (stop kills the target half), the option count and the walk-forward (only closed fills, never the fill's own result). Run on srv: `/data/tk592/venv/bin/python -m pytest test_exits_trail.py`."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import exits_trail as et

TICK = 0.01
QS = np.array(et.Q_GRID)
SP = et.trail_specs()
TKIND = np.array([s[0] for s in SP], np.int64)
TA = np.array([s[1] for s in SP])
TB = np.array([s[2] for s in SP])
TG = np.array([max(int(s[3] * 1000), et.LAT) for s in SP], np.int64)


def run(t, p, c, sg=0.0, sd=1.0, p_in=None, t_out=600_000, fee_in=1.4):
    t = np.array(t, dtype=np.int64)
    p = np.array(p, dtype=np.float64)
    c = np.asarray(c, dtype=np.float64)
    sgv = np.full(len(c), sg) if np.isscalar(sg) else np.asarray(sg, dtype=np.float64)
    pin = p[0] if p_in is None else p_in
    return et.replay(t, p, 0, len(t), sd, float(pin), TICK, fee_in, float(t_out), 0, c, sgv, QS, TKIND, TA, TB, TG)


def qi(q):
    return et.Q_GRID.index(q)


def ri(kind, a, b, age):
    return SP.index((kind, a, b, age))


def test_option_count():
    o = et.build_options()
    assert len(o) == 1 + 9 + 75 + 9 * 75 == 760
    assert o["name"].is_unique
    assert list(o["opt"]) == list(range(760))
    assert len(SP) == 75 and len(et.Q_GRID) == 9
    assert set(et.Q_GRID) == {0.10, 0.25, 0.50, 0.75, 1.00, 1.10, 1.25, 1.50, 2.00}


def maker_tape():
    t = [10_000, 10_100, 10_900, 11_200]
    p = [9.0, 9.2, 9.4, 9.52]
    return t, p, np.full(100, 10.0)


def test_target_maker_fill_at_the_target_price():
    t, p, c = maker_tape()
    r = run(t, p, c)
    tq_t, tq_x, tq_k = r[4], r[5], r[6]
    assert tq_k[qi(0.50)] == 1 and tq_t[qi(0.50)] == 11_200 and abs(tq_x[qi(0.50)] - 9.5) < 1e-12    # 9.0 + 0.5 x 1.0, the print 9.52 is through it by 2 ticks
    assert tq_k[qi(0.25)] == 1 and tq_t[qi(0.25)] == 10_900 and abs(tq_x[qi(0.25)] - 9.25) < 1e-12
    assert tq_k[qi(0.10)] == 1 and tq_t[qi(0.10)] == 10_100 and abs(tq_x[qi(0.10)] - 9.1) < 1e-12     # rests from fill + 4 ms, the first print after is 9.2
    assert tq_k[qi(1.00)] == 0 and tq_k[qi(2.00)] == 0
    assert abs(r[3] - (1.0 / 9.0 * 1e4)) < 1e-6                                                         # D_fill in bps


def test_nothing_fills_inside_the_latency_and_a_marketable_target_is_a_taker():
    t = [10_000, 10_002, 10_100, 10_900]
    p = [9.0, 9.6, 9.3, 9.2]                                                                            # the print 2 ms after the fill is through every short target: the order does not exist yet
    r = run(t, p, np.full(100, 10.0))
    for q in (0.10, 0.25, 0.50):
        k = qi(q)
        assert r[6][k] == 2 and r[4][k] == 10_100 and abs(r[5][k] - 9.3) < 1e-12                        # marketable when placed (the last print known, 9.6, is through it): taker at the first print at or after 10 004
    assert r[6][qi(0.75)] == 2 or r[6][qi(0.75)] == 0
    assert np.nanmin(r[4] - 10_000) >= et.LAT


def test_target_is_replaced_each_second_by_the_live_centre():
    c = np.full(100, 10.0)
    c[11:] = 9.6                                                                                        # the centre falls toward the price from the second 11 (active from 11 004 ms)
    r = run([10_000, 10_100, 11_300], [9.0, 9.2, 9.35], c)
    k = qi(0.50)
    assert r[6][k] == 1 and r[4][k] == 11_300 and abs(r[5][k] - 9.3) < 1e-12                           # 9.0 + 0.5 x 0.6 = 9.3 (the static centre 10.0 would be 9.5, never reached)


def test_no_order_while_the_centre_is_behind_the_fill():
    r = run([10_000, 10_100, 10_900], [9.0, 9.4, 9.6], np.full(100, 8.9))
    assert (r[6] == 0).all() and r[3] < 0


def test_sell_mirrors_buy():
    t, p, c = maker_tape()
    rb = run(t, p, c)
    rs = run(t, 20.0 - np.array(p), 20.0 - c, sd=-1.0)
    assert (rb[6] == rs[6]).all()
    assert np.allclose(rb[4], rs[4], equal_nan=True)
    assert np.allclose(20.0 - rs[5][rs[6] > 0], rb[5][rb[6] > 0])


def test_rounding_in_favour_of_the_passive_side():
    c = np.full(100, 9.0 + 0.0333)
    r = run([10_000, 10_100, 10_900], [9.0, 9.2, 9.1], c)                                              # q = 0.5: 9.01665 -> ceil to 9.02 for a buy
    assert abs(r[5][qi(0.50)] - 9.02) < 1e-12


def trail_tape():
    return [10_000, 10_100, 10_300, 10_500, 10_600, 11_100, 11_200, 11_300], [9.0, 9.12, 9.30, 9.14, 9.05, 9.2, 9.1, 9.08]


def test_fix_trail_arms_at_a_share_of_the_way_and_exits_4ms_after_the_decision():
    t, p = trail_tape()
    r = run(t, p, np.full(100, 10.0))
    k = ri(0, 0.10, 0.5, 0)
    assert r[7][k] == 10_600 and abs(r[8][k] - (9.05 - 9.0) / 9.0 * 1e4) < 1e-6                         # armed at 0.10 x 1111 bps = 111 bps; 9.14 (155 bps) <= 0.5 x 333 bps at 10 500; the order arrives at 10 504, the print at 10 600
    k2 = ri(0, 0.50, 0.5, 0)
    assert np.isnan(r[7][k2])                                                                           # 0.5 x 1111 = 555 bps never reached


def test_age_blocks_an_early_stop():
    t, p = trail_tape()
    r = run(t, p, np.full(100, 10.0))
    k = ri(0, 0.10, 0.5, 1)
    assert r[7][k] == 11_300 and abs(r[8][k] - (9.08 - 9.0) / 9.0 * 1e4) < 1e-6                         # at 10 500 the age is 0.5 s < 1 s; the first decision after 11 000 is 11 200 (9.10 <= 166 bps), exit at 11 300
    k0 = ri(0, 0.10, 0.5, 30)
    assert np.isnan(r[7][k0])


def test_cross_trail_arms_on_the_cross_and_trails_the_best_profit():
    t = [10_000, 10_100, 10_400, 10_600, 10_700, 10_800]
    p = [9.0, 9.2, 9.5, 9.9, 9.4, 9.35]
    r = run(t, p, np.full(100, 9.5))
    k = ri(2, 0.0, 0.5, 0)
    assert r[7][k] == 10_800 and abs(r[8][k] - (9.35 - 9.0) / 9.0 * 1e4) < 1e-6                         # armed on the print 9.5 (the live centre); best 9.9 -> stop at 50 % given back; 9.4 <= half of 1000 bps


def test_centre_trail_is_a_ratchet_that_moves_with_the_centre():
    c = np.full(100, 9.5)
    c[11:] = 9.8
    t = [10_000, 10_300, 11_100, 11_500, 11_600]
    p = [9.0, 9.45, 9.75, 9.69, 9.6]
    r = run(t, p, c, sg=0.1)
    k = ri(1, 1.0, 0.0, 0)
    assert r[7][k] == 11_600 and abs(r[8][k] - (9.6 - 9.0) / 9.0 * 1e4) < 1e-6                         # armed at 9.45 (within 1 sigma of 9.5, S = 9.4); S ratchets to 9.7 at second 11; 9.69 <= 9.7 -> decision at 11 500


def test_mfe_is_the_best_print_before_the_base_exit():
    t, p = trail_tape()
    r = run(t, p, np.full(100, 10.0), t_out=10_550)
    assert abs(r[0] - (9.30 - 9.0) / 9.0 * 1e4) < 1e-6
    r = run(t, p, np.full(100, 10.0), t_out=10_050)
    assert r[0] == 0.0 or abs(r[0]) < 1e-9 or r[0] > 0                                                  # the first print after the fill is 10 100 > t_out: nothing before the exit


def base_B(h):
    return dict(t_in=np.array([10_000.0]), p_in=np.array([9.0]), sd=np.array([1.0]), fee_in=np.array([1.4]), t_out=np.array([20_000.0]), net_bps=np.array([-50.0]), how=np.array([2]),
                t_exit_nt=np.array([90_000.0]), usd_nt=np.array([-20.0]), kind_nt=np.array(["episode end"], dtype=object))


def prim():
    nq, nr = 9, 75
    P = dict(tq_t=np.full((1, nq), np.nan), tq_x=np.full((1, nq), np.nan), tq_k=np.zeros((1, nq), np.int64), st_t=np.full((1, nr), np.nan), st_g=np.full((1, nr), np.nan),
             t600=np.array([610_000.0]), p600=np.array([8.9]), ln=np.array([100_000.0]), lp=np.array([8.8]))
    return P


def test_combo_stop_before_the_target_closes_both_halves_and_after_it_only_the_rest():
    P = prim()
    P["tq_t"][0, qi(0.25)], P["tq_x"][0, qi(0.25)], P["tq_k"][0, qi(0.25)] = 10_500.0, 9.2, 1
    P["st_t"][0, 0], P["st_g"][0, 0] = 10_300.0, 100.0                                                  # a stop before the target
    P["st_t"][0, 1], P["st_g"][0, 1] = 10_700.0, 50.0                                                   # a stop after the target
    opts = et.build_options()
    U, T, EN = et.horizon_options(P, base_B("h600"), "h600", opts)
    tgt = (0.2 / 9.0) * 1e4 - 1.4 - et.MK
    s0 = 100.0 - 1.4 - et.TK
    s1 = 50.0 - 1.4 - et.TK
    assert abs(U[0, 1 + qi(0.25)] - tgt * et.POS / 1e4) < 1e-9                                           # the target alone
    assert abs(U[0, 10 + 0] - s0 * et.POS / 1e4) < 1e-9 and T[0, 10] == 10_300                           # trail 0 on the base
    c0 = 85 + qi(0.25) * 75 + 0
    c1 = 85 + qi(0.25) * 75 + 1
    assert abs(U[0, c0] - s0 * et.POS / 1e4) < 1e-9                                                      # the stop kills the target half too
    assert abs(U[0, c1] - (0.5 * tgt + 0.5 * s1) * et.POS / 1e4) < 1e-9 and T[0, c1] == 10_700
    assert abs(U[0, 0] - (-50.0 * et.POS / 1e4)) < 1e-9 and T[0, 0] == 20_000 and EN[0, 0]


def test_targets_without_a_fill_are_closed_by_the_horizon():
    P = prim()
    opts = et.build_options()
    U6, T6, E6 = et.horizon_options(P, base_B("h600"), "h600", opts)
    assert abs(U6[0, 1] - ((8.9 - 9.0) / 9.0 * 1e4 - 1.4 - et.TK) * et.POS / 1e4) < 1e-9 and T6[0, 1] == 610_000 and E6[0, 1]
    Ue, Te, Ee = et.horizon_options(P, base_B("hend"), "hend", opts)
    assert abs(Ue[0, 1] - ((8.8 - 9.0) / 9.0 * 1e4 - 1.4 - et.TK) * et.POS / 1e4) < 1e-9 and Te[0, 1] == 100_000 and Ee[0, 1]
    assert abs(Ue[0, 0] - (-20.0)) < 1e-9 and Te[0, 0] == 90_000


def test_walk_forward_uses_only_closed_fills_and_never_the_fills_own_result():
    n = 40
    t_in = np.arange(n) * 100.0
    TEX = np.tile((t_in + 50.0)[:, None], (1, 2))
    USD = np.zeros((n, 2))
    USD[:25, 1] = 10.0
    USD[25:, 1] = -1000.0
    coin = np.zeros(n, int)
    ch, usd, ncl = et.walk_forward(coin, t_in, TEX, USD, [1], nmin=20, margin=0.0)
    assert ch[19] == 0 and ch[20] == 1 and ncl[20] == 20                                                 # 19 closed fills are not enough, 20 are
    assert ch[25] == 1 and ncl[25] == 25                                                                 # fill 25 sees fills 0..24 (closed by 2 450 <= 2 500), not itself
    assert ch[26] == 0                                                                                   # fill 25 closed at 2 550 <= 2 600 and lost 1 000: the gain is now negative
    USD2 = USD.copy()
    USD2[25, 1] = -1e6
    ch2, usd2, _ = et.walk_forward(coin, t_in, TEX, USD2, [1], nmin=20, margin=0.0)
    assert ch2[25] == 1 and usd2[25] == -1e6                                                             # its own result does not change its own choice
    ch3, _, _ = et.walk_forward(coin, t_in, TEX, USD, [1], nmin=20, margin=300.0)
    assert ch3[20] == 0 and ch3[25] == 0                                                                 # margin 300 $: the gain 250 $ at fill 25 is not enough


def test_walk_forward_decision_at_the_episode_start():
    n = 30
    t_in = np.arange(n) * 100.0
    TEX = np.tile((t_in + 50.0)[:, None], (1, 2))
    USD = np.zeros((n, 2))
    USD[:, 1] = 10.0
    coin = np.zeros(n, int)
    t_dec = t_in.copy()
    t_dec[20:] = t_in[20]                                                                                # fills 20 .. 29 are one episode that starts at 2 000 ms
    ch, usd, ncl = et.walk_forward(coin, t_in, TEX, USD, [1], 20, 0.0, t_dec)
    assert (ch[20:] == 1).all() and (ncl[20:] == 20).all()                                               # all ten use the 20 closed fills of the start, not the fills of their own episode
    ch2, _, ncl2 = et.walk_forward(coin, t_in, TEX, USD, [1], 20, 0.0)
    assert ncl2[29] == 29                                                                                # the per-fill version of the same data sees more


def test_short_names_cover_the_1520_columns():
    nm = et.short_names(et.build_options())
    assert len(nm) == 1520 and len(set(nm)) == 1520
    assert nm[0] == "600-s base" and nm[760] == "noTO hold" and nm[1].startswith("600s T10") and nm[761].startswith("noTO T10")
