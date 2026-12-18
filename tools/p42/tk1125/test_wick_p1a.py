"""Tests of wick_p1a_kernel.py / wick_p1a.py / wick_p1a_metrics.py (TK-1125 P1a): the parametrised grid filter = `coin_fit.grid_filter` at step 1000; the kernel with the one-price guard off and the re-entry on = `machines_n1` with gm = 0, with the guard on = gm = 8;
no re-entry = the first fill of every rung of the re-entry run (guard off: the rungs do not touch each other); no two same-side positions share a price (also with the coin's earlier windows in the ledger); the rescaled gain keeps the 1-s time constant;
the burst features of the step grid = `wick_burst.burst_features` at 10 steps; the metric set against a hand count.
Run on srv: `cd /data/tk1125/code-p1a && /data/tk592/venv/bin/python -m pytest test_wick_p1a.py` (P1A_STEP unset = 1000)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
import wick_n1_kernel as nk
import wick_only as wo
import wick_burst as wb
import wick_p1a as pa
import wick_p1a_kernel as pk
import wick_p1a_metrics as pm
from test_wick_k8 import LAD, RS, RT, _args
from test_wick_burst import _rand_window

assert pa.STEP == 1000, "the tests run on the 1-s grid"
TICK = 0.01


def _n1(seed, gm):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    out = np.zeros((50000, 18))
    lt, lnet, lst = np.zeros(5000), np.zeros((5000, len(RT))), np.zeros(2, np.int64)
    n = nk.machines_n1(t, p, i0, i1, w0, y, c, sg, lb, lu, 0.0, act, send, smin, smax, LAD, TICK, 0, 1.0, 0, wo._prm(), RT, RS, 0, 0, 20, 10, lt, lnet, lst, gm, 2, out, 0, np.zeros(4, np.int64))
    return out[:n]


def _p1a(seed, gprice, reentry, ledger=None):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    lg_t, lg_p, lg_n = ledger if ledger is not None else (np.zeros((2, pk.KMAX)), np.zeros((2, pk.KMAX)), np.zeros(2, np.int64))
    out = np.zeros((50000, 18))
    n = pk.machines_p1a(t, p, i0, i1, w0, y, c, sg, lb, lu, 0.0, act, send, smin, smax, LAD, TICK, 0, 1.0, 0, wo._prm(), gprice, reentry, lg_t, lg_p, lg_n, out, 0, np.zeros(1, np.int64))
    return out[:n]


def test_grid_filter_equals_coin_fit_at_step_1000():
    for seed in range(4):
        t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(seed)
        y2, c2, sg2 = pk.grid_filter_p(t, p, w0, ns, 1000, cf.KG, cf.CL, cf.NW, cf.SMIN, 10)
        assert np.array_equal(y, y2) and np.array_equal(c, c2) and np.array_equal(sg, sg2, equal_nan=True)


def test_guards_off_and_reentry_on_equal_machines_n1():
    tot = 0
    for seed in range(6):
        a, b = _p1a(seed, 0, 1), _n1(seed, 0)
        assert a.shape == b.shape, seed
        tot += len(a)
        assert np.array_equal(a[:, :17], b[:, :17])
        a8, b8 = _p1a(seed, 1, 1), _n1(seed, 8)
        assert a8.shape == b8.shape, seed
        assert np.array_equal(a8[:, :17], b8[:, :17])
    assert tot > 50


def test_no_reentry_is_the_first_fill_of_every_rung():
    seen = 0
    for seed in range(6):
        a, b = _p1a(seed, 0, 1), _p1a(seed, 0, 0)
        keys = set()
        for r in b:
            k = (r[1], r[2])
            assert k not in keys, "a rung filled twice"
            keys.add(k)
        first = {}
        for r in a:
            first.setdefault((r[1], r[2]), r)
        assert len(first) == len(b)
        for r in b:
            assert np.array_equal(r[:17], first[(r[1], r[2])][:17])
        seen += len(b)
    assert seen > 10


def test_one_price_no_two_open_same_side_positions_share_a_price():
    chk = 0
    for seed in range(6):
        for reentry in (0, 1):
            a = _p1a(seed, 1, reentry)
            for i in range(len(a)):
                for j in range(i):
                    if a[i, 1] == a[j, 1] and abs(a[i, 4] - a[j, 4]) < 0.5 * TICK:
                        assert a[j, 5] <= a[i, 3], (seed, reentry, a[i], a[j])      # the earlier one is closed when the later one is filled
                        chk += 1
    assert chk >= 0


def test_ledger_position_blocks_its_price():
    blocked = 0
    for seed in range(6):
        a = _p1a(seed, 1, 0)
        if len(a) == 0:
            continue
        r = a[0]
        sdi = 0 if r[1] > 0 else 1
        lg_t, lg_p, lg_n = np.zeros((2, pk.KMAX)), np.zeros((2, pk.KMAX)), np.zeros(2, np.int64)
        lg_t[sdi, 0], lg_p[sdi, 0], lg_n[sdi] = 1e18, r[4], 1                           # an earlier window's position at the same price, never closing
        b = _p1a(seed, 1, 0, (lg_t, lg_p, lg_n))
        same = [x for x in b if x[1] == r[1] and abs(x[4] - r[4]) < 0.5 * TICK]
        assert len(same) == 0
        blocked += 1
        b0 = _p1a(seed, 0, 0, (lg_t, lg_p, lg_n))                                        # guard off: the ledger is ignored
        assert np.array_equal(b0, _p1a(seed, 0, 0))
    assert blocked > 0


def test_rescaled_gain_keeps_the_one_second_time_constant():
    assert pa.kg_of(1000, True) == 0.05 and pa.kg_of(1000, False) == 0.05
    for step in (250, 500, 2000):
        kg = pa.kg_of(step, True)
        assert abs((1 - kg) ** (1000 / step) - 0.95) < 1e-12
        assert pa.kg_of(step, False) == 0.05
    assert pa.kg_of(250, True) < 0.05 < pa.kg_of(2000, True)


def test_burst_features_p_equals_burst_features_at_10_steps():
    for seed in range(3):
        t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(seed)
        a = wb.burst_features(t, p, w0, ns + 1, y, c)[10]
        b = pa.burst_features_p(t, p, w0, ns + 1, y, c, 10)[10]
        for u, v in zip(a, b):
            assert np.array_equal(u, v)


def test_metrics_hand_count():
    ms0 = 0
    t_in = np.array([0.0, 1000.0, 90_000_000.0])
    t_out = np.array([5000.0, 6000.0, 91_000_000.0])
    net = np.array([100.0, -200.0, 50.0])                                    # bps: +5 $, -10 $, +2.5 $
    m = pm.coin_metrics(t_in, t_out, net, np.array([120.0, 10.0, 60.0]), np.array([-10.0, -250.0, -5.0]), ms0)
    assert m["trades"] == 3 and m["capital_usd"] == 1000.0                  # two overlap
    assert abs(m["net_usd"] - (-2.5)) < 1e-9 and abs(m["net_pct"] - (-0.25)) < 1e-9
    assert abs(m["gross_profit_pct"] - 0.75) < 1e-9 and abs(m["gross_loss_pct"] - (-1.0)) < 1e-9
    assert abs(m["max_dd_pct"] - 1.0) < 1e-9                                  # equity 0, +5, -5, -2.5 in the order of the exits: 10 $ / 1000
    assert m["best_trade_pct"] == 1.0 and m["worst_trade_pct"] == -2.0
    assert m["max_losses_in_row"] == 1 and abs(m["win_rate_pct"] - 200 / 3) < 1e-9
    assert m["mfe_med_pct"] == 0.6 and m["mfe_worst_pct"] == 0.1 and m["mae_med_pct"] == -0.1 and m["mae_worst_pct"] == -2.5
    assert pm.coin_metrics(np.zeros(0), np.zeros(0), np.zeros(0), np.zeros(0), np.zeros(0), ms0)["trades"] == 0
    assert pm.max_concurrent(np.array([0.0, 5.0]), np.array([5.0, 9.0])) == 1      # a close at 5 comes before the open at 5
