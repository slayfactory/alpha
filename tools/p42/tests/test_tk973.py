"""TK-973 v2 kernels: take only THROUGH the tick-rounded limit (after the limit exists), stop / time filled at the first exit-side
aggressor print, E5 entry = worse of (worst print within 5 ms, first own-side aggressor print), maker retest / fade entries, bm decode,
bar rule, N-hour cooldown, funding sign."""
import os
import sys

import numpy as np
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk973"))
pytest.importorskip("numba")
import tk973 as K  # noqa: E402

E = 100_000 * 10**8
TICK = 10**7                  # 0,1 $
BP = E // 10_000              # 1 bps of E in e8 = 10**9 = 100 ticks


def path(pts, step_ms=1_000, tail_ms=80 * 60_000):
    """pts: [(bps vs E, aggressor side +1 buyer / −1 seller)] after a break print at t = 0 (buyer); flat tail of alternating sides."""
    t = [0] + [step_ms * (i + 1) for i in range(len(pts))]
    p = [E] + [E + int(round(b * BP)) for b, _ in pts]
    ag = [1] + [a for _, a in pts]
    last = p[-1]
    k = 0
    while t[-1] < tail_ms:
        t.append(t[-1] + 1_000)
        p.append(last)
        ag.append(1 if k % 2 else -1)
        k += 1
    return np.array(t, np.int64), np.array(p, np.int64), np.array(ag, np.int8)


def cell(out, T, S, H):
    return out[K.CELLS.index((T, S, H))]


def run(t, p, ag, d=1, lat=0, w250=False):
    return K.tick_variant(t, p, ag, TICK, 0, d, lat, w250, (K.CT, K.CS, K.CH))


def test_take_needs_one_tick_through_the_limit():
    t, p, ag = path([(30, 1), (30, 1)])                        # exactly at the limit: no fill
    out = run(t, p, ag)[0]
    assert cell(out, 30, 100, 60)[0] == K.EXIT_TIME
    t, p, ag = path([(30, 1), (30 + 0.01, 1)])                 # 1 tick through (0,01 bps = 1 tick here)
    out = run(t, p, ag)[0]
    k, net, ex = cell(out, 30, 100, 60)
    assert k == K.EXIT_TAKE and ex == 2_000 and net == pytest.approx(30 - 7)


def test_stop_fills_at_first_exit_side_aggressor_print():
    t, p, ag = path([(-10, -1), (-55, 1), (-60, -1), (40, 1)])
    k, net, ex = cell(run(t, p, ag)[0], 30, 50, 60)
    assert k == K.EXIT_STOP and ex == 2_000                   # triggered by the −55 print
    assert net == pytest.approx(-60 - 10)                     # filled at the first seller-aggressor print after it


def test_short_mirrors():
    t, p, ag = path([(-20, -1), (-31, -1)])
    ag = -ag                                                   # sides mirror too (not needed for a take)
    k, net, ex = cell(run(t, p, ag, d=-1)[0], 30, 50, 60)
    assert k == K.EXIT_TAKE and ex == 2_000 and net == pytest.approx(30 - 7)


def test_time_stop_at_H_exit_side_print():
    t, p, ag = path([(5, 1)] * 10)
    k, net, ex = cell(run(t, p, ag)[0], 50, 100, 15)
    assert k == K.EXIT_TIME and ex == 15 * 60_000 and net == pytest.approx(5 - 10)


def test_e5_entry_is_worse_of_sweep_and_own_aggressor():
    t = np.array([0, 2, 4, 6, 9, 20] + list(range(1_000, 80 * 60_000, 1_000)), np.int64)
    p = np.array([E, E + 2 * BP, E + BP, E + BP, E + BP, E + 3 * BP] + [E + 3 * BP] * (len(t) - 6), np.int64)
    ag = np.array([1, 1, 1, -1, 1, 1] + [-1] * (len(t) - 6), np.int8)
    out, t_e, e, j0 = run(t, p, ag, lat=5)
    assert e == E + 2 * BP and t_e == 9 and j0 == 5           # worst within 5 ms (+2) beats the first buyer print at ≥ 5 ms (+1)


def test_take_not_from_prints_within_5ms_of_entry():
    t = np.array([0, 5, 8, 20] + list(range(1_000, 80 * 60_000, 1_000)), np.int64)
    p = np.array([E, E, E + 40 * BP, E] + [E] * (len(t) - 4), np.int64)
    ag = np.array([1, 1, 1, 1] + [-1] * (len(t) - 4), np.int8)
    out = run(t, p, ag, lat=5)[0]                              # entry at t = 5; +40 at t = 8 (< t_e + 5 ms) cannot be our take
    assert cell(out, 30, 100, 60)[0] == K.EXIT_TIME


def test_retest_maker_entry_at_level():
    thr = E - 2 * BP
    t, p, ag = path([(5, 1), (-2, -1), (-2 - 0.01, -1), (25, 1), (25.01, 1)])
    r = K.retest_variant(t, p, ag, TICK, 0, 1, thr, 0)
    out, t_e = r
    assert t_e == 3_000                                        # first print 1 tick below the level
    k, net, ex = cell(out, 20, 100, 60)                        # entry at thr = −2 bps → +20 needs ≥ +18 bps (+25 print)
    assert k == K.EXIT_TAKE and net == pytest.approx(20 - 4, abs=0.02)
    assert K.retest_variant(*path([(5, 1), (30, 1)]), TICK, 0, 1, thr, 0) is None   # never comes back → no trade


def test_fade_fills_through_level_plus_tick():
    thr = E - TICK
    t, p, ag = path([(0.01, 1), (-35, -1)])                   # lim = E; fill needs ≥ E + 1 tick (0,01 bps)
    out, t_e = K.fade_variant(t, p, ag, TICK, 0, 1, thr)
    assert t_e == 1_000
    k, net, ex = cell(out, 30, 100, 60)                        # short from E, price −35 → take 30, maker both sides
    assert k == K.EXIT_TAKE and net == pytest.approx(30 - 4, abs=0.02)


def _enc(px0, g, rows):
    """tick store v2 body: px0, gcd, then per print zigzag varint Δpx/g and varint (Δt << 1 | bm)."""
    def var(z):
        b = bytearray()
        while True:
            c = z & 0x7F
            z >>= 7
            if z:
                b.append(c | 0x80)
            else:
                b.append(c)
                return b
    out = bytearray(int(px0).to_bytes(8, "little") + int(g).to_bytes(8, "little"))
    prev, pt = px0, 0
    for tm, px, bm in rows:
        dd = (px - prev) // g
        out += var((dd << 1) ^ (dd >> 63) if dd >= 0 else ((-dd) << 1) - 1)
        out += var(((tm - pt) << 1) | bm)
        prev, pt = px, tm
    return np.frombuffer(bytes(out), np.uint8)


def test_decode_bm_bit_is_seller_aggressor():
    raw = _enc(1000, 10, [(0, 1010, 0), (3, 990, 1), (3, 1000, 0)])
    t, p, sd, g, ok = K._decode(raw, 3, 5_000)
    assert ok and g == 10
    assert list(t) == [5_000, 5_003, 5_003] and list(p) == [1010, 990, 1000] and list(sd) == [1, -1, 1]


def test_bar_rule_break_minute_low_ignored_close_counts():
    n = 70
    o = np.full(n, E, np.int64)
    h, l, c = o.copy(), o.copy(), o.copy()
    ok = np.ones(n, bool)
    l[0] = int(E * (1 - 80 / 1e4))
    assert cell(K.bar_path(0, 1, E, o, h, l, c, ok), 30, 50, 60)[0] == K.EXIT_TIME
    c[0] = int(E * (1 - 60 / 1e4))
    assert cell(K.bar_path(0, 1, E, o, h, l, c, ok), 30, 50, 60)[0] == K.EXIT_STOP
    c[0] = E
    h[3], l[3] = int(E * (1 + 40 / 1e4)), int(E * (1 - 60 / 1e4))
    assert cell(K.bar_path(0, 1, E, o, h, l, c, ok), 30, 50, 60)[0] == K.EXIT_STOP


def test_hn_cooldown():
    n = 60 * 10
    h = np.full(n, 100, np.int64)
    h[300], h[301], h[400] = 101, 102, 103
    l = np.full(n, 90, np.int64)
    ev = [e for e in K.hn_events(h, l, np.ones(n, bool), 60, 60, 0) if e[1] == 1]
    assert [e[0] for e in ev] == [300, 400] and ev[0][2] == 100


def test_funding_longs_pay_positive_rate():
    fund = (np.array([1_000, 2_000], np.int64), np.array([1e-4, -2e-4]))
    assert K.funding_cost(fund, 1, 500, np.array([1_500.0]))[0] == pytest.approx(1.0)
    assert K.funding_cost(fund, -1, 500, np.array([2_500.0]))[0] == pytest.approx(-(1e-4 - 2e-4) * 1e4)


def _tk973_report():
    """tk973/report.py by path: `import tk973` puts tools/p42 first on sys.path, so a plain `import report` is tools/p42/report.py (no line_stats)."""
    import importlib.util
    spec = importlib.util.spec_from_file_location("tk973_report", os.path.join(HERE, "..", "tk973", "report.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def test_report_fee_repricing_and_break_even():
    R = _tk973_report()
    net = np.array([[23.0], [-60.0], [-10.0]])                 # VIP 0 taker entry: take 30 − 7, stop −50 − 10, time 0 − 10
    kind = np.array([[1], [2], [3]], np.int8)
    te = np.array([1.77e12, 1.771e12, 1.772e12])
    s = R.line_stats(net, kind, te, "tick", False)
    assert s["gross_bps"][0] == pytest.approx(30 - 50 + 0)
    assert s["vip9_bps"][0] == pytest.approx(-20 - (3 * 1.7 + 2 * 1.7 + 0))      # legs: 1 + 2 + 2 taker (5), 1 maker
    assert s["be_taker_m0"][0] == pytest.approx(-20 / 5)
    assert s["stops"][0] == 1 and s["small"][0] == 1 and s["small_bps"][0] == -10
    m = R.line_stats(np.array([[26.0]]), np.array([[1]], np.int8), te[:1], "tick", True)  # maker entry + maker take: 4 bps
    assert m["gross_bps"][0] == pytest.approx(30) and m["reb10_bps"][0] == pytest.approx(32)


def test_ticks25_fallback_roundtrip(tmp_path, monkeypatch):
    t = np.array([1_735_689_600_000, 1_735_689_600_003, 1_735_689_600_010], np.int64)
    p = np.array([9_400_000_000_000, 9_400_010_000_000, 9_399_990_000_000], np.int64)
    d = tmp_path / "BTCUSDT"
    d.mkdir()
    np.savez_compressed(d / "BTCUSDT-2025-01-01.npz", t0=np.array([t[0], p[0]]), dt=np.diff(t).astype(np.int32),
                        dp=(np.diff(p) // 10**7).astype(np.int32), sd=np.array([1, -1, 1], np.int8), tick=np.array(10**7))
    monkeypatch.setattr(K, "TICKS25", str(tmp_path))
    monkeypatch.setattr(K, "TICKS", str(tmp_path / "none"))
    v = K.Ticks("BTCUSDT").span(int(t[0]), int(t[0]) + 60_000)
    assert v is not None and list(v[0]) == list(t) and list(v[1]) == list(p) and list(v[2]) == [1, -1, 1] and v[3] == 10**7


def test_mm_exit_stop_limit_fills_through_else_taker():
    t, p, ag = path([(-61, -1), (-60, 1), (-60 + 0.01, 1)])      # stop at −60: limit at −60, a later print 1 tick above fills it
    g, ex, kind, mk = K.mm_exit(t, p.astype(np.float64), ag, 1, 1, 0, float(E), float(E), TICK, 50, 60, 60, 60_000)
    assert kind == 2 and mk == 1 and g == pytest.approx(-60) and ex == 3_000
    t, p, ag = path([(-61, -1), (-60, 1), (-70, -1)])              # never back through within 1 min → taker at an exit-side print
    g, ex, kind, mk = K.mm_exit(t, p.astype(np.float64), ag, 1, 1, 0, float(E), float(E), TICK, 50, 60, 60, 60_000)
    assert kind == 2 and mk == 0 and g == pytest.approx(-70)
    t, p, ag = path([(20, 1), (50.01, 1)])                          # take fills through +50
    assert K.mm_exit(t, p.astype(np.float64), ag, 1, 1, 0, float(E), float(E), TICK, 50, 60, 60, 60_000)[2:] == (1, 1)


def test_sl_entry_delay_and_market_stop():
    thr = E - 2 * BP
    t, p, ag = path([(-2 - 0.01, -1), (25, 1), (52, 1)], step_ms=20)       # 1 tick through the level at 20 ms, take +50 from −2
    g, kind, t_e, ex = K.sl_entry(t, p, ag, TICK, 1, thr, 5)
    assert t_e == 20 and kind == K.EXIT_TAKE and g == pytest.approx(50, abs=0.02)
    assert K.sl_entry(t, p, ag, TICK, 1, thr, 50) is None                  # the only through-print came before the limit was in the book
    r = K.retest_variant(t, p, ag, TICK, 0, 1, thr, 0)                      # 5 ms row = RT0 at the MAIN cell (fees 2 × maker 2)
    assert cell(r[0], 50, 60, 60)[1] == pytest.approx(g - 4, abs=0.02)
    t, p, ag = path([(-2 - 0.01, -1), (-63, 1), (-64, -1)], step_ms=100)   # stop: market at the first exit-side print after −62
    g, kind, _, _ = K.sl_entry(t, p, ag, TICK, 1, thr, 50)
    assert kind == K.EXIT_STOP and g == pytest.approx(-62, abs=0.05)
