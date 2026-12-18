"""Tests of wick_p1b.py / wick_p1b_agg.py (TK-1125 P1b): the variant table, the nested leg windows, the floor in V as the kernel's own floor rule, the base's two rules (one order per price, no re-entry), the metric row of a coin.
Run on srv: `cd /data/tk1125/code-p1b && /data/tk592/venv/bin/python -m pytest test_wick_p1b.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_burst as wb
import wick_only as wo
import wick_p1b as p1
import wick_p1b_agg as ag
import wick_p1b_kernel as pk
from test_wick_burst import _rand_window
from test_wick_k8 import LAD, _args


def _base(seed, floor=0.0, gs=None, ledger=None):
    t, p, w0, y, c, sg, i0, i1, act, send, smin, smax, lb, lu = _args(seed)
    prm = wo._prm()
    mode, _ = wo.VARIANT[0]
    out = np.zeros((50000, 18))
    nrej = np.zeros(1, np.int64)
    g = sg if gs is None else gs(lu)
    lg_t, lg_p, lg_n = p1.ledger_arrays([] if ledger is None else ledger, 0.0)
    n = pk.machines_p1a(t, p, i0, i1, w0, y, c, g, lb, lu, floor, act, send, smin, smax, LAD, 0.01, mode, 1.0, 0, prm, 1, 0, lg_t, lg_p, lg_n, out, 0, nrej)
    return out[:n], int(nrej[0])


def test_variant_table():
    ids = [v[0] for v in p1.VAR]
    assert ids == list(range(len(ids))) and len({v[1] for v in p1.VAR}) == len(ids)
    assert [v[0] for v in p1.VAR if v[2] == "reconcile"] == [14] and p1.VAR[14][1] == ag.REC
    assert [v for v in p1.VAR if v[2] == "base"] == [(0, "W10 p15 (base)", "base", 10, "q", 15.0)]
    assert sorted(v[3] for v in p1.VAR if v[2] in ("window", "base")) == [3, 5, 10, 20, 30, 60]
    assert sorted(v[5] for v in p1.VAR if v[4] == "q") == [0.0, 5.0] + [15.0] * 7 + [30.0, 50.0]
    assert sorted(v[5] for v in p1.VAR if v[4] == "v") == [1.0, 2.0, 4.0]
    assert set(p1.WINDOWS) == set(wb.WINDOWS_S)


def test_leg_windows_are_nested():
    t, p, w0, ns, y, c, sg, i0, i1 = _rand_window(3)
    f = wb.burst_features(t, p, w0, len(c), y, c)
    ws = sorted(p1.WINDOWS)
    for a, b in zip(ws[:-1], ws[1:]):
        la, ha, ra, va = f[a]
        lb_, hb, rb, vb = f[b]
        assert (la >= lb_ - 1e-12).all() and (ha <= hb + 1e-12).all() and (ra <= rb + 1e-12).all() and (va <= vb + 1e-12).all()
    assert (f[3][3] < f[60][3]).any()                                    # the windows differ on a random tape


def test_floor_in_v_is_the_kernels_floor_rule():
    depth = lambda F: F[:, 1] * (F[:, 10] - F[:, 9]) / np.maximum(F[:, 12], 1e-12)         # side x (centre - level) / V of the touch second
    f0, _ = _base(5)
    assert len(f0) > 0
    k = float(np.median(depth(f0)))                                                      # a floor that cuts about half of the fills of this tape
    fk, _ = _base(5, floor=1.0, gs=lambda lu: np.ascontiguousarray(k * lu[0]))
    assert 0 < len(fk) < len(f0)
    assert (depth(fk) >= k - 1e-9).all()
    assert (depth(f0) < k - 1e-9).any()                                                  # the test bites: without the floor shallower rungs fill


def test_base_has_one_order_per_price_and_no_reentry():
    for seed in (2, 5, 8):
        F, _ = _base(seed)
        if not len(F):
            continue
        assert len({(r[1], r[2]) for r in F}) == len(F)                                   # at most one fill per (side, rung) in a window
        for sd in (1.0, -1.0):
            G = F[F[:, 1] == sd]
            for i in range(len(G)):
                for j in range(len(G)):
                    if i != j and G[i, 4] == G[j, 4]:
                        assert not (G[i, 3] < G[j, 5] and G[j, 3] < G[i, 5])                # no two open same-side positions at one entry price


def test_ledger_of_an_earlier_window_blocks_the_same_price():
    F, _ = _base(5)
    assert len(F) > 1
    sdi, pin = (0 if F[0, 1] > 0 else 1), F[0, 4]
    G, nrej = _base(5, ledger=[(sdi, pin, 1e18)])                                          # a position of an earlier window, same side, same entry price, still open
    assert nrej > 0
    assert not any(r[1] == F[0, 1] and r[4] == pin for r in G)
    assert len(_base(5, ledger=[(sdi, pin * 0.5, 1e18)])[0]) == len(F)                      # another price: nothing changes


def _fills(rows):
    return pd.DataFrame(rows, columns=["t_in", "t_out", "net", "mfe", "mae"])


def test_metric_row_of_a_coin():
    lo = ag.LO
    day = 86_400_000.0
    g = _fills([(lo + 1000, lo + 5000, 100.0, 150.0, -10.0),                     # +5 $, overlaps the next
                (lo + 2000, lo + 6000, -50.0, 20.0, -80.0),                      # -2.5 $
                (lo + 7000, lo + day + 5000, 30.0, 60.0, -5.0)])                 # +1.5 $, exits on day 2
    m = ag.coin_metrics(g)
    assert m["trades"] == 3 and m["max_open"] == 2 and m["capital"] == 1000.0
    assert abs(m["net_pct"] - 0.4) < 1e-9 and abs(m["gp_pct"] - 0.65) < 1e-9 and abs(m["gl_pct"] + 0.25) < 1e-9
    assert abs(m["dd_pct"] - 0.25) < 1e-9 and m["max_loss_run"] == 1
    assert abs(m["best_pct"] - 1.0) < 1e-12 and abs(m["worst_pct"] + 0.5) < 1e-12 and abs(m["win_pct"] - 200.0 / 3) < 1e-9
    assert abs(m["mfe_med"] - 0.6) < 1e-12 and abs(m["mfe_worst"] - 0.2) < 1e-12 and abs(m["mae_med"] + 0.1) < 1e-12 and abs(m["mae_worst"] + 0.8) < 1e-12
    daily = np.zeros(ag.NDAYS)
    daily[0], daily[1] = 2.5 / 1000, 1.5 / 1000
    assert abs(m["sharpe"] - daily.mean() / daily.std(ddof=1)) < 1e-12
    assert ag.coin_metrics(_fills([]))["trades"] == 0


def test_month_is_utc_and_shown_in_gmt4():
    assert ag.hm4(ag.LO) == "14.10 04:00:00" and ag.hm4(ag.HI - 1000) == "14.11 03:59:59"
    assert (ag.HI - ag.LO) == ag.NDAYS * 86_400_000.0
