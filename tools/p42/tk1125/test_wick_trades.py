"""Tests of wick_trades_export.py (numpy only): the minute columns decode as lib/bars.ts decode does, the tick columns as lib/book.ts decodeBook, the page's own sum of a fill (lib/orders.ts fillRows with the side)
returns the stored $ for a long and a short, every exit kind of the layers has a label, and the tab texts of the exporter equal the TR_RUNS of the app."""
import os
import re
import sys

import numpy as np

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
    got = re.findall(r"\['(wk-[a-z0-9]+)', '([^']+)'\]", block)
    assert got == [(v[0], v[1]) for v in w.LAYERS.values()]


def test_centre_series_encoding_round_trips_and_checks_the_fill_second():
    """TK-1125: `ctr` = first value in steps u, then differences (lib/bars.ts decodeCentre); the check compares the centre of the grid at the decision second t_in - 4 ms with the stored centre."""
    w0 = 1_000_000_000_000
    c = 0.02 + 0.00001 * np.sin(np.arange(7500) / 400.0) + np.arange(7500) * 1e-9
    f = dict(t_in=w0 + 7_300_000 + 250, t_out=w0 + 7_400_000, centre=float(c[(7_300_250 - 4) // 1000]))
    ctr, ok, n = w.centre_of_fill((w0, c), f, 1000)             # the minute-bar price step 1e-5
    assert ok == 3 and n == len(ctr["c"])                        # equal at the fill second and (so) within the 60 s before
    assert ctr["t0"] == w0 + ((7_300_250 - w.BK_PRE_MS) // 1000) * 1000
    u = ctr["u"]
    v = np.cumsum(ctr["c"]) * u                                  # decodeCentre
    s0 = (ctr["t0"] - w0) // 1000
    assert np.abs(v - c[s0:s0 + n]).max() <= u / 2 + 1e-15
    f2 = dict(f, centre=f["centre"] * (1 + 1e-6))
    assert w.centre_of_fill((w0, c), f2, 1000)[1] == 0          # a different stored centre is not "equal"
    f3 = dict(f, centre=float(c[(7_300_250 - 4) // 1000 - 3]))
    assert w.centre_of_fill((w0, c), f3, 1000)[1] == 2          # the centre of the touch second 3 s before
    assert w.centre_of_fill(None, f, 1000) == (None, 0, 0)
