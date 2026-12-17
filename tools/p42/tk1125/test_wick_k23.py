"""Tests of wick_k23_agg.py (TK-1125 K2 + K3): the walk-forward pick uses only fills closed strictly before the window start, fewer than MINF earlier h6c fills -> the h6c cell, the argmax of the earlier $ among the candidates,
an equal score -> h6c, the null of a coin with every window thin equals the h6c $ exactly.
Run on srv: `cd /data/tk1125/code-k23 && /data/tk592/venv/bin/python -m pytest test_wick_k23.py`."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_k23_agg as ka


def _fills(rows):
    """rows: (cell, D, t_in, t_out, usd) -> the frame coin_picks reads."""
    return pd.DataFrame(rows, columns=["cell", "D", "t_in", "t_out", "usd"])


def _coin(n_base, base_usd=1.0, lead=None):
    """n_base h6c fills closing at 1000, 2000, ...; cell `lead` earns 5 $ a fill, the others 0 (or the base)."""
    rows = []
    for i in range(n_base):
        for v in range(len(ka.NAMES)):
            usd = base_usd if v == 0 else (5.0 if v == lead else 0.0)
            rows.append((v, 0.0, 500.0 * i, 1000.0 * (i + 1), usd))
    return _fills(rows)


def test_thin_evidence_takes_h6c():
    g = _coin(ka.MINF - 1, lead=1)
    picks, thin = ka.coin_picks(g, np.array([1e9]))
    assert thin[0] and all(picks[s][0] == 0 for s in ka.SWITCH)


def test_argmax_of_earlier_dollars_per_switch():
    g = _coin(ka.MINF + 2, lead=1)                                   # cell 1 = f0.5 leads every candidate set it is in
    picks, thin = ka.coin_picks(g, np.array([1e9]))
    assert not thin[0]
    assert picks["K2"][0] == 1
    g = _coin(ka.MINF + 2, lead=4)                                   # cell 4 = react
    picks, _ = ka.coin_picks(g, np.array([1e9]))
    assert picks["K3"][0] == 4 and picks["K23"][0] == 4 and picks["K2"][0] == 0     # h6c earns 1 $ a fill, f0.5 / f2 earn 0


def test_equal_scores_take_h6c():
    g = _coin(ka.MINF + 2, base_usd=0.0, lead=None)
    picks, _ = ka.coin_picks(g, np.array([1e9]))
    assert all(picks[s][0] == 0 for s in ka.SWITCH)


def test_no_look_ahead_a_fill_closing_at_or_after_D_is_not_used():
    g = _coin(ka.MINF + 2, lead=3)
    D = 1000.0 * (ka.MINF + 2) + 1.0                                 # after every fill closed
    a, _ = ka.coin_picks(g, np.array([D]))
    late = _fills([(3, D, D, D + 5.0, -1e6), (4, D, D, D, 1e6)])     # closes after D / exactly at D: both must be ignored
    b, _ = ka.coin_picks(pd.concat([g, late], ignore_index=True), np.array([D]))
    assert a["K3"][0] == b["K3"][0] == 3 and a["K23"][0] == b["K23"][0]


def test_pick_changes_only_after_the_closing_time():
    g = _coin(ka.MINF + 2, lead=2)
    wins = np.array([1000.0 * (ka.MINF + 1) + 1.0, 1000.0 * (ka.MINF + 2) + 1.0])    # before / after the last fill closes
    picks, thin = ka.coin_picks(g, wins)
    assert thin.tolist() == [False, False]                           # MINF fills closed before the first window
    assert picks["K2"].tolist() == [2, 2]
