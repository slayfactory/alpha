"""Tests of breaks.py: the features and the cut exit on a hand-built tape, the base exit that comes first, the own-profile checkpoints, the first firing checkpoint, the rule family, the walk-forward (no look-ahead, the minimum history),
the random cut, the vessel split."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import breaks as bk


def tape():
    # before the fill: a 10.2 print and a 10.0 print; the fill print at 100_000 (10.0, a buy fill); after: 9.9 (a taker sell), 9.95 (a taker buy), 10.05, then 10.5
    t = np.array([99_200, 99_900, 100_000, 100_500, 101_000, 101_500, 104_000], dtype=np.int64)
    p = np.array([10.2, 10.0, 10.0, 9.9, 9.95, 10.05, 10.5])
    nv = np.array([100.0, 100.0, 50.0, 10.0, 20.0, 5.0, 7.0])
    tb = np.array([False, False, False, False, True, True, True])
    return t, p, nv, tb


def feats(t_out=700_000.0, a=(0.5, 1.0, 5.0)):
    t, p, nv, tb = tape()
    return bk.fill_features(t, p, nv, tb, 100_000.0, t_out, 1.0, 10.0, 1.0, 0.05, bk.MK, np.array(a))


def test_features_at_one_second():
    F, tx, net, opn = feats()
    f = F[1]
    assert abs(f[bk.FI["x"]] - (-0.05)) < 1e-9                       # the last print known at 101 000 is 9.95
    assert abs(f[bk.FI["e"]] - 0.1) < 1e-9                           # 9.9 was the new extreme beyond the fill
    assert f[bk.FI["b"]] == 0.0
    assert abs(f[bk.FI["D"]] - 30.0 / 250.0) < 1e-9                  # (100 000, 101 000] = 10 + 20 against (99 000, 100 000] = 100 + 100 + 50
    assert abs(f[bk.FI["sh"]] - 10.0 / 30.0) < 1e-9                  # a buy: the taker sell (10) of the 30
    assert abs(f[bk.FI["sc"]] - 10.0 / 30.0) < 1e-9
    assert abs(f[bk.FI["R"]] - 20.0 / 150.0) < 1e-9                  # within 1 tick of 10.0: 9.95 (20) after, 10.0 + 10.0 (100 + 50) in the second before the fill


def test_cut_exit_is_the_first_print_after_the_order_arrives():
    F, tx, net, opn = feats()
    assert opn[1] and tx[1] == 101_500                                # checkpoint 101 000 + 4 ms -> the print at 101 500
    assert abs(net[1] - ((10.05 - 10.0) / 10.0 * 1e4 - bk.MK - bk.TK)) < 1e-9
    assert not opn[2]                                                 # 5 s: 105 000 + 4 ms, the last print is 104 000: no print at or after the order, not open


def test_base_exit_before_the_cut_wins():
    F, tx, net, opn = feats(t_out=100_800.0)
    assert not opn[1] and not opn[2]                                   # the decision instant is after the base exit
    assert not opn[0]                                                  # 0.5 s: the cut print (101 000) is after the base exit
    F, tx, net, opn = feats(t_out=101_200.0)
    assert opn[0] and tx[0] == 101_000 and not opn[1]                  # the 0.5 s cut exits at 101 000 < 101 200; the 1 s cut would exit at 101 500 > 101 200


def test_sell_mirrors_buy():
    t, p, nv, tb = tape()
    p2 = 20.0 - p                                                      # the mirror image: a sell fill at 10.0, the price rises first
    F, tx, net, opn = bk.fill_features(t, p2, nv, ~tb, 100_000.0, 700_000.0, -1.0, 10.0, 1.0, 0.05, bk.MK, np.array([1.0]))
    F0, tx0, net0, opn0 = feats(a=(1.0,))
    assert np.allclose(F[0, :6], F0[0, :6], equal_nan=True)
    assert abs(net[0] - net0[0]) < 1e-9


def test_own_checkpoints():
    a = bk.checkpoints(2000.0, 700_000.0)
    assert a[bk.NF] == 2.0 and np.isnan(a[bk.NF + 1]) and a[0] == 0.1 and a[bk.NF - 1] == 300.0
    a = bk.checkpoints(float("nan"), 30_000.0)
    assert np.isnan(a[bk.NF]) and a[bk.NF + 1] == 30.0


def test_rule_family_counts():
    fam = bk.rule_family()
    assert len(fam) == 24
    assert sum(1 for _, g, _ in fam if g == "clock") == 7
    assert len({nm for nm, _, _ in fam}) == 24


def test_rules_fire_only_from_their_first_checkpoint_and_on_the_fixed_columns():
    n = 2
    F = np.full((n, bk.NC, len(bk.FEATS)), np.nan)
    A = np.tile(np.array(list(bk.CK) + [5.0, 40.0]), (n, 1))
    F[:, :, bk.FI["e"]] = 2.0
    F[:, :, bk.FI["x"]] = -1.0
    F[:, :, bk.FI["D"]] = 3.0
    tc50 = np.array([1000.0, 20_000.0])
    fam = {nm: fn for nm, _, fn in bk.rule_family()}
    c = fam["price only: new extreme >= 0.5 rung depths"](F, A, tc50)
    assert not c[:, 0].any() and c[:, 1].all() and not c[:, bk.NF:].any()   # a >= 0.25 s, not on the own-profile columns
    c = fam["tape not decaying: no progress and D >= 1.0"](F, A, tc50)
    assert not c[:, :3].any() and c[:, 3].all()                           # from 1 s
    c = fam["own-profile gate: tape D >= 1 from the coin's p50"](F, A, tc50)
    assert c[0, 3] and not c[1, 3] and not c[1, 7] and c[1, 8]            # coin 2: p50 = 20 s -> from the 20 s checkpoint (a * 1000 >= tc50)
    c = fam["clock 10 s"](F, A, tc50)
    assert c.sum() == n and c[:, bk.CK.index(10.0)].all()


def test_first_open_checkpoint_cuts():
    cond = np.zeros((2, bk.NC), bool)
    cond[:, 3] = True
    cond[:, 5] = True
    OP = np.zeros((2, bk.NC), bool)
    OP[0, [3, 5]] = True
    OP[1, 5] = True
    NT = np.tile(np.arange(bk.NC, dtype=float) * 10.0, (2, 1))
    base = np.array([-100.0, -100.0])
    net, m = bk.rule_net(cond, OP, NT, base)
    assert list(m) == [3, 5] and list(net) == [30.0, 50.0]
    net, m = bk.rule_net(cond & False, OP, NT, base)
    assert list(m) == [-1, -1] and list(net) == [-100.0, -100.0]


def make_nets(rng, n=120):
    coin = np.repeat([0, 1, 2], n // 3)
    t_in = np.concatenate([np.sort(rng.uniform(0, 1e7, n // 3)) for _ in range(3)])
    t_out = t_in + rng.uniform(1e3, 6e5, n)
    NR = rng.normal(0, 10, (n, 5))
    return coin, t_in, t_out, NR


def test_walk_forward_uses_only_resolved_earlier_fills():
    rng = np.random.default_rng(1)
    coin, t_in, t_out, NR = make_nets(rng)
    ch, usd, ne = bk.walk_forward(coin, t_in, t_out, NR, nmin=5)
    for i in (30, 55, 90):
        later = (coin == coin[i]) & ((t_out > t_in[i]))                    # the fills not resolved at t_in[i], and the fill itself
        NR2 = NR.copy()
        NR2[later] = rng.normal(0, 100, (int(later.sum()), NR.shape[1]))
        ch2, usd2, ne2 = bk.walk_forward(coin, t_in, t_out, NR2, nmin=5)
        assert ch2[i] == ch[i] and ne2[i] == ne[i]


def test_walk_forward_needs_the_history_and_a_real_gain():
    rng = np.random.default_rng(2)
    coin, t_in, t_out, NR = make_nets(rng)
    NR[:, 2] += 1000.0                                                      # option 2 is always best
    ch, usd, ne = bk.walk_forward(coin, t_in, t_out, NR, nmin=bk.NMIN)
    assert (ch[ne < bk.NMIN] == 0).all() and (ch[ne >= bk.NMIN] == 2).all() and (ne >= bk.NMIN).any()
    ch, usd, ne = bk.walk_forward(coin, t_in, t_out, NR, nmin=bk.NMIN, margin=1e12)
    assert (ch == 0).all()
    assert np.allclose(usd, NR[np.arange(len(ch)), ch])


def test_option_close_times_each_option_closes_at_its_own_print():
    t_out = np.array([1000.0, 2000.0, 3000.0])
    TX = np.full((3, bk.NC), np.nan)
    TX[0, 2], TX[2, 5] = 400.0, 2500.0
    cut_m = [np.array([2, -1, 5]), np.array([-1, -1, -1])]                          # two tape rules: a cut at checkpoint 2 of fill 0, at checkpoint 5 of fill 2
    t_nt = np.array([1000.0, 2000.0 + 5e8, 3000.0])                                 # fill 1 stays open 5.8 days longer under no time-out
    p_cut = np.array([[True, False, False], [False, True, False], [False, False, True]])
    p_tex = np.array([[700.0, np.nan, np.nan], [np.nan, 1500.0, np.nan], [np.nan, np.nan, 100.0]])
    TC = bk.option_close_times(t_out, cut_m, TX, t_nt, p_cut, p_tex, [False, False, True])     # the third protect option is a partial take: its other half closes at the base exit
    assert TC.shape == (3, 1 + 2 + 1 + 3)
    assert TC[0].tolist() == [1000.0, 400.0, 1000.0, 1000.0, 700.0, 1000.0, 1000.0]
    assert TC[1].tolist() == [2000.0, 2000.0, 2000.0, 2000.0 + 5e8, 2000.0, 1500.0, 2000.0]
    assert TC[2].tolist() == [3000.0, 2500.0, 3000.0, 3000.0, 3000.0, 3000.0, 3000.0]
    assert bk.known_at(TC, [0, 1, 2]).tolist() == t_out.tolist()                    # no time-out not in the family: known at the base exit
    assert bk.known_at(TC, [0, 3]).tolist() == [1000.0, 2000.0 + 5e8, 3000.0]       # in the family: known at the no time-out close
    assert bk.known_at(TC, list(range(7))).tolist() == [1000.0, 2000.0 + 5e8, 3000.0]


def test_walk_forward_waits_for_the_no_time_out_close():
    n = 30
    coin = np.zeros(n, int)
    t_in = np.arange(n) * 3_600_000.0                                               # a fill an hour, each 600 s long at the base
    t_out = t_in + 600_000.0
    NR = np.column_stack([np.full(n, -1.0), np.full(n, 100.0)])                     # no time-out always pays more than the hold
    tc_late = np.column_stack([t_out, t_in + 10 * 86_400_000.0])                    # no time-out closes 10 days after the fill: nothing of it is known in these 30 hours
    ch, usd, ne = bk.walk_forward(coin, t_in, bk.known_at(tc_late, [0, 1]), NR, nmin=bk.NMIN)
    assert (ch == 0).all() and (ne == 0).all()
    ch_old, _, ne_old = bk.walk_forward(coin, t_in, t_out, NR, nmin=bk.NMIN)        # the old rule (known at the base exit) saw the future: it chose no time-out from the 20th fill on
    assert (ch_old[bk.NMIN:] == 1).all() and (ne_old[1:] == np.arange(1, n)).all()
    tc_70 = np.column_stack([t_out, t_in + 4_200_000.0])                            # no time-out closes 70 min after the fill: fill j is known before fill j + 2, not before j + 1
    ch, usd, ne = bk.walk_forward(coin, t_in, bk.known_at(tc_70, [0, 1]), NR, nmin=bk.NMIN)
    assert ne.tolist() == [max(i - 1, 0) for i in range(n)]
    assert (ch[:bk.NMIN + 1] == 0).all() and (ch[bk.NMIN + 1:] == 1).all()
    NR2 = NR.copy()
    NR2[(t_in + 4_200_000.0) > t_in[25]] = -1e6                                     # change every fill whose no time-out close is after fill 25's decision (fills 24, 25 ...): fill 25 must not move
    ch2, _, ne2 = bk.walk_forward(coin, t_in, bk.known_at(tc_70, [0, 1]), NR2, nmin=bk.NMIN)
    assert ch2[25] == ch[25] and ne2[25] == ne[25]


def test_vessels_and_tails_wins():
    base = np.array([10.0, 3.0, -2.0, -50.0, -50.0, -50.0, 5.0])
    new = np.array([10.0, -1.0, -2.0, 1.0, -20.0, -80.0, 4.0])
    cut = np.array([False, True, False, True, True, True, True])
    r = bk.tails_wins(base, new, cut)
    assert list(bk.vessel(base)) == ["win", "win", "small minus", "tail", "tail", "tail", "win"]
    assert r["tails cut, now not a tail n"] == 1 and abs(r["tails cut, now not a tail $ change"] - 51.0) < 1e-9
    assert r["tails cut, smaller n"] == 1 and r["tails cut, worse n"] == 1
    assert r["wins cut, now <= 0 n"] == 1 and abs(r["wins cut, now <= 0 $ change"] - (-4.0)) < 1e-9
    assert r["wins cut, still a win (cut short) n"] == 1 and abs(r["wins cut, still a win $ change"] - (-1.0)) < 1e-9


def test_random_cut_keeps_the_count_and_the_base_when_the_cut_equals_the_base():
    rng = np.random.default_rng(3)
    n = 50
    OP = np.zeros((n, bk.NC), bool)
    OP[:, 3] = True
    base = rng.normal(0, 50, n)
    NT = np.tile(base[:, None], (1, bk.NC))
    counts = np.zeros(bk.NC, int)
    counts[3] = 10
    out = bk.random_cut(OP, NT, base, counts, rng, 5)
    assert np.allclose(out, base.sum() * bk.POS / 1e4)
    NT2 = np.full((n, bk.NC), -1000.0)
    out = bk.random_cut(OP, NT2, base, counts, rng, 5)                      # ten fills move to -1000 bps
    for v in out:
        assert v < base.sum() * bk.POS / 1e4 + 1e-6 and abs(v) < 1e6
    assert len(out) == 5


def test_wick_distance_buckets():
    d = np.array([0.0, 2.0, 2.1, 60.0, 61.0, 600.0, 601.0, np.nan])
    assert list(bk.bucket_of(d)) == [0, 0, 1, 1, 2, 2, 3, 3]


# ---------------------------------------------------------------------------------------------- the profit-protecting exits, the hold, the open profit
def path(prices, dt=100.0, te=100_000.0):
    t = te + dt * np.arange(1, len(prices) + 1)
    return t, np.array(prices, dtype=float)


def prot_index(kind, *args):
    return [i for i, r in enumerate(bk.PROT) if r[0] == kind and tuple(r[1:]) == args][0]


def test_protect_counts_and_names():
    assert len(bk.PROT) == 13 and len(bk.prot_names()) == 13 and len(set(bk.prot_names())) == 13


def test_breakeven_stop_waits_for_the_profit_then_closes_at_the_next_print():
    t, p = path([10.02, 10.05, 10.002, 9.9, 9.95])
    mfe, mfe_t, net, cut, tex = bk.protect_fill(t, p, 100_000.0, 200_000.0, 1.0, 10.0, 10.2, 0.01, bk.MK, 30.0)
    assert abs(mfe - 50.0) < 1e-9 and mfe_t == 200.0
    j = prot_index("be", 10)
    assert cut[j] and tex[j] == t[3]                                    # the decision at the 3rd print (2 bps <= 4.9), the exit at the next print (9.9)
    assert abs(net[j] - (-100.0 - bk.MK - bk.TK)) < 1e-9
    assert not cut[prot_index("be", 100)]                                # +100 bps was never reached


def test_trailing_stop_gives_back_a_share_of_the_best_profit():
    t, p = path([10.03, 10.05, 10.024, 10.01, 9.99])
    mfe, mfe_t, net, cut, tex = bk.protect_fill(t, p, 100_000.0, 200_000.0, 1.0, 10.0, 10.2, 0.01, bk.MK, 30.0)
    j = prot_index("trail", 20, 0.5)
    assert cut[j] and tex[j] == t[3]                                    # 24 bps <= 50 % of 50 at the 3rd print, the exit at the 4th (10.01 = +10 bps)
    assert abs(net[j] - (10.0 - bk.MK - bk.TK)) < 1e-6
    assert not cut[prot_index("be", 10)] or tex[prot_index("be", 10)] > t[3]      # the breakeven (4.9 bps) is hit later: 10.01 is +10 bps, 9.99 is -10


def test_partial_take_halves_the_trade():
    t, p = path([10.02, 10.06, 10.08, 9.9])
    mfe, mfe_t, net, cut, tex = bk.protect_fill(t, p, 100_000.0, 200_000.0, 1.0, 10.0, 10.1, 0.01, bk.MK, -30.0)
    j = prot_index("part", 0.5)
    assert cut[j] and tex[j] == t[1]                                    # 10.05 + half a tick is passed by 10.06
    assert abs(net[j] - (0.5 * (50.0 - 2 * bk.MK) + 0.5 * (-30.0))) < 1e-9


def test_a_cut_after_the_base_exit_is_not_a_cut():
    t, p = path([10.05, 10.002])
    mfe, mfe_t, net, cut, tex = bk.protect_fill(t, p, 100_000.0, 100_250.0, 1.0, 10.0, 10.2, 0.01, bk.MK, 30.0)   # the decision at 100 200, the exit would be after 100 204 >= t_out
    assert not cut[prot_index("be", 10)]


class Stub:
    def __init__(self, days):
        self.days = days

    def day(self, d):
        return self.days.get(d)


def stub_day(d, secs, prices):
    t = d * bk.DAY_MS + np.array(secs, dtype=np.int64) * 1000
    return t, (np.array(prices) * 1e8).astype(np.int64), np.ones(len(t)), np.ones(len(t), bool)


def test_scan_items_follows_the_hold_over_days_and_stops_at_the_target_or_the_end():
    D = bk.cf.DAY0 + 5
    tape = Stub({D: stub_day(D, [10, 20, 30], [9.5, 9.0, 9.4]), D + 1: stub_day(D + 1, [10, 20, 30], [10.2, 10.6, 9.9])})
    t0 = D * bk.DAY_MS + 5_000
    a = dict(start=float(t0), end=float((D + 1) * bk.DAY_MS + 50_000), sd=1.0, p_in=10.0, tgt=10.5, half=0.005, mae=0.0, p_base=9.0)
    b = dict(start=float(t0), end=float((D + 1) * bk.DAY_MS + 15_000), sd=1.0, p_in=10.0, tgt=10.5, half=0.005, mae=0.0, p_base=9.0)
    bk.scan_items(tape, [a, b])
    assert a["kind"] == "target" and a["t_exit"] == (D + 1) * bk.DAY_MS + 20_000 and a["p_exit"] == 10.5
    assert abs(a["mae"] - 0.1) < 1e-9                                    # 9.0 against 10.0
    assert b["kind"] == "episode end" and abs(b["p_exit"] - 10.2) < 1e-6 and abs(b["mae"] - 0.1) < 1e-9


def test_scan_items_marks_a_missing_tape_and_a_tape_end():
    D = bk.cf.DAY1
    tape = Stub({D: stub_day(D, [10, 20], [9.5, 9.0])})
    a = dict(start=float(D * bk.DAY_MS + 5_000), end=float((D + 3) * bk.DAY_MS), sd=1.0, p_in=10.0, tgt=10.5, half=0.005, mae=0.0, p_base=9.7)
    bk.scan_items(tape, [a])
    assert a["kind"] == "tape end" and a["p_exit"] == 9.0


def test_peak_open_counts_overlaps():
    assert bk.peak_open(np.array([0.0, 1.0, 2.0]), np.array([1.0, 5.0, 3.0])) == 2
    assert bk.peak_open(np.array([0.0, 1.0]), np.array([1.0, 2.0])) == 1       # a close at the same instant frees first
