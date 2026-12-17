"""Tests of wick_h2b.py / wick_h2b_agg.py (TK-1125 H2b): the underwater state of the coin's own virtual buy ledger (open below the entry, closed with a loss for 600 s, causal), the settings table, the reconcile / count helpers.
Run on srv: `cd /data/tk1125/code-h2b && /data/tk592/venv/bin/python -m pytest test_wick_h2b.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h2 as wh
import wick_h2b as hb
import wick_h2b_agg as hg

LAT = 4.0
REG = 600_000.0


def _uw(ns1, y, t_in, p_in, t_out, net, regime=REG):
    return hb.underwater_state(ns1, 0.0, np.asarray(y, float), np.asarray(t_in, float), np.asarray(p_in, float), np.asarray(t_out, float), np.asarray(net, float), LAT, regime)


def test_open_below_entry_then_closed_loss():
    ns1 = 20
    y = np.full(ns1, 10.0)
    y[3:7] = 9.0                                                       # below the entry for the seconds 3 .. 6
    uw = _uw(ns1, y, [2500.0], [10.0], [7500.0], [-5.0])               # known from u_3 = 3000 (> 2504), the exit known from u_8 = 8000 (> 7504)
    assert uw.tolist() == [0, 0, 0, 1, 1, 1, 1, 0] + [1] * 12


def test_closed_in_plus_does_not_count_and_old_loss_expires():
    ns1 = 20
    y = np.full(ns1, 10.0)
    assert _uw(ns1, y, [2500.0], [10.0], [7500.0], [+3.0]).sum() == 0                           # open at the entry price (not below), closed in plus
    uw = _uw(ns1, y, [2500.0], [10.0], [7500.0], [-5.0], regime=5000.0)                        # the loss counts for 5 s after the exit: u_s <= 12500 -> s = 8 .. 12
    assert uw.tolist() == [0] * 8 + [1] * 5 + [0] * 7


def test_unknown_before_the_fill_and_causal():
    ns1 = 20
    y = np.full(ns1, 9.0)                                              # always below the entry
    uw = _uw(ns1, y, [5000.0], [10.0], [9000.0], [-1.0])
    assert uw[:6].sum() == 0 and uw[6:].all()                          # the fill is known from u_6 = 6000 (> 5004)
    uw2 = _uw(ns1, y, [5000.0], [10.0], [15000.0], [+9.0])             # another future of the same position: the exit later and in plus
    assert np.array_equal(uw[:10], uw2[:10])                          # nothing before the (earlier) exit is known at the earlier seconds
    y2 = y.copy()
    y2[12:] = 11.0                                                     # prints from the second 12 on cannot change the state before 12
    assert np.array_equal(_uw(ns1, y2, [5000.0], [10.0], [9000.0], [-1.0])[:12], uw[:12])


def test_two_buys_any_counts():
    ns1 = 12
    y = np.full(ns1, 10.0)
    y[4] = 8.0
    uw = _uw(ns1, y, [1000.0, 3000.0], [10.0, 9.0], [11500.0, 11500.0], [+1.0, +1.0])
    assert uw.tolist() == [0, 0, 0, 0, 1] + [0] * 7                     # both buys are under water at s = 4 only (y 8 < 10 and 8 < 9); one second, any counts


def test_settings_table_and_cols():
    S = hb.SETTINGS
    assert [s["id"] for s in S] == [1, 3, 5] and len({s["name"] for s in S}) == 3
    assert [s["sides"] for s in S] == ["both", "guard", "coin"] and S[2]["gate"] == S[0]["gate"] and S[2]["lad"] == S[0]["lad"] and np.array_equal(S[2]["prm"], S[0]["prm"])
    assert len(hb.WCOLS) == 8 + 12 + 1 and hb.WCOLS[-1] == "uw_sec" and hb.REGIME_MS == 600_000
    assert hb.ID_V2 == wh.ID_V2 and hb.ID_H2 == wh.ID_H2 and hb.ID_H2B == 5


def test_count_of_coins_h2b():
    T = pd.DataFrame(dict(coin=["A", "B", "C"]))
    for nm in ("base", "v2", "h2", "h2b"):
        T[f"{nm}_usd"] = 0.0
        T[f"{nm}_buy_usd"] = 0.0
        T[f"{nm}_sell_usd"] = 0.0
        T[f"{nm}_worst_stack"] = 0.0
    T["h2b_usd"] = [1.0, 2.0, 3.0]
    T["v2_usd"] = [0.0, 2.0, 5.0]
    r = hg.count_of_coins(T).iloc[0]
    assert r["comparison"] == "H2b total vs v2 total" and (r["a_above"], r["a_below"], r["tie"]) == (1, 1, 1)


def test_thesis_counts():
    T = pd.DataFrame(dict(v2_buy_usd=[10.0, 5.0, -10.0, -4.0, 0.0], h2_buy_usd=[0.0, 5.0, -2.0, -4.0, 0.0], h2b_buy_usd=[10.0, 1.0, -2.0, -10.0, 0.0],
                          v2_buy_n=[3, 2, 4, 5, 0], h2_buy_n=[1, 2, 2, 5, 0], h2b_buy_n=[3, 1, 2, 5, 0]))
    r = hg.thesis_counts(T, "x").iloc[0]
    assert (r["coins_v2_buy_above_zero"], r["coins_v2_buy_below_zero"]) == (2, 2)
    assert (r["h2_buy_less_of_v2_above_zero"], r["h2b_buy_less_of_v2_above_zero"]) == (1, 1)
    assert (r["h2_buy_better_of_v2_below_zero"], r["h2b_buy_better_of_v2_below_zero"]) == (1, 1)
    assert (r["h2_buy_fills_fewer_than_v2"], r["h2b_buy_fills_fewer_than_v2"]) == (2, 2)
