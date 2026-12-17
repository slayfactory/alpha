"""Tests of wick_page_export.py: the GMT+4 month edges, the per-second high / low / last, the episode file round trip, the «at the wick» rule, the $ check, the window columns against levers.py."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_page_export as w


def test_parse_and_months():
    assert w.parse_ms("14.10.2026 00:00:00") == w.month_ms("2026-10")[0]
    a, b = w.month_ms("2026-10")
    assert b == w.parse_ms("14.11.2026 00:00:00") and b - a == 31 * 86_400_000
    assert w.month_ms("2026-12")[1] == w.parse_ms("14.01.2027 00:00:00")
    assert w.month_label("2026-10") == "14.10 – 13.11.2026"
    assert w.month_label("2026-09") == "14.09 – 13.10.2026"


def test_second_series_keeps_every_extreme():
    t = np.array([10_100, 10_200, 10_900, 12_500, 12_600], np.int64)
    p = np.array([100, 90, 95, 120, 110], np.int64)
    hi, lo, last = w.second_series(t, p, 10_000, 4)
    assert hi[0] == 100 and lo[0] == 90 and last[0] == 95            # second 0: prints at 100, 90, 95 -> the wick low 90 is kept
    assert hi[1] == lo[1] == last[1] == 95                           # empty second carries the last print
    assert hi[2] == 120 and lo[2] == 110 and last[2] == 110
    assert last[3] == 110


def test_pack_round_trip():
    last = np.array([5, 6, 6, 9], np.int64)
    up = np.array([0, 1, 0, 2], np.int64)
    buf = w.pack_episode({"coin": "X", "n": 4}, [("last", last, True), ("up", up, False)])
    meta, a = w.unpack_episode(buf)
    assert meta["coin"] == "X" and a["last"].tolist() == last.tolist() and a["up"].tolist() == up.tolist()


def test_nearest_wick_and_at_wick_rule():
    wt = np.array([1_000.0, 50_000.0])
    j, d = w.nearest_wick(wt, 51_500.0)
    assert j == 1 and d == 1_500.0 and abs(d) <= w.AT_WICK_MS
    j, d = w.nearest_wick(wt, 47_000.0)
    assert j == 1 and d == -3_000.0 and abs(d) > w.AT_WICK_MS        # 3 s before the extreme is NOT at the wick
    assert w.nearest_wick(np.zeros(0), 5.0) == (-1, None)


def test_usd_check_maker_and_taker():
    # a buy at 100, exit at 101 by a maker target: 1 % of 500 $ = 5 $ minus 2 x 1.4 bps of 500 $ = 0.14 $
    a, b = w.usd_check(1, 100.0, 101.0, 0)
    assert abs(a - (5.0 - 0.14)) < 1e-9 and b < a
    a, b = w.usd_check(-1, 100.0, 99.0, 2)                          # a sell, a time-out taker exit: 3.5 bps on the exit leg
    assert abs(a - (5.0 - (1.4 + 3.5) * 0.05)) < 1e-9


def test_window_columns_match_levers():
    import levers as lv
    assert tuple(lv.WCOLS) == w.WCOLS


def test_chains():
    tk = np.array([0, 1_000, 200_000_000], np.int64)
    s, e = w.chains(tk, w.H24_MS)
    assert s.tolist() == [0, 200_000_000] and e[0] == 1_000 + w.H24_MS


# ------------------------------------------------------------------ run layers (wick_page_runs.py)
import json
import tempfile

import pandas as pd

import wick_page_runs as r


def _fills(rows):
    cols = ["coin", "D", "setting", "vid", "sd", "rung", "d_sig", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre", "usd", "ep", "sym", "k", "t_out_p", "p_out_p", "how_p", "usd_p"]
    return pd.DataFrame(rows, columns=cols)


def test_run_fills_selects_setting_period_and_exit_columns():
    lo = r.ENTRY_FROM_MS
    rows = [[5, 1.0, 8, 0, 1.0, 0, 40.0, lo + 10, 1.0, lo + 20, 1.1, 0.0, 9.0, 0.99, 1.2, 4.0, "AAA|2", "AAA", 2, lo + 30, 1.05, 9.0, 2.0],
            [5, 1.0, 8, 2, -1.0, 2, 80.0, lo - 1, 1.0, lo + 5, 0.9, 2.0, -9.0, 1.01, 0.8, -4.0, "AAA|2", "AAA", 2, lo + 6, 0.95, 0.0, -3.0],   # before the period
            [5, 1.0, 4, 0, 1.0, 1, 55.0, lo + 11, 2.0, lo + 21, 2.1, 0.0, 9.0, 1.99, 2.2, 7.0, "AAA|2", "AAA", 2, lo + 31, 2.05, 0.0, 6.0]]    # another setting
    with tempfile.TemporaryDirectory() as d:
        import os
        os.makedirs(f"{d}/run")
        _fills(rows).to_csv(f"{d}/run/fills.csv.gz", index=False)
        spec = dict(dir="run", setting=8, exit="")
        F = r.run_fills(spec, d)
        assert len(F) == 1 and F["usd"].iloc[0] == 4.0 and F["rung"].iloc[0] == 1 and F["exit_kind"].iloc[0] == "maker at the target" and F["side"].iloc[0] == "buy"
        assert abs(F["pct_from_centre"].iloc[0] - abs(1.0 - 1.2) / 1.2 * 100) < 1e-12
        spec["exit"] = "_p"                                              # the exit columns of the rule p: its own time, price, kind code, $
        G = r.run_fills(spec, d)
        assert G["usd"].iloc[0] == 2.0 and G["price_out"].iloc[0] == 1.05 and G["exit_kind"].iloc[0] == "return-reaction cut taker"
        spec["setting"] = 99
        try:
            r.run_fills(spec, d)
            raise AssertionError("an empty setting must stop")
        except SystemExit:
            pass


def test_assign_episodes_checks_the_run_k():
    F = pd.DataFrame(dict(coin=["A", "A"], t_in_ms=[150.0, 450.0], k_run=[0, 1]))
    out = r.assign_episodes(F, {"A": [100.0, 400.0]})
    assert out["ep_ms"].tolist() == [100.0, 400.0]
    F["k_run"] = [0, 0]
    try:
        r.assign_episodes(F, {"A": [100.0, 400.0]})
        raise AssertionError("a wrong k must stop")
    except SystemExit:
        pass


def test_reconcile_per_coin_to_the_cent():
    with tempfile.TemporaryDirectory() as d:
        import os
        os.makedirs(f"{d}/run")
        pd.DataFrame(dict(coin=["A", "B", "C"], usd_headline=[3.0, -1.0, 0.0])).to_csv(f"{d}/run/pc.csv", index=False)
        spec = dict(dir="run", recon=dict(file="pc.csv", col="usd_headline"))
        F = pd.DataFrame(dict(coin=["A", "A", "B"], usd=[1.0, 2.0, -1.0]))
        ok, rows, worst = r.reconcile(spec, d, F)
        assert ok and worst < 1e-12 and len(rows) == 3
        F.loc[0, "usd"] = 1.02
        ok, rows, worst = r.reconcile(spec, d, F)
        assert not ok and abs(worst - 0.02) < 1e-9
        pd.DataFrame(dict(coin=["A", "A"], setting=[3, 4], usd=[3.0, 99.0])).to_csv(f"{d}/run/pc2.csv", index=False)       # a per-setting csv: the rows of the setting only
        ok, _, _ = r.reconcile(dict(dir="run", recon=dict(file="pc2.csv", col="usd", where={"setting": 3})), d, pd.DataFrame(dict(coin=["A"], usd=[3.0])))
        assert ok


def test_move_ranges_and_counts_before_the_second():
    t = np.array([100, 600, 1_200, 1_900, 3_500], np.int64)
    p = np.array([10.0, 12.0, 11.0, 9.0, 20.0])
    r1, r10 = r.move_ranges(t, p, 0, 6)
    assert r1[0] == 0 and r1[1] == 2.0 and r1[2] == 2.0 and r1[3] == 0.0 and r1[4] == 0.0     # second 0 = (10, 12), second 1 = (11, 9), second 2 empty, second 3 = (20)
    assert r10[2] == 3.0 and r10[4] == 11.0 and r10[1] == 2.0                                   # the last 10 s BEFORE the second: 9 .. 12, then 9 .. 20
    n1, n10 = r.move_counts(t, 0, 6)
    assert n1.tolist() == [0, 2, 2, 0, 1, 0] and n10[5] == 5.0 and n10[1] == 2.0


def test_trigger_arms_on_a_jump_and_pulls_on_fade():
    ns1 = 2500
    x1 = np.zeros(ns1)
    x1[:] = 1.0
    x1[2000] = 50.0                                                      # one jump second
    x10 = np.full(ns1, 5.0)
    x10[2000:2010] = 80.0                                                # the 10-s statistic stays high for 10 s, then is back at its median
    st = r.trig_state("range", 0.99, x1, x10, x1, x10, 0.5, 1900, 2400)
    assert st[1999] == 0 and st[2000] == 1 and st[2009] == 1 and st[2010] == 0 and st[2011] == 0
    assert (st[:1900] == 0).all() and (st[2400:] == 0).all()
    st2 = r.trig_state("range", 0.99, np.full(ns1, 1.0), x10, x1, x10, 0.5, 1900, 2400)     # no jump above the floor 2 ticks (1.0): nothing is armed
    assert st2.sum() == 0


def test_intervals_and_burst_excursions():
    m = np.array([0, 1, 1, 0, 1, 0, 0, 1], np.int8)
    assert r.intervals(m, 5_000) == [[6_000, 8_000], [9_000, 10_000], [12_000, 13_000]]
    t = np.array([100, 1_100, 2_100, 3_100], np.int64)
    p = np.array([10.0, 8.0, 9.0, 10.0])
    y = np.array([10.0, 10.0, 8.0, 9.0, 10.0])
    c = np.full(5, 10.0)
    eb, es = r.burst_excursions(t, p, 0, 5, y, c, 3)
    assert eb[3] == 2.0 and es[3] == 0.0 and eb[0] == 0.0                                      # at second 3 the last 3 s reached 8: 2 under the centre; nothing above
    assert eb[4] == 2.0                                                                          # second 4 still sees 8 (seconds 1 .. 3)


def test_level_at_rounds_away_from_the_centre_and_floors():
    assert abs(r.level_at(1, 40.0, 10.0, 0.0075, 0.0075, 0.01) - 9.70) < 1e-9                    # buy: 10 - 40 x 0.0075 = 9.70, floor to the tick
    assert abs(r.level_at(1, 2.0, 10.0, 0.123, 0.01, 0.01) - 9.75) < 1e-9                        # 10 - 0.246 = 9.754 -> 9.75 (down)
    assert abs(r.level_at(-1, 2.0, 10.0, 0.123, 0.01, 0.01) - 10.25) < 1e-9                      # 10 + 0.246 = 10.246 -> 10.25 (up)
    assert r.level_at(1, 2.0, 10.0, 0.0, 0.01, 0.01) != r.level_at(1, 2.0, 10.0, 0.0, 0.01, 0.01)    # a zero unit: no rung (NaN)
    assert r.level_at(1, 1.5, 10.0, 0.1, 0.1, 0.01, dfloor=15.0) != r.level_at(1, 1.5, 10.0, 0.1, 0.1, 0.01, dfloor=15.0)   # 0.15 under the centre < 15 sigma: no rung


def test_specs_are_complete_and_titles_russian():
    specs = r.load_specs()
    assert list(specs) == list(r.LAYER_ORDER)
    for k, v in specs.items():
        for key in ("title", "note", "dir", "setting", "rungs", "gate", "recon", "arm_ref"):
            assert key in v, (k, key)
        assert any("а" <= ch.lower() <= "я" for ch in v["title"]), k
    assert specs["v3trig"]["title"] == "Включение в начале всплеска" and specs["v3rung"]["rungs"]["kind"] == "burst"
