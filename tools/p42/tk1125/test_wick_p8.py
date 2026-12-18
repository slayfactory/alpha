"""Tests of the TK-1125 P8 tables on synthetic fills: the autopsy of the new bad episodes (an episode below -2 % of the coin's capital that no R0 episode below -2 % overlaps), the merge of one event over phases, the one-line-per-cell compaction.
Run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_p8.py"""
import os
import sys

import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p4_agg as a4
import wick_p8_agg as a8

CAP = {"AAA": 500.0, "BBB": 500.0}


def fills(rows):
    """rows: (sym, t_in s, t_out s, net bps) -> the frame `mkframe` gives."""
    d = pd.DataFrame(rows, columns=["sym", "t_in", "t_out", "net"])
    d["t_in"] *= 1000.0
    d["t_out"] *= 1000.0
    for c, v in (("mfe", 0.0), ("mae", -50.0), ("sd", 1), ("rung", 100.0), ("p_in", 1.0), ("level", 1.0), ("centre", 1.0), ("unit", 1.0), ("depth_pct", 2.0), ("sh_5_30", 0.4), ("sh_10_60", 0.5), ("how", 1.0), ("D", 0.0)):
        d[c] = v
    return d


def test_new_bad_episode_ignores_the_overlapping_one_and_keeps_the_new_one():
    # one position = 500 $ on a 500 $ capital: -500 bps = -5 % of the capital
    r0 = fills([("AAA", 1000, 1100, -500.0), ("BBB", 5000, 5100, 50.0)])
    ref = fills([("AAA", 1000, 1100, -800.0), ("BBB", 5000, 5100, 50.0)])
    w90 = fills([("AAA", 1010, 1090, -400.0), ("BBB", 9000, 9100, -700.0)])       # AAA overlaps R0's bad episode; BBB at 9000 s does not
    runs = {(0, "r0"): r0, (0, "ref"): ref, (0, "W90s5"): w90}
    EPS = {(0, c): a4.episodes_full(runs[(0, c)], CAP).assign(phase_ms=0, cell=c) for c in ("r0", "W90s5")}
    aut = a4.new_bad_episodes(EPS, runs, CAP, ("W90s5",), phases=(0,))
    assert list(aut.coin) == ["BBB"]
    assert abs(aut.net_pct.iloc[0] - (-7.0)) < 1e-9
    assert aut.r0_fills_same_span.iloc[0] == 0 and aut.ref_fills_same_span.iloc[0] == 0


def test_merge_events_joins_rows_of_one_coin_within_15_minutes():
    base = dict(coin="BBB", cell="W90s5", hold_min=1.0, net_pct=-7.0, fills=1, side="long", depth_pct=2.0, share_5_30=0.4, share_10_60=0.5, r0_net_pct_same_span=0.0, r0_fills_same_span=0, ref_net_pct_same_span=0.0, start_utc="x")
    aut = pd.DataFrame([dict(base, phase_ms=0, t0=9_000_000.0), dict(base, phase_ms=250, t0=9_000_000.0 + 60_000), dict(base, phase_ms=0, t0=9_000_000.0 + 20 * 60_000)])
    ev = a4.merge_events(aut)
    assert sorted(ev.rows) == [1, 2] and set(ev.coin) == {"BBB"}
    assert a4.merge_events(pd.DataFrame()).empty


def test_compact8_one_row_per_cell_with_four_phases():
    S = pd.DataFrame([dict(cell="W90s5", phase_ms=p, dd_max=10.0 + p / 250, dd_max_exUAI=9.0, mtm_max=12.0, worst10_loss_pp_exUAI=30.0, money_pct_r0_same_phase=100.0 + p / 250, money_pct_ref_same_phase=90.0) for p in (0, 250, 500, 750)])
    RU = pd.DataFrame([dict(cell="W90s5", phase_ms=p, lower=(p < 500)) for p in (0, 250, 500, 750)])
    c = a8.compact8(S, RU)
    assert len(c) == 1 and c.lower.iloc[0] == "2 of 4"
    assert c.dd.iloc[0] == "10.0 / 11.0 / 12.0 / 13.0" and c.money_r0.iloc[0] == "100.0 / 101.0 / 102.0 / 103.0"
