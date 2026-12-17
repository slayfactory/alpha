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
