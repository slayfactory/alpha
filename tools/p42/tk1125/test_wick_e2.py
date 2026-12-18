#!/usr/bin/env python3
"""TK-1125 E2 kernel tests (numba, run on srv): `walk_rule2` with rp[10:] = 0 is E1's `walk_rule` on random paths and random E1 rule rows (so it is K8 / exit_trade3 with the E1 additions); every new exit obeys its definition on a hand-made tape."""
import os
import sys

import numpy as np
import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_e1_kernel as ek
import wick_e2_kernel as e2k
from coin_fit import STEP
from test_wick_e1 import tape, entry, TICK

NAN = float("nan")
W0 = 1_000_000.0


def w2(t, p, ie, ep, sd, gc, c, rp, lat=4.0, sec=0, natp=NAN, cis=NAN, cc=NAN, unit=None, w0=W0):
    dist = sd * (c - ep)
    return e2k.walk_rule2(t, p, len(t), ie, ep, sd, TICK, lat, gc, w0, ep, c, dist, TICK if unit is None else unit, sec, natp, cis, cc, np.array(rp, dtype=np.float64))


def pad(rp):
    r = np.zeros(e2k.NP2)
    r[:len(rp)] = rp
    return r


@pytest.mark.parametrize("seed", range(8))
@pytest.mark.parametrize("sd", [1.0, -1.0])
def test_zero_extension_equals_e1(seed, sd):
    t, p, gc, w0 = tape(seed)
    rng = np.random.default_rng(300 + seed)
    for _ in range(30):
        ie, ep = entry(t, p, rng, sd)
        c = ep + sd * float(rng.integers(3, 40)) * TICK
        dist = sd * (c - ep)
        r1 = np.zeros(ek.NP)
        for q in rng.choice(ek.NP, size=int(rng.integers(0, 3)), replace=False):
            r1[q] = {0: 1.0, 1: float(rng.integers(1, 3)), 2: 0.5, 3: 0.25, 4: 0.5, 5: 2.0, 6: 0.5, 7: 1.0, 8: 0.25, 9: 1.0}[int(q)]
        if r1[1] == 0.0:
            r1[2] = 0.0
        a = ek.walk_rule(t, p, len(t), ie, ep, sd, TICK, 4.0, gc, w0, ep, c, dist, 0.05, r1)
        b = e2k.walk_rule2(t, p, len(t), ie, ep, sd, TICK, 4.0, gc, w0, ep, c, dist, 0.05, 0, NAN, NAN, NAN, pad(r1))
        assert a[0] == b[0] and a[2] == b[2] and abs(a[1] - b[1]) < 1e-12 and all(abs(a[i] - b[i]) < 1e-9 for i in (3, 4, 5, 6))


def hand_tape(n=400, rise_from=100, rise_to=60):
    """Flat at 100.00 for `rise_from` prints, then +1 tick a print up to +rise_to ticks, then flat; 100 ms apart."""
    t = W0 + np.arange(n) * 100.0
    p = np.full(n, 100.0)
    for i in range(rise_from, n):
        p[i] = 100.0 + TICK * min(i - rise_from + 1, rise_to)
    return t, p


def test_frozen_centre_is_the_leg_start_value():
    t, p = hand_tape()
    gc = np.full(60, 100.0 + 50 * TICK)
    gc[10:] = 100.0 + 10 * TICK                                              # the live centre walks to the price
    live = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([]))
    assert live[2] == 0 and abs(live[1] - 100.10) < 1e-9
    frz = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0] * 10 + [1, 10]), sec=15)       # frozen at gc[15 - 10] = 100.50
    assert frz[2] == 0 and abs(frz[1] - 100.50) < 1e-9 and frz[0] > live[0]


def test_partial_distance_to_the_live_centre():
    t, p = hand_tape()
    gc = np.full(60, 100.0 + 40 * TICK)
    r = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 40 * TICK, pad([0] * 10 + [2, 0.5]))
    assert r[2] == 0 and abs(r[1] - 100.20) < 1e-9
    r = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 40 * TICK, pad([0] * 10 + [2, 1.0]))
    b = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 40 * TICK, pad([]))
    assert r[0] == b[0] and abs(r[1] - b[1]) < 1e-12
    tm = 200.0 - p                                                           # the mirror: a short, the price falls
    gm = np.full(60, 100.0 - 40 * TICK)
    s = w2(t, tm, 2, 100.0, -1.0, gm, 100.0 - 40 * TICK, pad([0] * 10 + [2, 0.5]))
    assert s[2] == 0 and abs(s[1] - 99.80) < 1e-9


def test_fixed_profit_take_in_percent():
    t, p = hand_tape()
    gc = np.full(60, 100.0 + 50 * TICK)
    r = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0, 3, 0.1]))
    assert r[2] == 7 and abs(r[1] - 100.10) < 1e-9
    r = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0, 3, 2.0]))       # 2 % = 2.00 is beyond the centre: the centre exit stays
    assert r[2] == 0 and abs(r[1] - 100.50) < 1e-9


def test_natr_take_and_stop_and_nan_is_off():
    t, p = hand_tape()
    gc = np.full(60, 100.0 + 50 * TICK)
    r = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0, 4, 1.5]), natp=20 * TICK)       # take at 30 ticks
    assert r[2] == 7 and abs(r[1] - 100.30) < 1e-9
    b = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([]))
    r = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0, 4, 1.5]), natp=NAN)
    assert r[0] == b[0] and r[2] == b[2]
    n = 400
    t = W0 + np.arange(n) * 100.0
    p = np.concatenate([np.full(100, 100.0), 100.0 - TICK * np.arange(1, 61), np.full(n - 160, 100.0 - 60 * TICK)])
    r = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0] * 12 + [1.0]), natp=20 * TICK)
    assert r[2] == 8 and p[r[0]] <= 100.0 - 20 * TICK + 1e-9 and r[0] < n - 1
    r = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0] * 12 + [1.0]), natp=NAN)
    assert r[2] == 3


def test_stop_in_d_and_in_natr_the_nearer_wins():
    n = 400
    t = W0 + np.arange(n) * 100.0
    p = np.concatenate([np.full(100, 100.0), 100.0 - TICK * np.arange(1, 61), np.full(n - 160, 100.0 - 60 * TICK)])
    gc = np.full(60, 100.0 + 50 * TICK)
    a = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([1.0] + [0] * 11 + [1.0]), natp=20 * TICK)       # d stop at 50 ticks, NATR stop at 20 ticks: the 20-tick one
    b = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0] * 12 + [1.0]), natp=20 * TICK)
    assert a[0] == b[0] and a[2] == 8


def test_time_cap_exit_is_the_first_print_after_cap_plus_latency():
    n = 400
    t = W0 + np.arange(n) * 100.0
    p = np.full(n, 100.0)
    gc = np.full(60, 100.0 + 50 * TICK)
    r = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0] * 13 + [1, 1.0]), cis=5000.0)
    tc = t[2] + 5000.0 + 4.0
    kx = int(np.searchsorted(t, tc, side="left"))
    assert r[2] == 14 and r[0] == kx
    r2 = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0] * 13 + [1, 2.0]), cis=5000.0)       # m = 2: twice the median
    assert r2[2] == 14 and t[r2[0]] >= t[2] + 10_000.0 + 4.0 and t[r2[0] - 1] < t[2] + 10_000.0 + 4.0
    r3 = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0] * 13 + [2, 1.0]), cc=NAN)       # a causal cap that does not exist = no cap
    assert r3[2] == 3
    r4 = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 50 * TICK, pad([0] * 13 + [2, 1.0]), cc=5000.0)
    assert r4[2] == 14 and r4[0] == kx
    assert r[3] < 0.0                                                             # taker exit at the entry price: the two fees cost


def test_time_cap_does_not_override_an_earlier_centre_exit():
    t, p = hand_tape(rise_from=20)
    gc = np.full(60, 100.0 + 5 * TICK)
    base = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 5 * TICK, pad([]))
    capped = w2(t, p, 2, 100.0, 1.0, gc, 100.0 + 5 * TICK, pad([0] * 13 + [1, 100.0]), cis=100000.0)
    assert capped[0] == base[0] and capped[2] == base[2] == 0
