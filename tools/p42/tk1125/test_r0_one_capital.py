"""Tests of r0_one_capital.py (TK-1125 R0): the one-capital rescale, the band on the base capital, the rule for «different», and the critic's recount reproduced.

They read the stored files of `kb/task/TK-1125/data/wick-only` (in the repo). Run: `python -m pytest test_r0_one_capital.py` or `python test_r0_one_capital.py`.
"""
import importlib
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.normpath(os.path.join(HERE, "..", "..", "..", "kb", "task", "TK-1125", "data", "wick-only"))
sys.path.insert(0, HERE)
_argv = sys.argv
sys.argv = [_argv[0], DATA, os.path.join(DATA, "r0-one-capital")]
r0 = importlib.import_module("r0_one_capital")
sys.argv = _argv


def _stat(a, b, a_u, b_u, a_6, b_6):
    return {"outA30": a, "outB30": b}, {"outA30": a_u, "outB30": b_u}, {"outA30": a_6, "outB30": b_6}


def test_judge_rule():
    assert r0.judge(*_stat(4, 1, 3, 1, 2, 0)).startswith("YES above")       # 3 more above, the sign holds with UAI out and six out
    assert r0.judge(*_stat(1, 4, 1, 3, 0, 2)).startswith("YES below")
    assert r0.judge(*_stat(3, 1, 3, 1, 2, 0)).startswith("no")              # only 2 more: not different
    assert "UAI" in r0.judge(*_stat(5, 1, 2, 2, 2, 0))                      # UAI out cancels the gap: not different
    assert "six" in r0.judge(*_stat(5, 1, 3, 1, 1, 1))                      # six out cancels it: not different


def test_onecap_rescale():
    coin = "AGTUSDT"                                                        # base capital 3 000 $
    sub = pd.DataFrame([dict(coin=coin, cell="x", family="", table="t", trades=10, cap=6000.0, net_usd=100.0, net_pct=1.0, gp=2.0, gl=-1.0, dd=10.0, sharpe=0.1, best=1.0, worst=-1.0,
                             maxloss=2, win=60.0, mfe_med=1.0, mfe_worst=0.1, mae_med=-1.0, mae_worst=-2.0)])
    d = r0.onecap(sub)[0]
    assert abs(d.loc[coin, "net_pct"] - 100 * 100.0 / 3000) < 1e-9          # net % on the base capital
    assert abs(d.loc[coin, "dd"] - 20.0) < 1e-9                             # drawdown % x C / base capital
    assert abs(d.loc[coin, "gp"] - 4.0) < 1e-9
    assert d.loc[coin, "best"] == 1.0                                       # a trade % of one position does not move
    assert d["trades"].sum() == 10 and d.loc["UAIUSDT", "net_usd"] == 0     # a coin with no row is zero


def test_band_on_base_capital():
    agt = r0.BAND_T.loc["AGTUSDT"]
    assert abs(agt.band_pp_one_cap - 100 * agt.band_usd / 3000) < 1e-9
    assert abs(agt.band_pp_one_cap - 9.43) < 0.01                           # the critic: 9.43 on the base capital (21.05 as written)
    assert abs(agt.band_usd - agt.band_usd_file) < 0.01                     # the $ range equals the file's
    assert int(r0.BAND_T.cap_phases_differ.sum()) == 42                     # 42 of 57 coins change capital between the four phases


def test_outside_counts_do_not_depend_on_the_fixed_capital():
    T, _ = r0.load_all()
    g = T["E1 exits"]
    cur, ref = r0.onecap(g[g.cell == "stop2d"])[0], r0.onecap(g[g.cell == "base"])[0]
    s = r0.stats(r0.arr(cur), r0.arr(ref), r0.BAND1, r0.BIG, r0.K_ALL)
    d_usd = (cur.net_usd - ref.net_usd).to_numpy()
    band_usd = r0.BAND_T.band_usd.reindex(r0.COINS).to_numpy()
    assert s["outA"] == int((d_usd > band_usd).sum()) and s["outB"] == int((d_usd < -band_usd).sum())


def test_critic_recount_reproduced_with_his_band():
    T, _ = r0.load_all()
    g = T["E1 exits"]
    cur, ref = r0.onecap(g[g.cell == "ttakeI4V"])[0], r0.onecap(g[g.cell == "base"])[0]
    s = r0.stats(r0.arr(cur), r0.arr(ref), r0.BAND0, r0.BIG, r0.K_ALL)      # his band = the file's
    assert (s["outA"], s["outB"], s["outA30"], s["outB30"]) == (2, 4, 1, 1)
    assert abs(s["maxdd"] - 17.6) < 0.05 and abs(s["worst"] + 17.6) < 0.05
    base = r0.arr(ref)
    assert abs(base["dd"].max() - 53.6) < 0.01 and abs(base["net_pct"].min() + 51.21) < 0.01


if __name__ == "__main__":
    for k, v in list(globals().items()):
        if k.startswith("test_"):
            v()
            print("ok", k)
