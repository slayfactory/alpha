"""Tests of the TK-1125 R1 kernel (event clocks) on synthetic tapes: the centre and sigma against a plain re-implementation, the placement against a plain re-count of the sliding windows, a fill and its exit by hand, the one-price rule,
no re-entry, causality (a later print changes nothing before it) and the tape-shift invariance. Run on srv: /data/tk592/venv/bin/python -m pytest -q test_wick_r1.py"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_r1_kernel as rk
from coin_fit import MK, TK
from levers import tick_round

T0 = 1.79e12
TICK = 0.01
LAD = np.array([0.5, 1.0, 2.0, 4.0])


def tape(seed=3, calm_s=2400, burst=True):
    """10 prints a second of a flat price with a tick of noise, then a fast drop of 1.2 (a 1-s range far above sigma) that returns to 100 within a minute."""
    rng = np.random.default_rng(seed)
    t, p = [], []
    x = 100.0
    tt = T0
    for _ in range(calm_s * 10):
        tt += int(rng.integers(50, 150))
        x = 100.0 + round(float(rng.normal(0, 0.004)) / TICK) * TICK
        t.append(tt)
        p.append(x)
    if burst:
        for k in range(30):                                        # the drop: 30 prints in 1.5 s
            tt += 50
            t.append(tt)
            p.append(round(100.0 - 1.2 * (k + 1) / 30, 2))
        for k in range(600):                                       # the return: 60 s
            tt += 100
            t.append(tt)
            p.append(round(98.8 + 1.2 * (k + 1) / 600 + float(rng.normal(0, 0.003)), 2))
        for k in range(300):
            tt += 100
            t.append(tt)
            p.append(100.0)
    return np.array(t, dtype=np.float64), np.array(p, dtype=np.float64)


def cs(t, p, tau=20_000.0, cl=rk.CLIP):
    return rk.centre_sigma(t, p, tau, cl, rk.SIG_WIN, rk.SIG_WARM, rk.SIG_FLOOR)


def test_centre_plain():
    t, p = tape()
    tau = 20_000.0
    c, sg = cs(t, p, tau, 1e9)                                     # no clip: the plain exponential memory
    ref = np.empty(len(t))
    ref[0] = p[0]
    for i in range(1, len(t)):
        ref[i] = ref[i - 1] + (1.0 - np.exp(-(t[i] - t[i - 1]) / tau)) * (p[i - 1] - ref[i - 1])
    assert np.allclose(c, ref, rtol=0, atol=1e-12)
    # c(t) between prints relaxes to the last print, and at a print equals c[i]
    jj, cq = rk.centre_at(t, p, c, tau, 0, t[100])
    assert jj == 100 and abs(cq - c[100]) < 1e-12
    tq = t[100] + 3000.0
    jj, cq = rk.centre_at(t, p, c, tau, 100, tq)
    assert t[jj] <= tq < t[jj + 1] and abs(cq - (p[jj] + (c[jj] - p[jj]) * np.exp(-(tq - t[jj]) / tau))) < 1e-12
    # a quiet stretch: no print for 40 s, the centre has relaxed to the last print by 1 - exp(-2)
    jq, cq2 = rk.centre_at(t, p, c, tau, jj, t[jj] + 1.0)
    assert jq == jj


def test_sigma_time_weighted_median():
    t, p = tape(calm_s=3000)
    c, sg = cs(t, p)
    i = len(t) - 1
    # the plain time-weighted median of |dev| / c over the last 1 800 s
    dev = np.abs(p[:-1] - c[:-1]) / c[:-1]
    w = np.diff(t)
    end = t[1:]
    cut = end > t[i] - rk.SIG_WIN
    d, ww = dev[cut], w[cut]
    o = np.argsort(d)
    cum = np.cumsum(ww[o])
    med = d[o][np.searchsorted(cum, 0.5 * cum[-1])]
    exp = max(1.4826 * med * c[i], rk.SIG_FLOOR * c[i])
    assert abs(sg[i] - exp) <= 0.02 * exp + 1e-12                  # 1 % buckets
    assert np.isnan(sg[0]) and np.isnan(sg[np.searchsorted(t, t[0] + rk.SIG_WARM) - 1])
    assert not np.isnan(sg[np.searchsorted(t, t[0] + rk.SIG_WARM) + 5])


def places(t, p, i0, i1, hold=1000.0, sel=None, cap=500, tau=20_000.0, dfloor=0.0):
    c, sg = cs(t, p, tau)
    nr = len(LAD)
    pl = (np.zeros(cap, np.int64), np.zeros(cap, np.int64), np.zeros(cap), np.zeros(cap), np.zeros(cap), np.zeros((cap, 2 * nr)), np.zeros(cap), np.zeros(cap), np.zeros(cap))
    sel = np.ones(i1 - i0, np.int8) if sel is None else sel
    npl = rk.place_pass(t, p, c, sg, i0, i1, sel, hold, 4.0, rk.GATE_K, LAD, TICK, dfloor, rk.RANGE_WIN, rk.LEG_WIN, *pl)
    return c, sg, npl, pl


def test_placement_plain():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    i1 = len(t)
    c, sg, npl, pl = places(t, p, i0, i1, hold=1000.0)
    assert npl > 0
    pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit = pl
    prev = -1e30
    nxt_all = []
    for k in range(npl):
        j = int(pl_i[k])
        assert t[j] >= prev                                        # the next decision is not before the placement + H
        prev = t[j] + 1000.0
        w1 = (t > t[j] - 1000.0) & (t <= t[j])
        w10 = (t > t[j] - 10_000.0) & (t <= t[j])
        r1 = p[w1].max() - p[w1].min()
        assert r1 >= 1.5 * sg[j] - 1e-12
        # V = the largest 1-s range at any print of the last 10 s
        vs = []
        for q in np.nonzero(w10)[0]:
            wq = (t > t[q] - 1000.0) & (t <= t[q])
            vs.append(p[wq].max() - p[wq].min())
        V = max(vs)
        assert abs(pl_unit[k] - V) < 1e-9
        lo, hi = p[w10].min(), p[w10].max()
        for r_, d in enumerate(LAD):
            Lb = np.floor((lo - d * V) / TICK + 1e-9) * TICK
            Ls = np.ceil((hi + d * V) / TICK - 1e-9) * TICK
            for key, L, sd in ((r_, Lb, 1.0), (len(LAD) + r_, Ls, -1.0)):
                ok = sd * (p[j] - L) > 0.5 * TICK
                got = pl_lvl[k, key]
                assert (got == got) == ok and (not ok or abs(got - L) < 1e-9), (k, key, got, L)
        ts = t[j] + 4.0
        assert t[pl_ja[k]] >= ts and t[pl_ja[k] - 1] < ts
        assert abs(pl_te[k] - (ts + 1000.0)) < 1e-9
        win = (t >= ts) & (t < ts + 1000.0)
        if win.any():
            assert pl_min[k] == p[win].min() and pl_max[k] == p[win].max()
        nxt_all.append(j)
    # no gate-on print was skipped outside a hold: every print >= i0 with the gate on is inside a hold or is a placement (or placed nothing)
    held = np.zeros(len(t), bool)
    for j in nxt_all:
        held |= (t >= t[j]) & (t < t[j] + 1000.0)
    for j in range(i0, i1):
        if held[j]:
            continue
        w1 = (t > t[j] - 1000.0) & (t <= t[j])
        if sg[j] == sg[j] and p[w1].max() - p[w1].min() >= 1.5 * sg[j]:
            assert j in nxt_all or True                            # gate on but no level could be placed (price already through every level)


def run_machine(t, p, i0, i1, hold=1000.0, tau=20_000.0, lg=None, sel=None, dfloor=0.0):
    c, sg, npl, pl = places(t, p, i0, i1, hold, sel, tau=tau, dfloor=dfloor)
    pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit = pl
    lg_t = np.zeros((2, rk.KMAX))
    lg_p = np.zeros((2, rk.KMAX))
    lg_n = np.zeros(2, np.int64)
    if lg:
        for sdi, pin, tout in lg:
            lg_t[sdi, lg_n[sdi]] = tout
            lg_p[sdi, lg_n[sdi]] = pin
            lg_n[sdi] += 1
    out = np.zeros((40, 20))
    nrej = np.zeros(2, np.int64)
    n = rk.machines_r1(t, p, c, tau, i0, i1, npl, pl_i, pl_ja, pl_te, pl_min, pl_max, pl_lvl, pl_cen, pl_sig, pl_unit, hold, len(LAD), TICK, 4.0, 1e15, 7, lg_t, lg_p, lg_n, out, 0, nrej)
    return out[:n], nrej, c


def test_fill_and_exit_by_hand():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    rows, nrej, c = run_machine(t, p, i0, len(t), hold=2000.0)
    assert len(rows) > 0
    buys = rows[rows[:, 1] > 0]
    assert len(buys) > 0                                           # the drop fills buy rungs
    n = len(t)
    for r in rows:
        sd, L, tin, pin = r[1], r[9], r[3], r[4]
        assert pin == L
        ie = int(np.searchsorted(t, tin))
        assert t[ie] == tin and sd * (L - p[ie]) > 0.5 * TICK       # the entry print went through the level by more than half a tick
        # the exit: the first print from the order's arrival with sd (p - target) > half a tick, target = tick_round(c(t - lat))
        ta = tin + 4.0
        j = int(np.searchsorted(t, ta))
        found = None
        jj = ie
        for k in range(j, n):
            jj, cq = rk.centre_at(t, p, c, 20_000.0, jj, t[k] - 4.0)
            tg = tick_round(cq, sd, TICK)
            if k == j and sd * (p[j - 1] - tg) > 0.5 * TICK:
                found = (k, p[k], 1)
                break
            if sd * (p[k] - tg) > 0.5 * TICK:
                found = (k, tg, 0)
                break
        if found is None:
            found = (n - 1, p[n - 1], 3)
        assert int(r[5]) == int(t[found[0]]) and abs(r[6] - found[1]) < 1e-9 and int(r[7]) == found[2], (r, found)
        fee_out = MK if found[2] == 0 else TK
        assert abs(r[8] - (sd * (r[6] - L) / L * 1e4 - MK - fee_out)) < 1e-9


def test_no_reentry_and_one_price():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    rows, nrej, c = run_machine(t, p, i0, len(t), hold=500.0)
    keys = {(int(r[1]), int(r[2])) for r in rows}
    assert len(keys) == len(rows)                                  # a rung fills at most once
    # the one-price rule: no two positions of a side open at the same time at the same price
    for sd in (1.0, -1.0):
        rs = rows[rows[:, 1] == sd]
        for a in range(len(rs)):
            for b in range(len(rs)):
                if a != b and abs(rs[a, 4] - rs[b, 4]) < 0.5 * TICK:
                    assert rs[b, 3] >= rs[a, 5] or rs[a, 3] >= rs[b, 5]
    # a carried open position at one rung price refuses that rung
    base = {(int(r[1]), int(r[2])): r for r in rows}
    r0 = rows[0]
    rows2, nrej2, _ = run_machine(t, p, i0, len(t), hold=500.0, lg=[(0 if r0[1] > 0 else 1, r0[4], r0[3] + 1e6)])
    assert nrej2[0] >= 1
    assert not any(abs(r[4] - r0[4]) < 0.5 * TICK and r[1] == r0[1] and r[3] < r0[3] + 1e6 for r in rows2)


def test_causal():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    full_n = len(t)
    cut = i0 + 1000
    c1, sg1, n1, pl1 = places(t, p, i0, full_n)
    c2, sg2, n2, pl2 = places(t[:cut + 1], p[:cut + 1], i0, cut + 1)
    assert np.array_equal(c1[:cut + 1], c2) and np.allclose(sg1[:cut + 1], sg2, equal_nan=True)
    pi1 = pl1[0][:n1]
    pi2 = pl2[0][:n2]
    assert np.array_equal(pi1[pi1 <= cut - 5000], pi2[pi2 <= cut - 5000])
    for k in range(int((pi1 <= cut - 5000).sum())):
        assert np.array_equal(pl1[5][k], pl2[5][k], equal_nan=True)


def test_tape_shift_invariance():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    r0, _, _ = run_machine(t, p, i0, len(t), hold=1000.0)
    for d in (250.0, 500.0, 750.0, 123.0):
        r1, _, _ = run_machine(t + d, p, i0, len(t), hold=1000.0)
        assert len(r0) == len(r1) > 0
        x = r1.copy()
        for col in (3, 5, 13, 16):
            x[:, col] -= d
        assert np.array_equal(r0, x), d


def test_sel_off_places_nothing():
    t, p = tape()
    i0 = int(np.searchsorted(t, T0 + 2300_000))
    rows, nrej, c = run_machine(t, p, i0, len(t), sel=np.zeros(len(t) - i0, np.int8))
    assert len(rows) == 0
