"""TK-1107 2A: the pure parts of the stop readers (money model, cover / tightened-stop acts, BTC bounce fire, tape rules, bar-close record, situational stop, age flags, aggregation) on synthetic paths."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk1107"))
import w2a_lib as W  # noqa: E402
import w2a_rules as R  # noqa: E402

N = 3000


def trade(**kw):
    t = dict(id="X-1", sym="X", mo="2026-01", unseen=0, cl="small", kind="rt", pnl=0.0, e8=100_000_000.0, L8=99_900_000.0, sig=1_000_000, ent=1_000_004, ext=1_000_004 + 900_000, lot2=0, t2=0, p2=0,
             lo24=80_000_000.0, pxe=100_000_000.0)
    t.update(kw)
    return t


def z_flat(n=N, p=100_000_000):
    z = {k: np.full(n, p, np.int64) for k in ("s_last", "s_hi", "s_lo")}
    z["s_sv"] = np.zeros(n, np.float32)
    z["s_cnt"] = np.ones(n, np.int32)
    z["b60_sv"] = np.full(1456, 900.0, np.float32)
    z["b60_atr"] = np.full(1456, 100_000.0)
    return z


def test_act_money_one_lot_flat_cover_costs_the_two_fees():
    tr = trade(pnl=0.0)
    dpp, dpd = W.act_money(tr, tr["ent"] + 5000, 100_000_000)
    assert abs(dpp - (-100.0 * 0.5 * W.FT * 2)) < 1e-9 and abs(dpd) < 1e-12


def test_act_money_second_lot_counts_only_when_filled_by_the_act():
    tr = trade(lot2=1, t2=1_100_000, p2=100_500_000, pnl=-1.0)
    a = W.act_money(tr, 1_050_000, 99_000_000)[0]          # lot 2 not yet filled: only lot 1
    b = W.act_money(tr, 1_200_000, 99_000_000)[0]          # lot 2 filled: both lots
    assert abs((b - a) - W.lot_net_pp(99_000_000, 100_500_000)) < 1e-9


def test_cover_at_takes_the_last_print_of_the_bin_holding_decision_plus_4ms_and_needs_an_open_position():
    tr = trade()
    z = z_flat()
    z["s_last"] = 100_000_000 + np.arange(N, dtype=np.int64) * 1000
    t_dec = tr["ent"] + 10_000                              # end of bin 9; the order lands in bin 10
    r = W.cover_at(tr, z, t_dec)
    assert r is not None and r[1] == int(z["s_last"][10]) and r[0] == t_dec + 4
    assert W.cover_at(tr, z, tr["ext"] - 2) is None         # decision + 4 ms not before the exit


def test_tighten_at_hits_when_a_bin_high_reaches_the_new_stop_and_not_after_the_base_exit():
    tr = trade()
    z = z_flat()
    S = 101_000_000.0
    z["s_hi"][20] = 101_500_000
    z["s_lo"][20] = 100_000_000
    r = W.tighten_at(tr, z, tr["ent"] + 5000, S)
    assert r is not None and r[0] == tr["ent"] + 21_000 and r[1] == int(S * (1 + W.SLIP))
    z2 = z_flat()
    z2["s_hi"][1500] = 102_000_000                          # after the exit (900 s = bin 900)
    assert W.tighten_at(tr, z2, tr["ent"] + 5000, S) is None
    z3 = z_flat()
    z3["s_last"][5] = 101_200_000                           # already beyond the new stop at the activation (bin 5 holds decision + 4 ms)
    r3 = W.tighten_at(tr, z3, tr["ent"] + 5000, S)
    assert r3 is not None and r3[1] == 101_200_000


def test_bounce_fire_ms_is_the_tk1045_rule():
    c = np.array([10_000, 9_990, 9_980, 9_981, 9_990, 9_995], np.int64)    # the low 9980; +5 bp = 9984.99 -> the close 9990 (index 4) fires
    ms = R.bounce_fire_ms(c, 1000, 10 ** 12, 0, 5)
    assert ms == (1000 + 4 + 1) * 60_000
    assert R.bounce_fire_ms(c, 1000, 10 ** 12, 100, 5) is None             # needs a 100 bp drop from the high: 20 bp only
    assert R.bounce_fire_ms(c, 1000, (1000 + 4 + 1) * 60_000, 0, 5) is None  # not while the position is closed


def test_tape_rules_absorption_and_dies():
    tr = trade()
    z = z_flat()
    z["s_sv"][:100] = 100.0                                 # a sell burst: 30-s sum 3000 against 2 × the reference 450 = 900
    P = R.Path(tr, z)
    assert R.a5_absorb(P, 2, "bp", 1, None)[0] == 29        # calm (flat lows): fires as soon as the window is full
    z["s_lo"][10:29] = 99_000_000                            # the price extends lower inside the first window: not calm there
    P2 = R.Path(tr, z)
    f = R.a5_absorb(P2, 2, "bp", 1, None)
    assert f is None or f[0] > 29
    z3 = z_flat()
    P3 = R.Path(tr, z3)
    assert R.a5_dies(P3, 30, 3, None, "U15") == 29           # no sells at all: below 1/3 of the reference
    assert R.a5_dies(P3, 30, 3, 100, "U15") is None          # the state filter: price not 100 bp above the fill


def test_c1_bars_touched_close_next_open_and_depth_in_atr():
    tr = trade(ent=1_800_000_000 + 10_000, ext=1_800_000_000 + 5_000_000, sig=1_800_000_000 + 9_996)
    z = z_flat()
    tf = 1800
    t0 = 1_800_000_000 - 15 * tf * 1000
    z.update({f"b{tf}_k_ent": np.int64(15), f"b{tf}_t0": np.int64(t0), f"b{tf}_ok": np.ones(64, bool), f"b{tf}_c": np.full(64, 100_300_000, np.int64), f"b{tf}_o": np.full(64, 100_400_000, np.int64),
              f"b{tf}_atr": np.full(64, 200_000.0), f"b{tf}_cnt": np.full(64, 5, np.int32)})
    for other in (300, 3600):
        z.update({f"b{other}_k_ent": np.int64(15), f"b{other}_t0": np.int64(t0), f"b{other}_ok": np.ones(64, bool), f"b{other}_c": np.full(64, 1, np.int64), f"b{other}_o": np.full(64, 1, np.int64),
                  f"b{other}_atr": np.full(64, 1.0), f"b{other}_cnt": np.full(64, 5, np.int32)})
    out = R.c1_bars(tr, z)
    r = out[30]
    assert r is not None and r["pc"] == 100_400_000 and abs(r["dL"] - (99_900_000 - 100_300_000) / 200_000.0) < 1e-9 and abs(r["adv"] - 30.0) < 1e-9
    tr2 = dict(tr, ext=1_800_000_000 + 20_000)                # exit before the first 30-min close: not touched
    assert R.c1_bars(tr2, z)[30] is None


def test_c6_speed_needs_context_and_a_fast_close():
    tr = trade(lo24=90_000_000.0)                            # fill 11.1 % above the 24-h low
    z = z_flat()
    z["s_last"][100:] = 100_400_000                          # +400 bp = 4 × ATR(1 min) 100 000 / fill... (ATR 0.1 %: 3 NATR = 300 bp)
    z["b60_atr"][14] = 100_000.0
    P = R.Path(tr, z)
    assert R.c6_speed(P, 10, 10, 3) == 100
    assert R.c6_speed(P, 12, 10, 3) is None                  # context 11.1 % < 12 %
    assert R.c6_speed(P, 0, 1, 3) is None                    # not within the first minute


def test_age_records_match_the_o20_forms():
    tr = trade(L8=99_950_000.0)
    z = z_flat()
    z["s_lo"][10] = 99_900_000                               # a print below L at age 11 s
    z["s_last"][:60] = 100_050_000                           # above the entry at 60 s
    a = R.age_records(tr, z)
    assert a[30][0] == 1 and a[30][1] == 1 and a[30][2] == 1
    assert a[1800][0] == 0                                   # life 900 s: not alive at 30 min


def test_agg_fires_classes_years_unseen_and_the_ten_best():
    trs = [trade(cl="stop", mo="2025-08"), trade(cl="win", mo="2026-02"), trade(cl="small", mo="2026-11", unseen=1)]
    a = W.agg_all(trs, [(0, 2.0), (1, -1.0), (2, 0.5)])
    assert a["cls"]["stop"] == [1, 2.0] and a["cls"]["win"] == [1, -1.0] and a["u27"] == [1, 0.5]
    assert abs(a["y25"] - 2.0) < 1e-12 and abs(a["y26"] + 1.0) < 1e-12 and abs(a["seen"] - 1.0) < 1e-12
    assert abs(a["wo3"]) < 1e-12 and abs(a["wo10"]) < 1e-12 and a["cls_u"]["small"] == [1, 0.5]
