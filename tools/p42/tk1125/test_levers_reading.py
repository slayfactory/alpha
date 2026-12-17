"""Tests of levers_reading.py: the tables of the turbo-critic's L4 FIX list and the per-coin walk-forward (the setting of an episode is chosen from the coin's EARLIER episodes only)."""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers_reading as rd


def fills(rows):
    """rows: (sym, k, usd, how, t_in, dur_s); columns of the aggregation's fills frame."""
    df = pd.DataFrame(rows, columns=["sym", "k", "usd", "how", "t_in", "dur"])
    df["ep"] = df["sym"] + "|" + df["k"].astype(str)
    df["w"] = 0
    df["sd"] = 1
    df["rung"] = 0
    df["t_out"] = df["t_in"] + df["dur"] * 1000.0
    return df


def test_add_wick_distance_and_since():
    f = fills([("AAA", 0, 1.0, 0, 10_000_000.0, 1.0), ("AAA", 0, -1.0, 2, 10_500_000.0, 600.0), ("BBB", 0, 2.0, 0, 5_000.0, 1.0)])
    TX = {"AAA": (np.array([9_999_000.0, 20_000_000.0]), np.array([0, 1]))}
    g = rd.add_wick(f, TX)
    assert abs(g["wd"].iloc[0] - 1.0) < 1e-9 and abs(g["wd"].iloc[1] - 501.0) < 1e-9 and np.isnan(g["wd"].iloc[2])
    assert abs(g["since"].iloc[0] - 1.0) < 1e-9 and abs(g["since"].iloc[1] - 501.0) < 1e-9
    sp = rd.split_stats(g)
    assert sp["wick_n"] == 1 and sp["mid_n"] == 1 and sp["far_n"] == 0 and sp["le10_n"] == 2 and sp["gt10_n"] == 1


def test_placebo_splits_the_changed_episodes_by_the_number_of_fills():
    ch = pd.DataFrame(dict(base_fills=[3, 2, 0], lever_fills=[3, 5, 4], delta=[10.0, -3.0, 7.0]))
    p = rd.placebo(ch)
    assert p == dict(same_n=1, same_usd=10.0, other_n=2, other_usd=4.0)


def test_per_coin_walk_forward_uses_only_earlier_episodes():
    # coin X: the setting S earns +10 in episodes 0 and 1 and -50 in episode 2 and 3, the base 0 everywhere.
    base = fills([("X", k, 0.0, 0, 1e9 + k, 1.0) for k in range(4)])
    s = fills([("X", 0, 10.0, 0, 1e9, 1.0), ("X", 1, 10.0, 0, 1e9 + 1, 1.0), ("X", 2, -50.0, 0, 1e9 + 2, 1.0), ("X", 3, -50.0, 0, 1e9 + 3, 1.0)])
    df, P, _ = rd.per_coin_family(base, [("S", s)])
    r = df.iloc[0]
    # no choice before MIN_EARLIER = 2 earlier episodes; episode 2: earlier sum of S = +20 > base 0 -> S, -50; episode 3: earlier sum = -30 < 0 -> base, 0
    assert r["later_episodes"] == 2 and r["usd_chosen_later"] == -50.0 and r["usd_base_later"] == 0.0 and r["later_down"] == 1 and r["later_up"] == 0
    assert r["chosen_for_the_last_episode"] == "base" and r["times_not_base"] == 1 and r["best_setting_over_all_episodes"] == "S" and r["usd_best_setting_over_all"] == -80.0
    a, b = rd.per_coin_summary(df)
    assert a == (0, 0, 1, 1) and b == (0, 0, 0, 0)                            # one coin, worse than its base; it has 4 episodes (< 5): not in the second count


def test_per_coin_lists_coins_with_five_episodes_first():
    rows = [("A", k, 1.0, 0, 1e9 + k, 1.0) for k in range(3)] + [("B", k, 1.0, 0, 1e9 + k, 1.0) for k in range(6)]
    base = fills(rows)
    df, _, _ = rd.per_coin_family(base, [("S", fills(rows))])
    assert df["coin"].tolist() == ["B", "A"] and df["episodes"].tolist() == [6, 3]


def test_same_fill_table_identity():
    def cmp(base, fl):
        m = base[["w", "sd", "rung", "t_in", "usd"]].merge(fl[["w", "sd", "rung", "t_in", "usd"]], on=["w", "sd", "rung", "t_in"], how="outer", suffixes=("_b", "_l"), indicator=True)
        m["delta"] = m["usd_l"].fillna(0.0) - m["usd_b"].fillna(0.0)
        return m
    base = fills([("X", 0, 5.0, 0, 100.0, 1.0), ("X", 0, -9.0, 2, 200.0, 600.0), ("X", 0, 3.0, 0, 300.0, 1.0)])
    rule = fills([("X", 0, 5.0, 0, 100.0, 1.0), ("X", 0, -2.0, 2, 200.0, 5.0), ("X", 0, 4.0, 0, 400.0, 1.0)])
    t = rd.same_fill_table(base, [("R", rule)], cmp)
    r = t.iloc[0]
    assert r["same_fills"] == 2 and abs(r["same_fills_change_usd"] - 7.0) < 1e-9 and r["base_only_fills"] == 1 and abs(r["base_only_usd"] - 3.0) < 1e-9 and r["rule_only_fills"] == 1 and abs(r["rule_only_usd"] - 4.0) < 1e-9
    assert abs(r["check"]) < 1e-9


def test_clock_table_keeps_the_sign_in_both_halves():
    be = fills([("X", k, 1.0, 0, 1e9 + k, 1.0) for k in range(6)])
    ch = pd.DataFrame(dict(ep=[f"X|{k}" for k in range(6)], delta=[2.0, 3.0, 1.0, 4.0, 5.0, 6.0], base_fills=1, lever_fills=1))
    t = rd.clock_table(be, [("rule", ch)])
    r = t.iloc[0]
    assert r["coins_better"] == 1 and r["coins_worse"] == 0 and r["episodes_better"] == 6 and r["on_base_up_episodes_usd"] == 21.0
    assert r["coins_ge4_changed"] == 1 and r["kept_better_in_both_halves"] == 1 and r["kept_worse_in_both_halves"] == 0


def test_walk_forward_leaves_out_a_fill_closed_after_the_decision():
    # coin X, three episodes starting at 0 / 1e6 / 2e6 ms. Setting S: -5 in episode 0 (closed at once), +50 in episode 1 but that fill closes at 2e6 + 5 ms, AFTER the start of episode 2, where the setting for episode 2 is chosen.
    # Unguarded: earlier sum of S = +45 > the base 0 -> S, and episode 2 gives -100. Guarded: only -5 is known -> the base, 0.
    starts = {"X|0": 0.0, "X|1": 1e6, "X|2": 2e6}
    base = fills([("X", k, 0.0, 0, 1e6 * k + 10.0, 1.0) for k in range(3)])
    s = fills([("X", 0, -5.0, 0, 10.0, 1.0), ("X", 1, 50.0, 0, 1e6 + 10.0, 1.0), ("X", 2, -100.0, 0, 2e6 + 10.0, 1.0)])
    s.loc[1, "t_out"] = 2e6 + 5.0
    dfu, _, _ = rd.per_coin_family(base, [("S", s)])
    dfg, _, det = rd.per_coin_family(base, [("S", s)], starts)
    assert dfu.iloc[0]["usd_chosen_later"] == -100.0 and dfu.attrs["guard"]["decisions"] == 0
    r = dfg.iloc[0]
    assert r["usd_chosen_later"] == 0.0 and r["usd_chosen_later_unguarded"] == -100.0 and r["choice_changed_by_guard"] == 1 and r["fills_removed"] == 1 and r["chosen_for_the_last_episode"] == "base"
    g = dfg.attrs["guard"]
    assert g["decisions"] == 1 and g["decisions_with_a_removed_fill"] == 1 and g["removed_fill_decision_pairs"] == 1 and g["distinct_setting_fills_removed"] == 1 and g["distinct_base_fills_removed"] == 0 and g["choice_changed"] == 1
    # a fill closed before the start of the decided episode stays in
    s2 = s.copy()
    s2.loc[1, "t_out"] = 2e6 - 5.0
    dfg2, _, _ = rd.per_coin_family(base, [("S", s2)], starts)
    assert dfg2.iloc[0]["usd_chosen_later"] == -100.0 and dfg2.attrs["guard"]["removed_fill_decision_pairs"] == 0 and dfg2.iloc[0]["choice_changed_by_guard"] == 0


def test_shuffle_null_of_the_count():
    # a coin that chose the same setting in every later episode cannot change under a shuffle: the null is the observed count
    same = (np.array([[0.0, 5.0], [0.0, 7.0], [0.0, 1.0]]), np.array([1, 1, 1]), 5)
    out = rd.per_coin_null({"A": same}, draws=200)
    assert out["all"][:5] == (1, 1.0, 1.0, 1.0, 200) and out["ge5"][5] == 1
    # a coin that chose +10 where it paid and the base where S loses: shuffled, half the draws put S on the losing episode
    mixed = (np.array([[0.0, 10.0], [0.0, -20.0]]), np.array([1, 0]), 2)
    out = rd.per_coin_null({"B": mixed}, draws=1000)
    assert out["all"][0] == 1 and out["all"][1] == 0.0 and out["all"][3] == 1.0 and 350 < out["all"][4] < 650 and out["ge5"][5] == 0
