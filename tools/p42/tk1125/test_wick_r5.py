"""TK-1125 R5: tests of the per-stack walker `wick_r5_kernel.stack_walk`.
1. A stack of ONE fill under the percent twins of the E1 per-fill rules equals `wick_e1_kernel.walk_rule` (exit print, price, how, net, mfe, mae) on a synthetic tape: zero rule, stop, take, trailing stop, trailing take (i), breakeven.
2. Hand-built stacks: the stack stop in % of the capital closes EVERY open fill at one print (how 8, taker, `lat` after the trigger); the exit at the average price; the size cut at the k-th fill; the far-target split; the frozen centre; the centre with memory 20 s equals the base.
Run on srv: `cd <code dir> && /data/tk592/venv/bin/python -m pytest test_wick_r5.py -q`."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_e1_kernel as ek
import wick_r5_kernel as k5
from coin_fit import MK, STEP, TK, grid_filter
from levers import tick_round

TICK = 0.01
LAT = 4.0


def synth(seed=3, n=60000):
    rng = np.random.default_rng(seed)
    t = (1_790_000_000_000 + np.cumsum(rng.integers(1, 300, n))).astype(np.int64)
    p = np.round(100.0 + np.cumsum(rng.normal(0, 0.03, n)) + 2.0 * np.sin(np.arange(n) / 4000.0), 2)
    w0 = (int(t[0]) // STEP) * STEP
    ns = (int(t[-1]) - w0) // STEP + 1
    y, c, sg = grid_filter(t, p, w0, ns)
    return t, p, w0, y, c, sg


def cand_row(t, p, c, w0, ie, sd):
    s = int((t[ie] - LAT - w0) // STEP)
    ep = p[ie]
    tg = tick_round(ep + 1.0 * (c[s] - ep), sd, TICK)
    return [0, sd, ie, t[ie], ep, ep, c[s], 0.1, 0.05, tg, s, 0, 0, 0, 0, 0, 0, 0], s


def pairs(t, p, c, w0, n, step=2500, start=3000):
    out = []
    for ie in range(start, n - 3000, step):
        s = int((t[ie] - LAT - w0) // STEP)
        for sd in (1.0, -1.0):
            if sd * (c[s] - p[ie]) > 0.05:
                out.append((ie, sd))
                break
    return out


def run_one(t, p, c, w0, row, par, cap=1000.0):
    X = np.zeros((1, 8))
    k5.stack_walk(t, p, len(t), TICK, LAT, c, True, w0, np.array([row], dtype=np.float64), 1, np.array([0.01]), cap, par, X)
    return X[0]


def e1_walk(t, p, c, w0, row, rp):
    sd, ie, ep = row[1], int(row[2]), row[4]
    dist = sd * (row[6] - ep)
    return ek.walk_rule(t, p, len(t), ie, ep, sd, TICK, LAT, c, w0, row[5], row[9], dist, row[8], rp), dist


def test_zero_rule_equals_walk_rule():
    t, p, w0, y, c, sg = synth()
    nn = 0
    for ie, sd in pairs(t, p, c, w0, len(t)):
        row, s = cand_row(t, p, c, w0, ie, sd)
        (kx, xp, how, net, mfe, mae, cutf), dist = e1_walk(t, p, c, w0, row, np.zeros(ek.NP))
        x = run_one(t, p, c, w0, row, k5.sp_zero() if hasattr(k5, "sp_zero") else np.zeros(k5.NPAR))
        assert (int(x[0]), x[2], int(x[3])) == (kx, xp, how), (ie, sd)
        assert abs(x[4] - net) < 1e-9 and abs(x[5] - mfe) < 1e-9 and abs(x[6] - mae) < 1e-9
        nn += 1
    assert nn >= 10


def test_percent_twins_of_the_e1_rules_on_one_fill():
    t, p, w0, y, c, sg = synth(seed=5)
    cases = 0
    for ie, sd in pairs(t, p, c, w0, len(t), step=1800):
        row, s = cand_row(t, p, c, w0, ie, sd)
        ep = row[4]
        dist0 = sd * (row[6] - ep)
        pc = lambda x: x * dist0 / ep * 100.0                  # a fraction of d in % of the entry
        unit_pc = row[8] / ep * 100.0
        for kind in ("stop", "take", "ts", "tti", "be"):
            rp = np.zeros(ek.NP)
            par = np.zeros(k5.NPAR)
            if kind == "stop":
                rp[0] = 0.5
                par[k5.P_STOPPX] = pc(0.5)
            elif kind == "take":
                rp[1], rp[2] = 1.0, 0.4
                par[k5.P_TAKEPX] = pc(0.4)
            elif kind == "ts":
                rp[3], rp[4] = 0.25, 0.5
                par[k5.P_TSA], par[k5.P_TSB] = pc(0.25), pc(0.5)
            elif kind == "tti":
                rp[5] = 2.0
                par[k5.P_TTK] = 2.0 * unit_pc
            else:
                rp[8] = 0.25
                par[k5.P_BEA] = pc(0.25)
            (kx, xp, how, net, mfe, mae, cutf), dist = e1_walk(t, p, c, w0, row, rp)
            x = run_one(t, p, c, w0, row, par)
            how_map = {8: 9}                                       # the E1 stop (how 8) is the stack stop in % of the price (how 9; how 8 is the stop on the capital)
            ok = (int(x[0]) == kx) and abs(x[2] - xp) < 1e-9 and int(x[3]) == how_map.get(how, how) and abs(x[4] - net) < 1e-6
            assert ok, (kind, ie, sd, (kx, xp, how, net), tuple(x[:5]))
            cases += 1
    assert cases >= 40


def tape(prices, dt=100, t0=1_790_000_000_000):
    t = (t0 + np.arange(len(prices)) * dt).astype(np.int64)
    return t, np.asarray(prices, dtype=np.float64)


def flat_centre(t, level):
    w0 = (int(t[0]) // STEP) * STEP
    ns = (int(t[-1]) - w0) // STEP + 3
    return w0, np.full(ns, float(level))


def long_row(ie, ep, t, centre_level, w0):
    s = int((t[ie] - LAT - w0) // STEP)
    return [0, 1.0, ie, t[ie], ep, ep, centre_level, 0.1, 0.05, centre_level, s, 0, 0, 0, 0, 0, 0, 0]


def walk(t, p, w0, gc, rows, par, cap=1000.0, natf=None):
    cand = np.array(rows, dtype=np.float64)
    nc = len(rows)
    X = np.zeros((nc, 8))
    k5.stack_walk(t, p, len(t), TICK, LAT, gc, True, w0, cand, nc, np.full(nc, np.nan) if natf is None else natf, cap, par, X)
    return X


def test_stack_stop_closes_every_fill_at_one_print():
    # three long fills at 100.0 / 99.0 / 98.0 (500 $ each) at prints 2 / 7 / 12; a 2.5 % stop of a 1 000 $ capital = 25 $.
    # open loss: 15.05 $ after the third fill at 98.0 (below 25), 30.2 $ at the first 97.0 print (print 15) -> the order is sent there and arrives 100 ms later (print 16, 97.0): ALL THREE leave at it, taker.
    prices = [100.0] * 5 + [99.0] * 5 + [98.0] * 5 + [97.0] * 5 + [96.5] * 20
    t, p = tape(prices)
    w0, gc = flat_centre(t, 105.0)
    rows = [long_row(2, 100.0, t, 105.0, w0), long_row(7, 99.0, t, 105.0, w0), long_row(12, 98.0, t, 105.0, w0)]
    par = np.zeros(k5.NPAR)
    par[k5.P_STOPCAP] = 2.5
    X = walk(t, p, w0, gc, rows, par)
    assert all(int(x) == 16 for x in X[:, 0]) and all(int(h) == 8 for h in X[:, 3]) and (X[:, 2] == 97.0).all()
    assert abs(X[0, 4] - ((97.0 - 100.0) / 100.0 * 1e4 - MK - TK)) < 1e-9
    # a 1.5 % stop (15 $) is crossed after the SECOND fill (15.05 $ at print 10, 98.0): the stack of two leaves at print 11; the third fill is a new stack
    par[k5.P_STOPCAP] = 1.5
    X = walk(t, p, w0, gc, rows, par)
    assert int(X[0, 0]) == 11 and int(X[1, 0]) == 11 and int(X[2, 0]) != 11


def test_average_price_exit_and_take():
    prices = [100.0] * 5 + [98.0] * 6 + [99.05] * 2 + [100.0] * 5 + [101.0] * 4
    t, p = tape(prices)
    w0, gc = flat_centre(t, 110.0)
    rows = [long_row(2, 100.0, t, 110.0, w0), long_row(8, 98.0, t, 110.0, w0)]
    par = np.zeros(k5.NPAR)
    par[k5.P_AVGARM] = 2
    X = walk(t, p, w0, gc, rows, par)
    # the stack's average price (equal 500 $ notionals): 1000 / (500/100 + 500/98 / 500 x 500) = harmonic ~ 98.99 -> the level 98.99 (ticks 98.99/99.0) is crossed at the 99.05 print
    assert int(X[0, 3]) == 15 and int(X[1, 3]) == 15 and X[0, 2] == X[1, 2]
    avg = 2.0 / (1 / 100.0 + 1 / 98.0)
    assert abs(X[0, 2] - tick_round(avg, 1.0, TICK)) < 1e-9
    # without the rule both wait for the centre at 110: end of the tape
    X0 = walk(t, p, w0, gc, rows, np.zeros(k5.NPAR))
    assert int(X0[0, 3]) == 3


def test_cut_at_the_kth_fill_keeps_the_rest():
    prices = [100.0] * 4 + [99.0] * 4 + [98.5] * 12 + [99.5] * 6 + [111.0] * 4
    t, p = tape(prices)
    w0, gc = flat_centre(t, 110.0)
    rows = [long_row(2, 100.0, t, 110.0, w0), long_row(6, 99.0, t, 110.0, w0)]
    par = np.zeros(k5.NPAR)
    par[k5.P_CUTK] = 2
    par[k5.P_CUTF] = 0.5
    X = walk(t, p, w0, gc, rows, par)
    assert X[0, 7] == 1.0 and X[1, 7] == 1.0
    cut_p = 98.5                                        # the order sent at the 2nd fill (print 6) arrives lat 4 ms later = the next print (100 ms step): a print at 99.0 or 98.5
    first = X[0, 4]
    full = (111.0 - 100.0) / 100.0 * 1e4 - MK - MK       # the rest leaves at the centre 110 (maker, the print 111 is beyond)
    rest = (110.0 - 100.0) / 100.0 * 1e4 - MK - MK
    cutv = lambda pc: (pc - 100.0) / 100.0 * 1e4 - MK - TK
    # the cut price is the print after the 2nd fill: index 7 = 99.0
    assert abs(first - (0.5 * cutv(99.0) + 0.5 * rest)) < 1e-6


def test_far_split_and_frozen_centre():
    prices = [100.0] * 4 + [97.0] * 10 + [103.0] * 10 + [104.0] * 6 + [120.0] * 6
    t, p = tape(prices)
    w0, gc = flat_centre(t, 103.0)
    row = long_row(2, 100.0, t, 103.0, w0)
    par = np.zeros(k5.NPAR)
    par[k5.P_FAR] = 2.0
    X = walk(t, p, w0, gc, [row], par)
    # the live-centre half exits at 103.0; the far half rests at 100 + 2 x 3 = 106 -> end of tape taker at 120? it is crossed by the 120 print (maker at 106)
    live = (103.0 - 100.0) / 100.0 * 1e4 - 2 * MK
    far = (106.0 - 100.0) / 100.0 * 1e4 - 2 * MK
    assert abs(X[0, 4] - 0.5 * (live + far)) < 1e-6
    par = np.zeros(k5.NPAR)
    par[k5.P_CMODE] = 1
    gc2 = gc.copy()
    gc2[:] = 90.0                                        # the live centre drops to 90: the frozen centre (103) still holds
    X2 = walk(t, p, w0, gc2, [row], par)
    assert int(X2[0, 3]) == 0 and abs(X2[0, 2] - 103.0) < 1e-9


def test_centre_memory_control_equals_the_base():
    t, p, w0, y, c, sg = synth(seed=7)
    c20 = k5.centre_tau(y, sg, 0.05)
    assert np.array_equal(c20, c)


def walk_rg(t, p, w0, gc, rows, par, rg):
    cand = np.array(rows, dtype=np.float64)
    nc = len(rows)
    X = np.zeros((nc, 8))
    k5.stack_walk(t, p, len(t), TICK, LAT, gc, True, w0, cand, nc, np.full(nc, np.nan), 1000.0, par, X, np.array(rg, dtype=np.float64))
    return X


def test_stop_from_the_deepest_rung():
    """TK-1125 P5d: the stop is a margin beyond the fill's deepest rung (a price known at the decision second), the first print at or beyond ANY open fill's stop level sends a taker for the whole stack (how 19)."""
    prices = [100.0] * 5 + [99.0] * 5 + [96.0] * 5 + [94.9] * 5 + [94.0] * 10
    t, p = tape(prices)
    w0, gc = flat_centre(t, 105.0)
    rows = [long_row(2, 100.0, t, 105.0, w0), long_row(7, 99.0, t, 105.0, w0)]
    rg = [[97.0, 8.0], [97.0, 8.0]]                       # the deepest rung 97.0, 8.0 from the centre 105
    par = np.zeros(k5.NPAR)
    par[k5.P_RGK] = 0.25                                  # margin 2.0 -> the stop level 95.0: first print at or below = print 15 (94.9), the exit is the next print (lat 4 ms < dt)
    X = walk_rg(t, p, w0, gc, rows, par, rg)
    assert all(int(x) == 16 for x in X[:, 0]) and all(int(h) == 19 for h in X[:, 3]) and (X[:, 2] == 94.9).all()
    assert abs(X[0, 4] - ((94.9 - 100.0) / 100.0 * 1e4 - MK - TK)) < 1e-9 and abs(X[1, 4] - ((94.9 - 99.0) / 99.0 * 1e4 - MK - TK)) < 1e-9
    par = np.zeros(k5.NPAR)
    par[k5.P_RGX] = 1.0                                   # 1 % of 97.0 = 0.97 -> the stop level 96.03: the 96.0 print (index 10) is the trigger, the exit is print 11
    X = walk_rg(t, p, w0, gc, rows, par, rg)
    assert all(int(x) == 11 for x in X[:, 0]) and all(int(h) == 19 for h in X[:, 3]) and (X[:, 2] == 96.0).all()
    par = np.zeros(k5.NPAR)
    par[k5.P_RGK] = 1.0                                   # margin 8.0 -> the stop level 89.0: never reached, both wait for the centre (105): the end of the tape (taker)
    X = walk_rg(t, p, w0, gc, rows, par, rg)
    assert all(int(h) == 3 for h in X[:, 3])
    # the ladders differ by fill: the second fill's deepest rung is 98.0 (D = 7) -> its stop 98.0 - 0.25 x 7 = 96.25 is crossed first (the 96.0 print) and closes BOTH
    par = np.zeros(k5.NPAR)
    par[k5.P_RGK] = 0.25
    X = walk_rg(t, p, w0, gc, rows, par, [[97.0, 8.0], [98.0, 7.0]])
    assert all(int(x) == 11 for x in X[:, 0]) and all(int(h) == 19 for h in X[:, 3])
    # the cell off (rg given, both parameters 0) and rg omitted both reproduce the zero rule
    X0 = walk(t, p, w0, gc, rows, np.zeros(k5.NPAR))
    Xo = walk_rg(t, p, w0, gc, rows, np.zeros(k5.NPAR), rg)
    assert np.array_equal(X0, Xo)
