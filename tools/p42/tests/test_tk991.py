"""TK-991 plant tests: the scenario detectors of `tools/p42/tk991/lib.py` on synthetic 1-s bars with a planted answer (price units = 1.0 = 1 unit; g = 5 bps = 0.0005)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.environ.get("TK991_LIB", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk991")))
import lib as K  # noqa: E402

G = 5.0 / 1e4
N = 40


def bars(base=100.2):
    lo = np.full(N, base)
    last = np.full(N, base)
    return lo, last


def test_stab_return_planted_fire_bar():
    lo, last = bars()
    lo[10] = 99.90                      # stab: <= 100 x (1 - g) = 99.95
    last[10:15] = 99.93
    last[15] = 100.06                   # return: >= 100 x (1 + g) = 100.05
    assert K.stab_return(lo, last, 0, N, 100.0, G) == (10, 15)


def test_stab_return_same_bar():
    lo, last = bars()
    lo[7], last[7] = 99.90, 100.10      # stab and return inside one second: the decision is that bar's end
    assert K.stab_return(lo, last, 0, N, 100.0, G) == (7, 7)


def test_chatter_inside_the_guard_is_not_a_stab():
    lo, last = bars()
    lo[10] = 99.96                      # 4 bps under the line: inside the dead band
    last[15] = 100.30
    assert K.stab_return(lo, last, 0, N, 100.0, G) is None


def test_return_inside_the_guard_does_not_fire():
    lo, last = bars(99.99)              # the price sits just below the line after the stab
    lo[10] = 99.90
    last[:] = 99.99
    last[15] = 100.04                   # +4 bps over the line: not yet past the guard
    assert K.stab_return(lo, last, 0, N, 100.0, G) is None
    last[16] = 100.0501
    assert K.stab_return(lo, last, 0, N, 100.0, G) == (10, 16)


def test_stab_without_return_and_window_edges():
    lo, last = bars()
    lo[10], last[10] = 99.90, 99.92
    last[11:] = 99.92                   # never comes back
    assert K.stab_return(lo, last, 0, N, 100.0, G) is None
    lo, last = bars()
    lo[3], last[3] = 99.90, 100.10      # before the entry bar: ignored
    assert K.stab_return(lo, last, 5, N, 100.0, G) is None
    lo, last = bars()
    lo[30], last[30:35], last[35] = 99.90, 99.92, 100.10    # return after the exit bar: ignored
    assert K.stab_return(lo, last, 0, 33, 100.0, G) is None


def test_zone_bounce_fires_and_pierce_cancels():
    edge = 100.0 * (1 + K.ZONE)         # 100.1
    lo, last = bars(100.4)
    lo[10] = 100.04                     # <= edge x (1 - g) = 100.04995: inside the zone, above L x (1 - g) = 99.95
    last[10:14] = 100.06
    last[14] = 100.16                   # >= edge x (1 + g) = 100.15005: out of the zone
    assert K.zone_bounce(lo, last, 0, N, 100.0, G) == (10, 14)
    lo2 = lo.copy()
    lo2[12] = 99.94                     # a stab of L before the return: the level is pierced, not a zone bounce
    assert K.zone_bounce(lo2, last, 0, N, 100.0, G) is None
    lo3 = lo.copy()
    lo3[14] = 99.94                     # the pierce in the fire bar itself
    assert K.zone_bounce(lo3, last, 0, N, 100.0, G) is None


def test_zone_never_entered():
    lo, last = bars(100.4)
    lo[10] = 100.20                     # 20 bps above L: not in the zone
    last[15] = 100.5
    assert K.zone_bounce(lo, last, 0, N, 100.0, G) is None


def test_guard_zero_makes_chatter_count():
    lo, last = bars(100.02)
    lo[10] = 99.99
    last[10:15] = 99.99
    last[15] = 100.01
    assert K.stab_return(lo, last, 0, N, 100.0, 0.0) == (10, 15)
    assert K.stab_return(lo, last, 0, N, 100.0, G) is None


def _flat(px, n=200):
    a = np.full(n, float(px))
    return a.copy(), a.copy(), a.copy(), a.copy()          # hi, lo, first, last


def test_break_reentry_take_planted():
    hi, lo, first, last = _flat(100.2)
    first[50] = 100.0
    last[50:] = 99.5
    lo[50:] = 99.5                                          # fresh cross below Lg = 99.95 at bar 50 (previous close 100.2 > Lg)
    hi[51:] = 99.6
    r = K.reentry_break(hi, lo, first, last, 40, 100.0, G, 0.002)
    assert r["filled"] and r["k"] == 50 and r["outcome"] == "take" and r["delay"] == 10 and r["cls"] == "win"
    f = 99.95 * (1 - 1e-4)
    assert abs(r["fill"] - f) < 1e-9
    want = (f - f * 0.998) / f * 1e4 - K.FEE_TAKER - K.FEE_MAKER
    assert abs(r["r_bps"] - want) < 1e-6


def test_break_reentry_needs_a_fresh_cross():
    hi, lo, first, last = _flat(99.80)                      # already below Lg at the decision: no fresh cross
    assert not K.reentry_break(hi, lo, first, last, 40, 100.0, G, 0.002)["filled"]
    lo[60], last[59], last[60] = 99.0, 100.2, 99.9          # up above Lg, then a cross down
    hi[59] = 100.3
    assert K.reentry_break(hi, lo, first, last, 40, 100.0, G, 0.002)["k"] == 60


def test_first_passage_return_stop_gap_time():
    hi, lo, first, last = _flat(100.2)
    lo[50], first[50], last[50] = 99.90, 100.0, 99.96
    lo[51:55], last[51:55] = 99.96, 99.96
    last[55] = 100.25                                       # return exit: close >= L x (1 + 20 bps) = 100.2 after the stab
    r = K.reentry_break(hi, lo, first, last, 40, 100.0, G, 0.01)
    assert r["outcome"] == "return" and r["hold"] == 5 and r["cls"] == "small"
    hi2 = hi.copy()
    hi2[52] = 99.95 * 1.0251
    assert K.reentry_break(hi2, lo, first, last, 40, 100.0, G, 0.01)["cls"] == "stop"
    first3 = first.copy()
    first3[50] = 99.80                                      # a gap below Lg: the fill is the first price
    assert abs(K.reentry_break(hi, lo, first3, last, 40, 100.0, G, 0.01)["fill"] - 99.80 * (1 - 1e-4)) < 1e-9
    hi4, lo4, first4, last4 = _flat(100.2, 120)
    lo4[50], first4[50], last4[50:] = 99.90, 100.0, 99.96
    lo4[51:] = 99.96
    r = K.reentry_break(hi4, lo4, first4, last4, 40, 100.0, G, 0.01, horizon=30)
    assert r["outcome"] == "time" and r["hold"] == 30


def test_first_passage_return_exit_needs_the_stab_first():
    hi, lo, first, last = _flat(100.4)                      # a trade entered above L that rises: the return exit is NOT armed (no breakdown) -> only the stop can fire
    hi[70] = 100.4 * 1.0251
    r = K.first_passage(hi, lo, first, last, 10, 100.4, 100.0, G, 0.005, slip_in=0.0)
    assert r["outcome"] == "stop" and r["cls"] == "stop"
    lo2, last2 = lo.copy(), last.copy()
    lo2[30], last2[30] = 99.90, 99.92                       # stab at bar 30, then the close back above 100.2 at bar 35
    last2[31:35] = 99.95
    last2[35] = 100.3
    r = K.first_passage(hi, lo2, first, last2, 10, 100.4, 100.0, G, 0.02, slip_in=0.0)
    assert r["outcome"] == "return" and r["hold"] == 25


def test_engine_reentry_same_level_alive_and_dead():
    hi, lo, first, last = _flat(100.30)
    # decision at bar 40; price leaves the zone edge E = 100.25 already (100.30), a fresh approach at bar 60 (low 100.20 <= E, previous close 100.30 > E)
    lo[60], first[60] = 100.20, 100.28
    last[60:] = 100.2
    lo[61:] = 100.15
    hi[61:] = 100.22
    r = K.reentry_engine(hi, lo, first, last, 40, 5, 100.0, 100.25, G, 0.0005)
    assert r["filled"] and r["k"] == 60 and abs(r["f_raw"] - 100.25) < 1e-9
    lo[20] = 99.90                                          # the level was stabbed after the entry: dead, no re-entry
    r = K.reentry_engine(hi, lo, first, last, 40, 5, 100.0, 100.25, G, 0.0005)
    assert not r["filled"] and r["dead"]


def test_entry_second_is_skipped():
    """TK-991 fix: a low inside the entry second can precede the fill, so detectors start at ke + 1 (`Trade.i0`)."""
    import types
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk991"))
    meta = {"id": "x", "line": "", "cl": "stop", "w": 1, "sym": "S", "sig": 0, "ent": 5_000, "ext": 30_000, "kind": "stop", "mo": "2026-01", "period": "2026",
            "pnl": 0.0, "ent_px": 100.2e8, "b0": 0, "n": 40}
    setup = {"L": 100.0, "members": [(99.9, 1, 2), (100.0, 3, 4)], "tick": 0.01}
    t = K.Trade(meta, setup, "/nonexistent")
    assert t.ke == 5 and t.i0 == 6 and t.xe == 30
    lo, last = bars(100.2)
    lo[5], last[5] = 100.0 * 1.001 * (1 - G) - 0.01, 100.2 * 1.001   # a zone entry AND a return, both INSIDE the entry second
    t._px = {"lo": lo, "last": last, "hi": np.full(N, 101.0), "first": np.full(N, 100.2)}
    import counts as Cn
    assert "K3" not in Cn.fires_of(t, G)                    # artifact of the entry second is not a fire
    lo[8], last[8], last[9] = 100.0 * 1.001 * (1 - G) - 0.01, 100.1, 100.0 * 1.001 * (1 + G) + 0.01
    assert Cn.fires_of(t, G)["K3"] == [(8, 9)]              # the same pattern one second later IS a fire


def test_tickfix_entry_bar():
    """round 2 item 1: with the tick fix the entry bar holds only the prints strictly after the fill and the detector may start AT it; no prints after the fill = a neutral bar."""
    meta = {"id": "x", "line": "", "cl": "stop", "w": 1, "sym": "S", "sig": 0, "ent": 5_000, "ext": 30_000, "kind": "stop", "mo": "2026-01", "period": "2026",
            "pnl": 0.0, "ent_px": 100.2e8, "b0": 0, "n": 40}
    setup = {"L": 100.0, "members": [(99.9, 1, 2), (100.0, 3, 4)], "tick": 0.01}
    t = K.Trade(meta, setup, "/nonexistent")
    lo, last = bars(100.2)
    t._px = {"lo": lo, "last": last, "hi": np.full(N, 101.0), "first": np.full(N, 100.2)}
    lo[5] = 90.0                                            # a low BEFORE the fill inside the entry second (tape bar)
    assert t.i0 == 6
    assert K.apply_tickfix([t], {"x": {"after": [100.12, 100.30, 100.2, 100.25, 7], "before": [90.0, 100.3, 100.3, 100.2, 9]}}) == 1
    assert t.i0 == 5 and t.px["lo"][5] == 100.12 and t.px["last"][5] == 100.25                # the pre-fill low is gone
    t2 = K.Trade(meta, setup, "/nonexistent")
    t2._px = {"lo": lo.copy(), "last": last.copy(), "hi": np.full(N, 101.0), "first": np.full(N, 100.2)}
    K.apply_tickfix([t2], {"x": {"after": None, "before": [90.0, 100.3, 100.3, 100.21, 9]}})
    assert t2.px["lo"][5] == t2.px["hi"][5] == t2.px["last"][5] == 100.21                       # neutral at the last print at or before the fill
