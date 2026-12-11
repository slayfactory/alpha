"""TK-989 gate G-plant (a): synthetic unit tests of tools/p42/tk989/lib989.py (window edges, size match, side, signs, labels, bootstrap)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk989"))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk984"))
import lib989 as L  # noqa: E402
import sim984 as S  # noqa: E402

E8 = 1e8


def tape(rows):
    """rows (t, price, usd, taker_buy) -> arrays as the .tk reader returns them."""
    t = np.array([r[0] for r in rows], np.int64)
    p = np.array([round(r[1] * E8) for r in rows], np.int64)
    v = np.array([r[2] for r in rows], np.float64)
    tb = np.array([r[3] for r in rows], bool)
    return t, p, v, tb


def test_window_edges_exclude_arrival_include_upper():
    t, p, v, tb = tape([(1000, 10.0, 100, True), (1001, 10.1, 100, True), (1050, 10.2, 100, True), (1051, 10.3, 100, True)])
    px, flow = L.window_vwap(t, p, v, tb, 1000, 0, 50, 150, True)  # (1000, 1050]: prints at 1001, 1050
    assert flow == 200 and abs(px / E8 - (150 / (100 / 10.1 + 50 / 10.2))) < 1e-6
    px2, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 200, True)
    assert abs(px2 / E8 - 200 / (100 / 10.1 + 100 / 10.2)) < 1e-6
    # t == A is never used; t == A + 50 is
    px3, flow3 = L.window_vwap(t, p, v, tb, 1000, 0, 49, 50, True)
    assert abs(px3 / E8 - 10.1) < 1e-9 and flow3 == 100


def test_thin_window_is_nan_and_size_match_pro_rata():
    t, p, v, tb = tape([(1001, 10.0, 60, True), (1010, 11.0, 60, True)])
    px, flow = L.window_vwap(t, p, v, tb, 1000, 0, 50, 200, True)
    assert np.isnan(px) and flow == 120
    px, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 90, True)  # 60 at 10.0 + 30 at 11.0
    assert abs(px / E8 - 90 / (60 / 10.0 + 30 / 11.0)) < 1e-6
    px, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 60, True)  # first print alone
    assert abs(px / E8 - 10.0) < 1e-9


def test_side_filter_exit_buy_vs_entry_sell():
    t, p, v, tb = tape([(1001, 10.0, 100, False), (1002, 10.5, 100, True), (1003, 9.9, 100, False)])
    px_buy, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 100, True)
    px_sell, _ = L.window_vwap(t, p, v, tb, 1000, 0, 50, 100, False)
    assert abs(px_buy / E8 - 10.5) < 1e-9 and abs(px_sell / E8 - 10.0) < 1e-9
    assert L.first_print(t, p, tb, 1000, True) == (10.5 * E8, 2.0)
    assert L.first_print(t, p, tb, 1000, False) == (10.0 * E8, 1.0)
    assert L.last_print(t, p, tb, 1003, False) == 9.9 * E8
    assert L.last_print(t, p, tb, 1002, False) == 10.0 * E8
    assert np.isnan(L.last_print(t, p, tb, 1000, True))


def test_dev_signs_and_closer_labels():
    assert L.dev_bps(101.0, 100.0, True) == 100.0 and L.dev_bps(101.0, 100.0, False) == -100.0  # buy pays more = worse; sell gets more = better
    dE, dB = np.array([-3.0, -10.0, -4.0]), np.array([20.0, -9.5, 4.2])
    assert list(L.closer(dE, dB)) == ["E", "T", "T"]
    assert list(L.closer(np.array([-20.0]), np.array([2.0]))) == ["B"]


def test_day_block_bootstrap_known_set():
    day = np.repeat(np.arange(40), 3)
    a = np.full(120, 2.0)
    b = np.full(120, 1.0)
    pt, lo, hi = L.day_boot(day, a, b, fn=lambda x, y: x / y)
    assert pt == 2.0 and lo == 2.0 and hi == 2.0
    rng = np.random.default_rng(1)
    x = rng.normal(5.0, 1.0, 400)
    d = np.repeat(np.arange(100), 4)
    pt, lo, hi = L.day_boot(d, x, np.ones(400), fn=lambda s, n: s / n)
    assert lo < pt < hi and hi - lo < 0.8 and abs(pt - x.mean()) < 1e-9


def test_find_groups_runs_size_and_e_rule():
    # buyer rows: ms 1000 two rows (one run, 60 + 60 $), ms 1020 one row 500 $, an opposite row splits a same-ms run
    rows = [(900, 10.0, 50, True), (1000, 10.1, 60, True), (1000, 10.2, 60, True), (1005, 9.0, 10, False), (1005, 10.3, 400, True),
            (1005, 10.4, 400, True), (1020, 10.5, 500, True), (3000, 11.0, 900, True)]
    t, p, v, tb = tape(rows)
    gs = L.find_groups(t, p, v, tb, 1010, 100, True)
    # runs: (1000, 120 $), (1005 after the opposite row, 800 $), (1020, 500 $); 900 is 50 $ < 100; 3000 is outside
    assert [g["t"] for g in gs] == [1005, 1000, 1020] or [g["t"] for g in gs] == [1005, 1020, 1000]
    g1000 = [g for g in gs if g["t"] == 1000][0]
    assert abs(g1000["top"] - 10.1 * E8) < 1 and g1000["G"] == 120 and abs(g1000["e_price"] - 10.0 * E8) < 1
    assert abs(g1000["vwap"] / E8 - 100 / (60 / 10.1 + 40 / 10.2)) < 1e-6
    g1005 = [g for g in gs if g["t"] == 1005][0]
    assert g1005["G"] == 800 and abs(g1005["e_price"] - 10.2 * E8) < 1  # the last same-side row before the run (the opposite row does not count)
    assert L.tick_e8(p) == 10_000_000


def test_book_rule_freshens_from_tb_not_beyond_t_and_walks_n():
    # asks: 100.0 x 1.0 coin, 100.5 x 5 coins (q in 1e-3 units); a vendor buy print of 0.6 coin at 100.0 at ms 1100 eats the top
    asks = [(int(100.0 * E8), 1000), (int(100.5 * E8), 5000)]
    bids = [(int(99.5 * E8), 5000)]
    vtape = [(1100, int(100.0 * E8), 600, False), (1300, int(100.0 * E8), 400, False)]
    vt = np.array([x[0] for x in vtape])
    # t = 1100: the print AT t is the group's own, never freshened -> full book, VWAP of 50 $ = 100.0
    v, top, exh = L.book_rule(bids, asks, vtape, vt, 1000, 1100, 50.0, True, 0, S.freshen, S.walk_usd)
    assert abs(v / E8 - 100.0) < 1e-9 and top == int(100.0 * E8) and not exh
    # t = 1200: the print at 1100 is in -> 0.4 coin left at 100.0 (40 $), then 10 $ at 100.5
    v, top, exh = L.book_rule(bids, asks, vtape, vt, 1000, 1200, 50.0, True, 0, S.freshen, S.walk_usd)
    assert abs(v / E8 - 50.0 / (40.0 / 100.0 + 10.0 / 100.5)) < 1e-6
    # B' from tb - W: a print before tb inside W is also applied (a double count by construction)
    v2, _, _ = L.book_rule(bids, asks, vtape, vt, 1150, 1200, 50.0, True, 100, S.freshen, S.walk_usd)
    v3, _, _ = L.book_rule(bids, asks, vtape, vt, 1150, 1200, 50.0, True, 0, S.freshen, S.walk_usd)
    assert abs(v3 / E8 - 100.0) < 1e-9 and v2 > v3  # W = 100 pulls the 1100 print in; W = 0 does not
    # a sell leg walks the bids; exhausted flag when N exceeds the book
    v, top, exh = L.book_rule(bids, asks, vtape, vt, 1000, 1200, 1e6, False, 0, S.freshen, S.walk_usd)
    assert exh and top == int(99.5 * E8)


def test_stale_group_dropped_from_b_verdict():
    # a group at A + 600 with the book age t - tb = 700 > L_B = 100 is read by neither B nor B'; at t - tb = 90 it is
    ages = np.array([90, 700, 100, 101])
    assert list(L.fresh_enough(ages, 100)) == [True, False, True, False]
    assert L.age_bucket(25, L.AGE_B) == "<=25" and L.age_bucket(26, L.AGE_B) == "25-100" and L.age_bucket(1000, L.AGE_B) == "250-1000"
    assert L.age_bucket(0, L.AGE_E) == "<=5" and L.age_bucket(5, L.AGE_E) == "<=5" and L.age_bucket(5.1, L.AGE_E) == "5-50" and L.age_bucket(900, L.AGE_E) == ">500"
    assert L.tick_bucket(0.5) == "<1" and L.tick_bucket(1.0) == "1-5" and L.tick_bucket(5.0) == "1-5" and L.tick_bucket(5.1) == ">5"


def test_era_and_tick_whole_file():
    assert [L.era(d) for d in ("2025-08-12", "2025-08-13", "2026-04-12", "2026-04-13", "2026-05-11", "2026-05-12")] == ["100ms", "50ms", "50ms", "step", "step", "25ms"]
    assert L.W_ERA == {"100ms": 100, "50ms": 50, "step": 50, "25ms": 25}
    # the gcd of the whole file: steps 3 and 5 ticks seen late in the file give tick 1, a slice with steps 4, 6 would say 2
    p = np.array([100, 104, 110, 114, 116, 121], dtype=np.int64) * 10_000_000
    assert L.tick_e8(p) == 10_000_000


def test_plant_tape_lambda_and_pipeline_identity():
    levels = [(int(100.0 * E8), 1000), (int(100.4 * E8), 5000)]  # 100 $ at 100.0, then 100.4
    pe = 100.1 * E8
    for lam, want in ((0.0, 100.1), (1.0, None), (0.5, None)):
        t, p, v, tb = L.plant_tape(10_000, 150.0, True, pe, levels, lam)
        gs = L.find_groups(t, p, v, tb, 10_000, 150.0, True)
        assert len(gs) == 1 and gs[0]["dt"] == 10 and abs(gs[0]["G"] - 150.0) < 1e-6
        assert abs(gs[0]["e_price"] - pe) < 1 and gs[0]["e_t"] == 9_800  # the E-rule row is the planted one at A - 200
        book_vwap = 150.0 / (100.0 / 100.0 + 50.0 / 100.4)
        if lam == 0.0:
            assert abs(gs[0]["vwap"] / E8 - want) < 1e-6 and abs(gs[0]["top"] - pe) < 1
        if lam == 1.0:
            assert abs(gs[0]["vwap"] / E8 - book_vwap) < 1e-6 and abs(gs[0]["top"] / E8 - 100.0) < 1e-9
        if lam == 0.5:
            assert abs(gs[0]["vwap"] / E8 - (0.5 * 100.1 + 0.5 * book_vwap)) < 0.01
    # exhausted book: the group still sums to N
    t, p, v, tb = L.plant_tape(0, 1e4, False, pe, levels, 1.0)
    assert abs(v[1:].sum() - 1e4) < 1e-6 and not tb.any()
