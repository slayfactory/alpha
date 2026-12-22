"""Tests of wick_trades_export.py (numpy only): the minute columns decode as lib/bars.ts decode does, the tick columns as lib/book.ts decodeBook, the page's own sum of a fill (lib/orders.ts fillRows with the side)
returns the stored $ for a long and a short, every exit kind of the layers has a label, and the tab texts of the exporter equal the TR_RUNS of the app."""
import os
import re
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_trades_export as w

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


def decode_bars(j):
    """lib/bars.ts decode, in python: minute -> (open, high, low, close, q $) or None."""
    gap, step, prev, out = set(j["g"]), j["tick"] / 1e8, 0, []
    for k in range(j["n"]):
        if k in gap:
            out.append(None)
            continue
        o = prev + j["o"][k]
        c = o + j["c"][k]
        hi, lo = max(o, c) + j["h"][k], min(o, c) - j["l"][k]
        prev = c
        out.append((o * step, hi * step, lo * step, c * step, j["q"][k] / 100))
    return out


def test_day_minutes_and_pack_round_trip():
    day = 20_000
    base = day * w.DAY_MS
    t = np.array([base + 5_000, base + 20_000, base + 59_999, base + 60_000, base + 3 * 60_000 + 1, base + 3 * 60_000 + 2], np.int64)
    p = np.array([100_000, 90_000, 95_000, 96_000, 99_000, 97_000], np.int64) * 1000
    q = np.array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    o, h, l, c, qv, pres = w.day_minutes(t, p, q, day)
    assert pres[:5].tolist() == [True, True, False, True, False]
    assert (o[0], h[0], l[0], c[0]) == (100_000_000, 100_000_000, 90_000_000, 95_000_000) and qv[0] == 6.0
    assert (o[3], h[3], l[3], c[3]) == (99_000_000, 99_000_000, 97_000_000, 97_000_000)
    pk = w.pack_bars(o[:5], h[:5], l[:5], c[:5], qv[:5], pres[:5])
    assert pk["g"] == [2, 4] and pk["n"] == 5
    bars = decode_bars(pk)
    assert np.allclose(bars[0], (1.0, 1.0, 0.9, 0.95, 6.0))
    assert bars[2] is None and bars[4] is None
    assert np.allclose(bars[3], (0.99, 0.99, 0.97, 0.97, 11.0))       # 5 + 6 = 11 $ -> 1100 cents
    assert pk["q"][1] == 400 and pk["q"][3] == 1100


def test_ticks_round_trip():
    lo = 1_000_000
    t, p, q, s = [1_000_010, 1_000_010, 1_000_500, 1_001_000], [10_000, 10_500, 10_000, 9_500], [1, 2, 3, 4], [0, 1, 1, 0]
    tr = w.pack_ticks(t, p, q, s, 2, lo)
    t2, p2 = w.unpack_ticks(tr, lo)
    assert t2 == t and p2 == p and tr["s"] == "0110" and tr["q"] == q and tr["g"] == 500


def fill(sd, kind, pin=0.02041, pout=0.0207):
    gross, ua, ub = w.usd_parts(sd, pin, pout, kind)
    return dict(layer="base", i=1, sym="XUSDT", sd=sd, pin=pin, pout=pout, t_in=1_788_700_530_261.0, t_out=1_788_700_600_000.0, usd=ua, kind=kind, centre=0.0207), gross


def test_page_sum_long_and_short():
    for sd in (1.0, -1.0):
        for kind in w.KIND:
            f, gross = fill(sd, kind, pout=0.0207 if sd > 0 else 0.0201)
            ords = w.ords_of(f, 1_788_700_000_000, False)
            fees = gross - f["usd"]
            assert abs(w.fill_sum(ords, fees, sd > 0) - f["usd"]) < 1e-9, (sd, kind)
            # the carrier of the page: (1 - be_px / entry) * stake = fees, whatever the side
            be_px = f["pin"] * (1.0 - fees / w.POS)
            assert abs((1 - be_px / f["pin"]) * w.POS - fees) < 1e-9


def test_entry_type_from_the_fees():
    f, gross = fill(1.0, "maker at the target")
    _g, ua, ub = w.usd_parts(1.0, f["pin"], f["pout"], f["kind"])
    assert ua > ub and abs(ua - ub - (w.TK - w.MK) * w.POS / 1e4) < 1e-12


def test_every_exit_kind_has_a_label():
    src = open(os.path.join(ROOT, "tk1125", "wick_page_runs.py"), encoding="utf-8").read()
    how = re.search(r"HOW = \{(.*?)\}", src, re.S).group(1)
    for name in re.findall(r'\d+: "([^"]+)"', how):
        assert name in w.KIND, name
    codes = [v[0] for v in w.KIND.values()]
    assert len(set(codes)) == len(codes)


def test_tab_texts_equal_the_app():
    app = open(os.path.join(ROOT, "trades-app", "src", "App.tsx"), encoding="utf-8").read()
    block = re.search(r"const TR_RUNS[^=]*= \[(.*?)\];", app, re.S).group(1)
    got = re.findall(r"\['(wk-[a-z0-9-]+)', '([^']+)'\]", block)
    assert got == [(v[0], v[1]) for v in w.LAYERS.values()]


def test_centre_series_encoding_round_trips_and_checks_the_fill_second():
    """TK-1125: `ctr` = first value in steps u, then differences (lib/bars.ts decodeCentre); the check compares the centre of the grid at the decision second t_in - 4 ms with the stored centre."""
    w0 = 1_000_000_000_000
    c = 0.02 + 0.00001 * np.sin(np.arange(7500) / 400.0) + np.arange(7500) * 1e-9
    grid = dict(w0=w0, c=c)
    f = dict(t_in=w0 + 7_300_000 + 250, t_out=w0 + 7_400_000, centre=float(c[(7_300_250 - 4) // 1000]))
    ctr, ok, n, s_lo, s_hi = w.centre_of_fill(grid, f, 1000)    # the minute-bar price step 1e-5
    assert ok == 3 and n == len(ctr["c"]) == s_hi - s_lo         # equal at the fill second and (so) within the 60 s before
    assert ctr["t0"] == w0 + ((7_300_250 - w.BK_PRE_MS) // 1000) * 1000 and s_lo == (7_300_250 - w.BK_PRE_MS) // 1000
    u = ctr["u"]
    v = np.cumsum(ctr["c"]) * u                                  # decodeCentre
    s0 = (ctr["t0"] - w0) // 1000
    assert np.abs(v - c[s0:s0 + n]).max() <= u / 2 + 1e-15
    f2 = dict(f, centre=f["centre"] * (1 + 1e-6))
    assert w.centre_of_fill(grid, f2, 1000)[1] == 0             # a different stored centre is not "equal"
    f3 = dict(f, centre=float(c[(7_300_250 - 4) // 1000 - 3]))
    assert w.centre_of_fill(grid, f3, 1000)[1] == 2             # the centre of the touch second 3 s before
    assert w.centre_of_fill(None, f, 1000) == (None, 0, 0, 0, 0)


def synth_grid(ns=1200):
    """A grid of one window as `centre_grid` returns it, from a random walk: centre, sigma, the 10-s extreme and V10, the 60-s excursions."""
    import wick_page_runs as runs
    rng = np.random.default_rng(7)
    tick = 1e-5
    w0 = 1_000_000_000_000
    n = ns * 20
    t = w0 + np.sort(rng.integers(0, ns * 1000, n)).astype(np.int64)
    p = np.round(0.02 + np.cumsum(rng.normal(0, 4e-5, n)) * 0.2, 5)
    p = np.maximum(p, 0.001)
    import coin_fit as cf
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    ns1 = len(c)
    g = dict(w0=w0, c=c, sg=sg, y=y)
    g["r1"], g["r10"] = runs.move_ranges(t, p, w0, ns1)
    g["n1"], g["n10"] = runs.move_counts(t, w0, ns1)
    g["lo10"], g["hi10"], g["v10"] = runs.burst_v(t, p, w0, ns1, y, 10)
    g["eb"], g["es"] = runs.burst_excursions(t, p, w0, ns1, y, c, 60)
    return g, tick, t, p


def test_band_integers_round_trip_and_the_rung_formula():
    """TK-1125: `bd` stores integers in tick / 1024; the rung the chart computes from them is the kernel's rung (tick-rounded away from the centre, none under the floor / without a unit / off the armed seconds)."""
    for kind, layer in (("sg", "v1"), ("V", "h6c"), ("E", "v3rung")):
        g, tick, t, p = synth_grid()
        ns1 = len(g["c"])
        w0 = g["w0"]
        ctx = dict(tick=tick, wend=w0 + 1000 * (ns1 - 5), armed=[(w0 + 400_000, w0 + 700_000)], floor=2.0)
        bs = dict(kind=kind, mult=[1.0, 2.0, 40.0] if kind == "sg" else [0.5, 1.0, 4.0], gate=dict(w=1, k=0.0), floor="coin" if kind == "V" else "none", dfloor=0.0)
        f = dict(t_in=w0 + 600_300, t_out=w0 + 800_000, centre=float(g["c"][600]), sd=1.0, vid=0, mult=bs["mult"][1], level=0.0, lad=None)
        ctr, ok, n, s_lo, s_hi = w.centre_of_fill(g, f, 1000)
        bd, act_full = w.build_band(layer, bs, g, ctx, w0 + 100_000, s_lo, s_hi, ctr, f)
        assert bd["n"] == n == s_hi - s_lo and bd["k"] == kind and len(bd["lab"]) > 40
        A = w.decode_band(bd, ctr)
        assert A["act"].tolist() == [bool(x) for x in act_full[s_lo:s_hi]] and A["act"].sum() == 300 - 0
        for sd in (1, -1):
            for m in bs["mult"]:
                Lq = w.rung_series(A, kind, tick, bd["fl"], sd, m)
                E = dict(act=A["act"], c=g["c"][s_lo:s_hi], sg=g["sg"][s_lo:s_hi])
                for key, gk in (("lo", "lo10"), ("hi", "hi10"), ("vv", "v10"), ("eb", "eb"), ("es", "es")):
                    if key in A:
                        E[key] = g[gk][s_lo:s_hi]
                Lx = w.rung_series(E, kind, tick, bd["fl"], sd, m)
                assert np.array_equal(np.isnan(Lq), np.isnan(Lx)) or (np.isnan(Lq) != np.isnan(Lx)).mean() < 0.02    # the floor edge may flip on a quantised input
                both = ~np.isnan(Lq) & ~np.isnan(Lx)
                assert (np.abs(Lq - Lx)[both] <= tick * (1 + 1e-6)).all()              # one tick at most
                assert np.isnan(Lq[~A["act"]]).all()                                    # no rung off the armed seconds
                ok_ = ~np.isnan(Lq)
                if ok_.any():
                    assert ((Lq[ok_] < A["c"][ok_] - 1e-12) if sd > 0 else (Lq[ok_] > A["c"][ok_] + 1e-12)).all()   # buy rungs below the centre, sell above it
                    assert np.allclose(np.round(Lq[ok_] / tick) * tick, Lq[ok_], atol=tick * 1e-6)                  # on the tick grid
        assert bd["fl"] == (2.0 if kind == "V" else 0.0)


def test_band_check_counts_a_resting_fill_on_its_rung():
    g, tick, t, p = synth_grid()
    ns1 = len(g["c"])
    w0 = g["w0"]
    ctx = dict(tick=tick, wend=w0 + 1000 * (ns1 - 5), armed=[(w0 + 300_000, w0 + 900_000)], floor=None)
    bs = dict(kind="V", mult=[0.5, 1.0, 4.0], gate=dict(w=1, k=0.0), floor="none", dfloor=0.0)
    f = dict(t_in=w0 + 600_300, t_out=w0 + 800_000, centre=float(g["c"][600]), sd=1.0, vid=0, mult=1.0, level=0.0, lad=None)
    ctr, ok, n, s_lo, s_hi = w.centre_of_fill(g, f, 1000)
    bd, act_full = w.build_band("h6c", bs, g, ctx, w0 + 100_000, s_lo, s_hi, ctr, f)
    A = w.decode_band(bd, ctr)
    k = (600_300 - 4) // 1000 - s_lo
    L = w.rung_series(A, "V", tick, 0.0, 1, 1.0)[k]
    assert L == L
    f1 = dict(f, level=float(L))
    o = w.band_checks(bd, ctr, g, act_full, f1, s_lo, s_hi)
    assert (o["rest"], o["hit_q"], o["near_q"], o["react"]) == (1, 1, 1, 0) and o["hit"] in (0, 1)
    o = w.band_checks(bd, ctr, g, act_full, dict(f, level=float(L) + 10.5 * tick), s_lo, s_hi)
    assert (o["rest"], o["hit_q"], o["near_q"]) == (1, 0, 0)                                    # a level off the rung is counted as a miss
    fr = dict(f1, vid=2)                                                                        # a reaction fill: the rung is seen in the 700 s before
    o = w.band_checks(bd, ctr, g, act_full, fr, s_lo, s_hi)
    assert (o["react"], o["rest"], o["seen_q"], o["seen"]) == (1, 0, 1, 1)
    o = w.band_checks(bd, ctr, g, act_full, dict(fr, level=float(L) + 0.5 * tick), s_lo, s_hi)          # half a tick off the grid: no second has it
    assert (o["react"], o["seen_q"], o["seen"]) == (1, 0, 0)


def test_fix_kinds_reads_a_reaction_fill_as_a_maker_exit():
    """The builders of h3 h4 h5 h6 h6c h7 h9 k1 k23 set how = 3 for any non-maker fee fit: a reaction fill (taker entry 3.5 + maker exit 1.4) is not «end of tape»."""
    import pandas as pd
    rows = []
    for vid, fee in ((2, w.TK + w.MK), (2, 2 * w.TK), (0, w.MK + w.TK)):
        pin, pout, sd = 0.02, 0.0204, 1.0
        gross = sd * (pout - pin) / pin * w.POS
        rows.append(dict(sd=sd, price_in=pin, price_out=pout, usd=gross - fee * w.POS / 1e4, vid=vid, exit_kind="end of tape"))
    rows.append(dict(sd=1.0, price_in=0.02, price_out=0.0204, usd=1.0, vid=2, exit_kind="maker at the target"))
    F = pd.DataFrame(rows)
    out, n_mk, n_tk = w.fix_kinds("h6c", F)
    assert out["exit_kind"].tolist() == ["maker at the target", "taker exit (rule not stored)", "taker exit (rule not stored)", "maker at the target"] and (n_mk, n_tk) == (1, 2)
    assert w.fix_kinds("v1", F)[0]["exit_kind"].tolist() == F["exit_kind"].tolist()            # a layer with the kernel's own `how` is left as it is
    assert w.KIND["end of tape"][1] == "закрытие тейкером: конец окна"


# ---------------------------------------------------------------- the retune layer `rh` (TK-1125 site, run H best)
def _pos_frame(rows):
    import pandas as pd
    cols = ["cell", "phase", "job", "ep", "coin", "side", "t_open_ms", "t_close_ms", "lots", "lots_same_side", "max_lots", "avg_in", "avg_out", "net_usd", "n_end_of_tape", "last_how", "block_close", "labelled", "worst_move_pct"] + w.MARGIN_COLS
    return pd.DataFrame(rows, columns=cols)


def test_margin_level_names_a_position_by_the_smallest_isolated_leverage_and_checks_that_the_lines_nest():
    import pandas as pd
    nan = float("nan")
    base = dict(zip(w.MARGIN_COLS, [nan] * 6))
    code, text, nested = w.margin_level(pd.Series(dict(base)))
    assert (code, text, nested) == (None, "", True)
    code, text, nested = w.margin_level(pd.Series({**base, "liq_B5": -1.0, "liq_B10": -2.0}))
    assert (code, nested) == ("m5", True) and "5×" in text
    code, _t, nested = w.margin_level(pd.Series({**base, "liq_B2": -1.0, "liq_B3": -2.0, "liq_B5": -3.0, "liq_B10": -4.0}))
    assert (code, nested) == ("m2", True)
    code, _t, nested = w.margin_level(pd.Series({**base, "liq_B10": -2.0}))
    assert (code, nested) == ("m10", True)
    # a hit at 2x without a hit at 3x would break the nesting the label relies on: reported, not hidden
    _c, _t, nested = w.margin_level(pd.Series({**base, "liq_B2": -1.0}))
    assert nested is False
    # the cross label comes first and has its own code
    code, text, _n = w.margin_level(pd.Series({**base, "liq_A2.5": -9.0, "liq_B10": -1.0}))
    assert code == "mx" and "2,5" in text


def test_retune_episodes_rows_labels_and_the_money_check():
    import pandas as pd
    nan = float("nan")
    ml = [nan] * 6
    P = _pos_frame([
        [32, 0, "2026-10", 1, "AAAUSDT", "long", 1_000, 9_000, 2, 2, 2, 9.75, 10.25, 9.5, 1, 3, "2026-10", 1, 31.0, nan, nan, nan, -5.0, -4.0, -3.0],
        [32, 0, "2026-10", 2, "BBBUSDT", "short", 2_000, 3_000, 1, 1, 1, 5.0, 4.9, 1.25, 0, 0, "2026-10", 0, nan] + ml,
        [32, 0, "2026-12", 3, "AAAUSDT", "long", 7_000, 9_000, 1, 1, 1, 1.0, 1.1, -2.0, 0, 21, "", 0, nan] + ml,        # closes after the last block: not shown
    ])
    F = pd.DataFrame(dict(i=[1, 2, 3], ep=[1, 1, 2], usd=[10.0, -0.5, 1.25]))
    spec = dict(positions=P, shown_eps={1, 2})
    rows, kinds, cnt = w.retune_episodes("rh", spec, F)
    assert [r[0] for r in rows] == [1, 2] and rows[0][13] == [1, 2] and rows[1][13] == [3]
    # EP_COLS order: ep, sym, lg, open_ms, close_ms, nf, maxsz, avg_in, avg_out, pnl, kind, n_forced, n_stop, fills
    assert rows[0][1:3] == ["AAAUSDT", 1] and rows[0][10] == "end|m3" and rows[0][11] == 1 and rows[0][6] == 2 * w.POS
    assert rows[1][2] == 0 and rows[1][10] == "tgt"
    assert kinds["end|m3"].endswith("маржин-кол с 3×") and kinds["tgt"] == w.KIND["maker at the target"][1]
    assert (cnt["positions"], cnt["labelled"], cnt["m3"], cnt["open_tail"], cnt["not_nested"]) == (2, 1, 1, 1, 0)
    assert cnt["by_label"]["liq_B3"] == 1 and cnt["by_label"]["liq_A1"] == 0
    # the engine's $ of a position must equal its lots' $: a page that drifts from the engine stops the export
    F2 = F.copy()
    F2.loc[0, "usd"] = 10.5
    try:
        w.retune_episodes("rh", spec, F2)
        raise AssertionError("a position whose lots differ from the engine's $ must stop the export")
    except SystemExit as e:
        assert "differ" in str(e)


def test_retune_layer_is_registered_in_the_page_and_every_code_has_a_label():
    assert "rh" in w.LAYERS and "rh" in w.RETUNE
    assert set(w.RETUNE_KIND.values()) <= set(w.KIND)
    # a netted lot has both legs maker (engine: net = move - MK - MK): the page reads its fees as 2.8 bps
    gross, ua, _ub = w.usd_parts(1.0, 100.0, 101.0, "netted by the opposite fill")
    assert abs((gross - ua) / w.POS * 1e4 - 2 * w.MK) < 1e-9


def test_ddm_rows_are_copied_from_the_readme_table():
    import tempfile
    md = ("| edge:0 | 41.8515 | 52.3144 | 8,000 | October | 22.98 · 24.31 | 52.0 / 52.8 / 50.0 / 55.1 | 52.43 · 55.12 | 68.9 | 2.27 | phase 750 |\n"
          "| edge:32 | 29.0108 | 58.0216 | 5,000 | October | 9.68 · 12.28 | 23.6 / 23.4 / 23.5 / 27.6 | 23.52 · 27.56 | 55.1 | 2.25 | phase 750 |\n"
          "| edge:32 | B2 | October | 2 / 3 / 3 / 5 | -963 | -2,219 | 45.2 / 23.9 / 25.6 / 26.9 | 40.8 | phase 750 (+16.5 pp) |\n")
    with tempfile.TemporaryDirectory() as d:
        open(os.path.join(d, "ddm-j.md"), "w", encoding="utf-8").write(md)
        r = w.ddm_rows(d, "edge:32")
    assert list(r) == ["October"] and r["October"][5] == "9.68 · 12.28" and r["October"][7] == "23.52 · 27.56" and r["October"][10] == "phase 750"


def test_overlay_of_clips_to_the_lot_window_and_checks_the_fill_against_the_engine_rows():
    """The engine's overlays of a position, clipped to the lot's tick window: the keys, the carried arm, the limit of the fill, the centre at the fill."""
    t_in, t_out = 10_000_000, 10_060_000
    kt = np.arange(t_in - 400_000, t_out + 200_000, 1000, dtype=np.int64)
    kp = 100.0 + 0.001 * np.arange(len(kt))
    j = int(np.searchsorted(kt, t_in - 4, side="right")) - 1
    ov = dict(kt=kt, kp=kp,
              s=[(t_in - 900_000, "buy", "arm"), (t_in - 900_000, "sell", "arm"), (t_in - 100_000, "buy", "disarm"), (t_in - 50_000, "buy", "arm")],
              l=[(t_in - 80_000, t_in, 99.5, "buy", 3, t_in), (t_in - 80_000, t_in + 5_000, 99.0, "buy", 4, None), (t_in - 900_000, t_in - 800_000, 98.0, "sell", 1, None)])
    f = dict(t_in=t_in, t_out=t_out, sd=1.0, pin=99.5, rung=3, centre=float(kp[j]))
    keys, chk = w.overlay_of(ov, f)
    assert set(keys) == {"kalman", "signals", "limits"}
    assert keys["kalman"][0][0] == t_in - w.BK_PRE_MS and keys["kalman"][-1][0] == t_out + w.BK_POST_MS
    assert all(b - a == 1000 for (a, _), (b, _) in zip(keys["kalman"], keys["kalman"][1:]))
    # both sides are armed at the window's start by a rise before it (its true time); the buy side then disarms and arms inside the window
    assert dict(t_ms=t_in - 900_000, side="sell", kind="arm") in keys["signals"]
    assert [x["kind"] for x in keys["signals"] if x["side"] == "buy"] == ["arm", "disarm", "arm"]
    assert [x["rung"] for x in keys["limits"]] == [3, 4]                                  # the third order ended before the window
    assert chk == dict(n_kalman=len(keys["kalman"]), n_signals=4, n_limits=2, fill_limit=1, centre_equals=1, armed_at_fill=1)
    # a centre that differs from the engine's, or a limit at another price, is counted as a miss
    _, bad = w.overlay_of(ov, dict(f, centre=f["centre"] + 1e-9, pin=99.4))
    assert (bad["fill_limit"], bad["centre_equals"]) == (0, 0)


# ------------------------------------------------------------------ the MACD layers (TK-1125 site): the series of `--dump-bars` on the lot's page
def _bars_part(bar0, n, grace=0, per=(6, 52, 21), off=0, h=None, bar=250):
    h = np.array(h if h is not None else [(-1.0) ** k * (k % 7) * 1e-4 for k in range(n)])
    return dict(win=1, bar=bar, bar0=bar0, n=n, per=per, off=off, grace=grace, c=np.full(n, 100.0), m=h * 2.0, s=h * 0.5, h=h)


def test_macd_layers_are_registered_with_texts_and_cells():
    for L, lab in (("mo", "wk-macd-off"), ("ms", "wk-macd-stop"), ("mc2", "wk-macd-c2"), ("mc4", "wk-macd-c4")):
        assert w.LAYERS[L][0] == lab and w.RETUNE[L]["macd"] and w.RETUNE[L]["phase"] == 0
    assert [w.RETUNE[L]["cell"] for L in ("mo", "ms", "mc2", "mc4")] == [0, 1001, 26, 52]        # the combos' cell ids (grid 2 id 1 = 1001)
    assert 4 in w.RETUNE_KIND and 30 in w.RETUNE_KIND and set(w.RETUNE_KIND.values()) <= set(w.KIND)
    assert w.KIND[w.RETUNE_KIND[30]][0] == "macd" and w.KIND[w.RETUNE_KIND[4]][0] == "stop"


def test_macd_of_cuts_60_s_around_the_lot_and_keeps_every_sign():
    bar0, n = 10_000_000, 4_000                                           # 1 000 s of 0.25-s bars
    t_in, t_out = bar0 + 300_000, bar0 + 420_000
    h = np.zeros(n)
    h[(t_in - bar0) // 250 + 4] = 1e-9                                      # a tiny bar next to a big one: the colour must survive the rounding
    h[(t_in - bar0) // 250 + 5] = -3.0
    ov = dict(parts=[_bars_part(bar0, n, grace=10_000, h=h)], lots=[t_in, t_in + 5_000, t_out + 1])
    f = dict(t_in=t_in, t_out=t_out)
    key, chk = w.macd_of(ov, f)
    m = key["macd"]
    assert m["t0"] == t_in - 60_000 and m["n"] == (t_out + 60_000 - (t_in - 60_000)) // 250 + 1 == len(m["h"]) == len(m["m"]) == len(m["s"])
    assert chk == dict(found=1, n=m["n"], from_pre=1, to_post=1)
    i = (t_in - m["t0"]) // 250
    # ONE scale for h / m / s of the slice (the page draws them on a common axis): the largest |value| is the macd line (2 x h = 6.0) = 32767 units of sc
    assert m["h"][i + 4] == 1 and m["m"][i + 5] == -32767 and m["h"][i + 5] == -16384   # the tiny bar keeps its sign (1 unit, never 0); h = half of the largest
    assert abs(m["h"][i + 5] * m["sc"] + 3.0) <= m["sc"] and abs(m["m"][i + 5] * m["sc"] + 6.0) < 1e-9
    assert m["gr"] == [t_in + 10_000, t_in + 5_000 + 10_000] and m["grace"] == 10_000    # the window of every fill inside the lot's life; the lot at t_out + 1 is later
    assert m["per"] == [6, 52, 21] and m["off"] == 0


def test_macd_layer_with_overlays_carries_the_centre_and_the_limits_beside_the_series():
    bar0, n = 1_790_000_000_125, 2000
    t_in = bar0 + 250_000
    f = dict(t_in=t_in, t_out=t_in + 6000, sd=1, pin=0.5, rung=2, centre=0.51)
    base = dict(parts=[_bars_part(bar0, n)], lots=[t_in])
    key, chk = w.overlay_of(base, f)
    assert set(key) == {"macd"} and "n_limits" not in chk
    ov = dict(base, kt=np.array([t_in - 504], np.int64), kp=np.array([0.51]), s=[], l=[(t_in - 500, t_in, 0.5, "buy", 2, t_in), (t_in - 500, t_in + 900, 0.49, "buy", 3, None)])
    key, chk = w.overlay_of(ov, f)
    assert set(key) == {"macd", "kalman", "signals", "limits"} and len(key["limits"]) == 2 and chk["found"] == 1
    assert chk["fill_limit"] == 1 and chk["centre_equals"] == 1
    assert w.macd_checks("x", [chk], 0)["fill_has_its_limit"] == 1
    with pytest.raises(SystemExit):
        w.macd_checks("x", [dict(chk, fill_limit=0)], 0)


def test_macd_of_without_a_stop_has_no_grace_marks_and_cuts_at_the_stretch_ends():
    bar0, n = 10_000_000, 400                                              # a stretch that ends 40 s after the exit: the slice is cut there
    t_in, t_out = bar0 + 20_000, bar0 + 60_000
    ov = dict(parts=[_bars_part(bar0, n)], lots=[t_in])
    key, chk = w.macd_of(ov, dict(t_in=t_in, t_out=t_out))
    assert key["macd"]["gr"] == [] and key["macd"]["t0"] == bar0 and key["macd"]["n"] == n
    assert chk["found"] == 1 and chk["from_pre"] == 0 and chk["to_post"] == 0   # the slice does not run the full 60 s on either side: the check says so
    # no stretch holds the entry: the lot has no series (found 0), and the exporter stops for it
    key2, chk2 = w.macd_of(dict(parts=[_bars_part(bar0 + 10_000_000, n)], lots=[t_in]), dict(t_in=t_in, t_out=t_out))
    assert key2 == {} and chk2["found"] == 0


def test_macd_of_reads_the_bar_of_the_layer():
    bar0, n = 10_000_000, 4_000                                            # 400 s of 0.1-s bars
    t_in, t_out = bar0 + 100_000, bar0 + 103_000
    key, chk = w.macd_of(dict(parts=[_bars_part(bar0, n, bar=100)], lots=[t_in]), dict(t_in=t_in, t_out=t_out))
    assert key["macd"]["bar"] == 100 and key["macd"]["t0"] == t_in - 60_000 and key["macd"]["n"] == 1_231
    assert chk == dict(found=1, n=1_231, from_pre=1, to_post=1)


def test_macd_note_names_the_bar_and_holds_no_code():
    for L in ("mo", "ms", "mc2", "mc4", "mp"):
        assert "на свечах 0,25 с" in w.macd_note(L) and "{" not in w.macd_note(L)
        assert "без LYNUSDT" in w.macd_note(L) and ("не применён" in w.macd_note(L)) == (L != "mp")


def test_macd_quant_keeps_zero_and_sign():
    a = np.array([0.0, 1e-12, -1e-12, 5.0, -5.0, 2.5])
    q = w.macd_quant(a, 5.0 / 32767)
    assert q[:5] == [0, 1, -1, 32767, -32767] and q[5] in (16383, 16384)


def test_load_bars_reads_the_engines_lines_and_checks_n():
    import tempfile
    head = "cell\tphase\tjob\tep\tcoin\tpos\twin_d_ms\tbar0_ms\tn\tfast\tslow\tsig\toff_ms\tgrace_ms\tclose\tmacd\tsignal\thist\n"
    row = lambda cell, ep, n, h: f"{cell}\t0\t2026-10\t{ep}\tAAAUSDT\t1\t99\t1000\t{n}\t6\t52\t21\t0\t10000\t1.5,2.5,3.5\t0.1,0.2,0.3\t0.0,0.1,0.2\t{h}\n"
    with tempfile.TemporaryDirectory() as d:
        open(os.path.join(d, "bars.tsv"), "w", encoding="utf-8").write(head + row(26, 1, 3, "1e-5,-2e-5,3e-5") + row(0, 1, 3, "0,0,0") + row(26, 2, 3, "0,0,0"))
        got = w.load_bars("mc2", dict(dir=d, shown_eps={1}))
        assert list(got) == [1] and len(got[1]["parts"]) == 1                       # the other cell and the hidden position are not read
        p = got[1]["parts"][0]
        assert p["bar0"] == 1000 and p["grace"] == 10_000 and p["per"] == (6, 52, 21) and list(p["h"]) == [1e-5, -2e-5, 3e-5]
        open(os.path.join(d, "bars.tsv"), "w", encoding="utf-8").write(head + row(26, 1, 4, "1e-5,-2e-5,3e-5"))
        try:
            w.load_bars("mc2", dict(dir=d, shown_eps={1}))
            raise AssertionError("a series with fewer numbers than n must stop the export")
        except SystemExit as e:
            assert "n = 4" in str(e)
