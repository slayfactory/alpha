"""TK-990 plant test: synthetic tick paths with a known class (prereg § 2) — the classifier must return every planted label.

Level L = 1e8 (price e8), NATR 1 % -> c = 15 bps, F = 200 bps. g (bps beyond the level) is planted, prices follow P = L (1 - g / 1e4).
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.path.dirname(HERE), "tk990"))
import classify as C  # noqa: E402

def approx(v, tol=1e-6):
    """tiny stand-in for pytest.approx (srv has no pytest): compares equal within tol (relative or absolute)."""
    class A:
        def __eq__(self, o):
            return abs(o - v) <= tol * max(1.0, abs(v))
    return A()


L = 100_000_000
NATR, TICK = 1.0, 0.001
CG, FG = C.guard_bps(NATR, TICK), C.far_bps(NATR)
TS = 1_000_000_000            # signal ms
SEC = 1000


def path(gs, dt_s=1, t0=TS + 1):
    """ticks every dt_s seconds from t0 with the planted depths gs"""
    t = t0 + np.arange(len(gs)) * dt_s * SEC
    g = np.asarray(gs, dtype=float)
    P = L * (1 - g / 1e4)
    return t, g, P


def run(gs, **kw):
    t, g, P = path(gs, **kw)
    return C.classify(t, C.depth_bps(P, L), TS, CG, FG)


def test_constants():
    assert CG == approx(15.0) and FG == approx(200.0)
    assert C.guard_bps(0.4, 0.2) == approx(60.0)      # 3 ticks of 0.2 % dominate 0.15 NATR = 6 bps
    assert C.guard_bps(0.4, 0.001) == approx(6.0)


PLANTED = [
    ([-20, -10, 5, 20, 80, 150, 250], "A", ""),                         # straight through, no retest
    ([-20, 5, 30, 10, -5, 40, 120, 210], "B", ""),                      # retest to -5 (inside the band), then far
    ([-20, 5, 30, 60, 0, 120, 205], "B", ""),                           # retest exactly at the level (g = 0)
    ([-20, 5, 30, -20], "C", ""),                                       # jump through the level past the guard, no retest tick
    ([-20, 5, 30, -5, -20], "C", "C_re"),                               # retested first, then failed
    ([-20, 5, 30, -20, 100, 210], "C", "C+"),                           # failed, far later inside the window
    ([-20, 5, 30, -5, -20, 100, 210], "C", "C+C_re"),
    ([-20, 5, 30, 100, 150], "E", ""),                                  # broke, no retest, never far
    ([-20, 5, 30, -3, 100, 150], "E", "E_re"),                          # retested, went on but not far
    ([-30, -20, -10, -1], "D", "D1"),                                   # never touched
    ([-20, 0, 5, 10, 14.9, 0, -10], "D", "D2"),                         # touched, never reached +c
]


def test_planted_classes():
    for gs, cls, sub in PLANTED:
        r = run(gs)
        assert (r["cls"], r["sub"]) == (cls, sub), (gs, r)


def test_chatter_before_break_does_not_move_tc():
    r = run([-20, 2, -2, 2, -2, 3, -3, 20, 120, 250])
    assert r["cls"] == "A" and r["t0"] == TS + 1 + 1 * SEC and r["tc"] == TS + 1 + 7 * SEC


def test_chatter_at_plus_c_edge_is_not_a_retest():
    r = run([-20, 5, 16, 14, 16, 14.5, 16, 100, 250])                  # 14 / 14.5 are Above-edge noise, g stays > 0
    assert r["cls"] == "A", r


def test_chatter_at_minus_c_edge():
    assert run([-20, 5, 30, -14.9, 100, 210])["cls"] == "B"             # -14.9 > -c: retest, not fail
    assert run([-20, 5, 30, -15.0, 100, 210])["cls"] == "C"             # g <= -c: fail
    assert run([-20, 5, 30, -14.9, -15.1])["sub"] == "C_re"


def test_far_exactly_F_counts_and_one_tick_below_does_not():
    assert run([-20, 5, 30, 200.0])["cls"] == "A"
    assert run([-20, 5, 30, 199.9])["cls"] == "E"


def test_ticks_before_signal_ignored():
    t, g, P = path([-20, 5, 30, 250])
    t = t - 10_000 * SEC                                                # all before the signal ... plus one after
    t = np.append(t, TS + 100 * SEC)
    P = np.append(P, L * (1 - 5 / 1e4))
    r = C.classify(t, C.depth_bps(P, L), TS, CG, FG)
    assert r["cls"] == "D" and r["sub"] == "D2"


def test_break_window_120_min():
    inside = run([-20, 5, 30, 250], dt_s=2400)                          # tc at 80 min (third tick at TS + 1 + 4800 s)
    assert inside["cls"] in ("A", "E")
    t = np.array([TS + 1, TS + 121 * 60 * SEC, TS + 121 * 60 * SEC + 5 * SEC])
    g = np.array([-20.0, 30.0, 250.0])
    out = C.classify(t, g, TS, CG, FG)
    assert out["cls"] == "D"                                            # first confirmed break after 120 min is not a break of this signal


def test_post_window_60_min():
    t = np.array([TS + 1, TS + 10 * SEC, TS + 20 * SEC, TS + 20 * SEC + 61 * 60 * SEC])
    g = np.array([-20.0, 5.0, 30.0, 250.0])
    r = C.classify(t, g, TS, CG, FG)
    assert r["cls"] == "E"                                              # far came 61 min after tc


def test_peak_stats_and_adverse_before_peak():
    # entry at TS + 1 at g = -20 (price above the level); rises 10 bps more first (adverse), then the break and the peak
    gs = [-20, -30, -20, 5, 30, 120, 90, 60]
    t, g, P = path(gs)
    Pe = P[0]
    st = C.peak_stats(t, C.depth_bps(P, L), P, Pe, int(t[0]), int(t[4]))
    mfe, tp, mae = st[5]
    assert mfe == approx(120.0) and tp == int(t[5])
    assert mae == approx((L * (1 + 30 / 1e4) - Pe) / Pe * 1e4)    # the -30 tick (price above the entry)
    me = C.entry_mfe(t, P, Pe, int(t[0]))
    assert me[60] == approx((Pe - L * (1 - 120 / 1e4)) / Pe * 1e4)


def test_k_features_window_and_continuation():
    # 20 ticks at 1 s from tc, falling; taker flags alternate; the continuation starts at tc + 10 s
    n = 40
    g = np.concatenate([np.linspace(15, 60, 21), np.linspace(61, 150, n - 21)])
    t = TS + 1 + np.arange(n) * SEC
    P = L * (1 - g / 1e4)
    V = np.ones(n)
    taker_buy = np.arange(n) % 2 == 0
    k = C.k_features(t, P, V, taker_buy, L, int(t[0]))
    assert k["k_ticks"] == 11 and k["k_sell"] == approx(5 / 11)
    assert k["k_depth"] == approx(g[10])
    assert k["k_mfe"] > 0


def test_no_ticks_after_signal():
    assert C.classify(np.array([TS - 5]), np.array([100.0]), TS, CG, FG)["cls"] == "D"


def test_a_near_flag():
    r = run([-20, 5, 35, 14, 20, 100, 250])                             # reached 2c = 30, dipped to +c-1, never to 0, then far
    assert r["cls"] == "A" and r["a_near"] is True, r
    r = run([-20, 5, 35, 0, 20, 100, 250])                              # the same dip to 0 is a retest = B
    assert r["cls"] == "B" and r["a_near"] is False, r
    r = run([-20, 5, 35, 100, 250])                                     # no dip
    assert r["cls"] == "A" and r["a_near"] is False, r
    r = run([-20, 5, 29, 14, 100, 250])                                 # dip before 2c is not A_near
    assert r["cls"] == "A" and r["a_near"] is False, r


def test_adv_far_flag():
    assert run([-20, 5, 30, -20, -220])["adv_far"] is True              # broke, failed, ran against 2 NATR beyond the level
    r = run([-20, -100, -250])
    assert (r["cls"], r["sub"], r["adv_far"]) == ("D", "D1", True), r  # never broke, ran away against
    r = run([-20, -100, -199.9])
    assert r["adv_far"] is False, r
    r = run([-20, 5, 30, 250, -250])
    assert r["cls"] == "A" and r["adv_far"] is True, r                  # far with first, later far against inside the life window
    assert run([-20, 5, 30, 250])["adv_far"] is False


if __name__ == "__main__":
    n = 0
    for name, fn in sorted(globals().items()):
        if name.startswith("test_") and callable(fn):
            fn()
            n += 1
            print("ok", name)
    print(n, "tests passed")
