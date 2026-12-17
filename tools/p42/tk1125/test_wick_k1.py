"""Tests of wick_k1_agg.py (TK-1125 K1): the own-book stand-aside rule is walk-forward (only fills CLOSED before the window start), needs at least 10 fills and a net loss, keeps paper-trading the windows it stands aside, never mixes coins;
the only result period is the month 14.10 .. 13.11.2026; the layer fills equal the K1 fills. Pure numpy / pandas.
Run on srv: `cd /data/tk1125/code-k1 && /data/tk592/venv/bin/python -m pytest test_wick_k1.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_k1_agg as ka


def _fills(coin, outs, usds):
    return pd.DataFrame({"coin": coin, "t_out": np.asarray(outs, float), "usd": np.asarray(usds, float)})


def test_fewer_than_ten_fills_always_trade():
    F = _fills(1, np.arange(1, 10) * 1000.0, [-50.0] * 9)          # nine losing fills: the book is too short
    W = pd.DataFrame({"coin": [1], "D": [1e6]})
    assert ka.k1_decisions(W, F).tolist() == [True]


def test_ten_fills_with_a_loss_stand_aside_and_a_gain_trades():
    outs = np.arange(1, 11) * 1000.0
    W = pd.DataFrame({"coin": [1], "D": [1e6]})
    assert ka.k1_decisions(W, _fills(1, outs, [-1.0] * 10)).tolist() == [False]
    assert ka.k1_decisions(W, _fills(1, outs, [+1.0] * 10)).tolist() == [True]
    assert ka.k1_decisions(W, _fills(1, outs, [0.0] * 10)).tolist() == [True]          # a zero sum is not a loss


def test_only_fills_closed_before_the_window_start_count():
    outs = np.arange(1, 11) * 1000.0                                # the tenth closes at 10 000
    F = _fills(1, outs, [-1.0] * 10)
    W = pd.DataFrame({"coin": [1, 1, 1], "D": [10_000.0, 10_001.0, 9_999.0]})
    # D = 10 000: the tenth fill closes AT the start - not known; D = 10 001: known; D = 9 999: nine known
    assert ka.k1_decisions(W, F).tolist() == [True, False, True]


def test_the_book_keeps_paper_trading_and_recovers():
    # ten losses close early, then a big gain closes before the third window: the coin is out for the second window and back for the third
    outs = list(np.arange(1, 11) * 1000.0) + [50_000.0]
    F = _fills(1, outs, [-1.0] * 10 + [+100.0])
    W = pd.DataFrame({"coin": [1, 1, 1], "D": [20_000.0, 30_000.0, 60_000.0]})
    assert ka.k1_decisions(W, F).tolist() == [False, False, True]


def test_coins_do_not_mix():
    F = pd.concat([_fills(1, np.arange(1, 11) * 1000.0, [-1.0] * 10), _fills(2, np.arange(1, 11) * 1000.0, [+1.0] * 10)], ignore_index=True)
    W = pd.DataFrame({"coin": [1, 2, 3], "D": [1e6, 1e6, 1e6]})
    assert ka.k1_decisions(W, F).tolist() == [False, True, True]


def test_the_only_result_period_is_the_month():
    assert list(ka.PERIODS) == ["month"]                                     # owner: the results are one month, the earlier data is the walk-forward history only
    lo, hi = ka.bounds("month")
    assert hi - lo == 31 * 86_400_000 - 1                                    # 14.10 .. 13.11 = 31 days


def test_risk_long_three_variants_and_wide():
    def mk(sym, t0, nets):
        return pd.DataFrame({"sym": sym, "t_in": [t0 + i * 10.0 for i in range(len(nets))], "t_out": [t0 + i * 10.0 + 5 for i in range(len(nets))], "net": nets})
    t0 = ka.bounds("month")[0] + 1000.0
    V = {"h6c-stored": mk("AAA", t0, [100.0, -200.0]), "h6c-all": mk("AAA", t0, [100.0, -200.0, 50.0]), "K1": mk("AAA", t0, [100.0])}
    R = ka.risk_long(V, "month")
    assert len(R) == 3
    w = ka.wide(R).set_index("coin").loc["AAA"]
    assert (w["h6c-stored.fills"], w["h6c-all.fills"], w["K1.fills"]) == (2, 3, 1)
    assert abs(w["K1.usd"] - 5.0) < 1e-9 and abs(w["h6c-stored.usd"] + 5.0) < 1e-9
    assert w["h6c-stored.max_loss_run"] == 1


def test_a_variant_with_no_fill_keeps_its_row():
    def mk(sym, t0, nets):
        return pd.DataFrame({"sym": sym, "t_in": [t0 + i * 10.0 for i in range(len(nets))], "t_out": [t0 + i * 10.0 + 5 for i in range(len(nets))], "net": nets})
    t0 = ka.bounds("month")[0] + 1000.0
    V = {"h6c-stored": mk("AAA", t0, [100.0]), "h6c-all": mk("AAA", t0, [100.0, -200.0]), "K1": mk("BBB", t0, [10.0])}
    R = ka.risk_long(V, "month")
    assert len(R) == 6                                                      # 2 coins x 3 variants
    k = R[(R.coin == "AAA") & (R.variant == "K1")].iloc[0]
    assert k["fills"] == 0 and k["usd"] == 0.0
    assert "| AAA | K1 | 0 | 0 | - |" in ka.md_table(R, "month")
