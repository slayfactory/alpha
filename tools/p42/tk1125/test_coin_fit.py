"""Tests of coin_fit.py: hand-computed trades on a synthetic tape, the Kalman centre against a wick, the classes, and the numba kernel against a plain-python reference on random tapes."""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf


def make_tape(extra):
    """A flat tape at 100.00 (a print every 100 ms up to t = 3 600 000 ms), then only the `extra` prints (t ms, price)."""
    t = np.append(np.arange(0, 3_600_000, 100, dtype=np.int64), [x[0] for x in extra])
    p = np.append(np.full(36_000, 100.0), [x[1] for x in extra])
    return t, p


def run(t, p, ladder, mode, f, tf=0):
    w0 = 0
    ns = 3650
    y, c, sg = cf.grid_filter(t, p, w0, ns)
    i0 = int(np.searchsorted(t, 3_000_000))
    i1 = int(np.searchsorted(t, 3_650_000, side="right"))
    out = np.zeros((1000, 11))
    n = cf.machines(t, p, i0, i1, w0, y, c, sg, np.array(ladder), 0.01, mode, f, tf, 0, out, 0)
    return out[:n], c, sg


DIP = [(3_600_000, 97.0), (3_600_300, 98.0), (3_600_600, 99.5), (3_600_900, 100.05), (3_601_200, 100.0)]


def test_filter_wick_does_not_drag_the_centre():
    t, p = make_tape([(3_600_000 + 100 * k, 95.0) for k in range(30)])          # 3 s at -5 %
    y, c, sg = cf.grid_filter(t, p, 0, 3700)
    assert abs(c[3599] - 100.0) < 0.01
    assert 3599 + 3 < 3700 and c[3603] > 99.9                                  # clipped: moves by at most 0.05 x 4 sigma a second
    assert sg[3599] == sg[3599] and abs(sg[3599] - 0.02) < 1e-5                # the floor 2 bps of 100


def test_resting_fill_and_maker_exit():
    t, p = make_tape(DIP)
    tr, c, sg = run(t, p, [100.0], 0, 1.0)                                       # sigma 0.02 -> 100 sigma = 2.00 -> the buy level 98.00; the sell level 102.00 is not touched
    assert len(tr) == 1
    r = tr[0]
    assert r[1] == 1 and r[3] == 3_600_000 and abs(r[4] - 98.0) < 1e-9          # strictly through: 97.00 < 98.00
    assert r[7] == 0 and abs(r[6] - 100.0) < 1e-9 and r[5] == 3_600_900         # the maker exit at the centre by the print 100.05
    assert abs(r[8] - ((100.0 / 98.0 - 1) * 1e4 - 2.8)) < 1e-6


def test_print_at_the_level_is_not_a_fill():
    t, p = make_tape([(3_600_000, 98.0), (3_600_300, 99.0), (3_600_900, 100.05)])
    tr, _, _ = run(t, p, [100.0], 0, 1.0, tf=0)
    assert len(tr) == 0
    tr2, _, _ = run(t, p, [100.0], 0, 1.0, tf=1)                                 # the queue-free diagnostic counts it
    assert len(tr2) == 1 and tr2[0][3] == 3_600_000


def test_virtual_entry_on_the_return():
    t, p = make_tape([(3_600_000, 97.0), (3_600_300, 98.0), (3_600_600, 99.5), (3_600_900, 100.05)])
    tr, _, _ = run(t, p, [100.0], 1, 1.0)
    assert len(tr) == 1
    r = tr[0]
    # touched at 97.00 (<= 98.00); the turn >= 25 % of (100 - 97) = 0.75 -> 97.75 first reached by the print 98.00 at +300 ms; the order arrives +304, the first print at or after is 99.50 at +600
    assert r[3] == 3_600_600 and abs(r[4] - 99.5) < 1e-9
    assert r[7] == 0 and r[5] == 3_600_900 and abs(r[6] - 100.0) < 1e-9
    assert abs(r[8] - ((100.0 / 99.5 - 1) * 1e4 - 3.5 - 1.4)) < 1e-6


def test_virtual_skipped_when_the_target_is_passed():
    t, p = make_tape([(3_600_000, 97.0), (3_600_300, 98.0), (3_600_600, 100.05)])
    tr, _, _ = run(t, p, [100.0], 1, 1.0)
    assert len(tr) == 0


def test_timeout_and_short_side():
    t, p = make_tape([(3_600_000, 97.0)] + [(3_600_000 + 1000 * k, 97.5) for k in range(1, 700)])   # never back
    tr, _, _ = run(t, p, [100.0], 0, 1.0)
    b = [x for x in tr if x[1] == 1]
    assert len(b) == 1 and b[0][7] == 2 and b[0][5] - b[0][3] > 600_000
    assert abs(b[0][6] - 97.5) < 1e-9 and abs(b[0][8] - ((97.5 / 98.0 - 1) * 1e4 - 1.4 - 3.5)) < 1e-6
    t, p = make_tape([(3_600_000, 103.0), (3_600_300, 101.0), (3_600_600, 99.95)])
    tr, _, _ = run(t, p, [100.0], 0, 1.0)
    s = [x for x in tr if x[1] == -1]
    assert len(s) == 1 and abs(s[0][4] - 102.0) < 1e-9 and s[0][7] == 0 and abs(s[0][6] - 100.0) < 1e-9
    assert abs(s[0][8] - (-(100.0 / 102.0 - 1) * 1e4 - 2.8)) < 1e-6


def ref_machines(t, p, i0, i1, w0, gy, gc, gs, ladder, tick, mode, f, touch_fill):
    """Plain python of the same specification."""
    n, ns, half = len(t), len(gc), 0.5 * tick
    rows = []

    def level(i, sd, d):
        s = (t[i] - cf.LAT - w0) // cf.STEP
        if s < 0 or s >= ns or math.isnan(gs[s]):
            return None
        raw = gc[s] - sd * d * gs[s]
        L = math.floor(raw / tick + 1e-9) * tick if sd > 0 else math.ceil(raw / tick - 1e-9) * tick
        return L, gc[s], gy[s]

    def tgt_of(L, cc, sd):
        g = L + f * (cc - L)
        return math.ceil(g / tick - 1e-9) * tick if sd > 0 else math.floor(g / tick + 1e-9) * tick

    def do_exit(ie, entry, tgt, sd, fee_in):
        te = t[ie]
        j = ie
        while j < n and t[j] < te + cf.LAT:
            j += 1
        if j >= n:
            return n - 1, p[n - 1], 3, sd * (p[n - 1] - entry) / entry * 1e4 - fee_in - cf.TK
        if sd * (p[j - 1] - tgt) > half:
            return j, p[j], 1, sd * (p[j] - entry) / entry * 1e4 - fee_in - cf.TK
        for k in range(j, n):
            if sd * (p[k] - tgt) > half:
                return k, tgt, 0, sd * (tgt - entry) / entry * 1e4 - fee_in - cf.MK
            if t[k] - te > cf.TIMEOUT:
                return k, p[k], 2, sd * (p[k] - entry) / entry * 1e4 - fee_in - cf.TK
        return n - 1, p[n - 1], 3, sd * (p[n - 1] - entry) / entry * 1e4 - fee_in - cf.TK

    for sd in (1.0, -1.0):
        for r, d in enumerate(ladder):
            i = i0
            armed = None
            while i < i1:
                lv = level(i, sd, d)
                if lv is None:
                    i += 1
                    continue
                L, cc, yy = lv
                if armed is None and sd * (yy - L) <= half:
                    i += 1
                    continue
                if mode == 0:
                    diff = sd * (L - p[i])
                    if diff > half or (touch_fill and diff > -half):
                        kx, xp, how, net = do_exit(i, L, tgt_of(L, cc, sd), sd, cf.MK)
                        rows.append((sd, r, t[i], L, t[kx], xp, how, net))
                        i = kx + 1
                        continue
                else:
                    if armed is None:
                        if sd * (L - p[i]) > -half:
                            armed = [t[i], p[i], cc, L]
                    else:
                        if sd * (armed[1] - p[i]) > 0:
                            armed[1] = p[i]
                        full = sd * (armed[2] - armed[1])
                        if full > 0 and sd * (p[i] - armed[1]) >= cf.TURN * full:
                            ta = t[i] + cf.LAT
                            j = i + 1
                            while j < n and t[j] < ta:
                                j += 1
                            L0, c0 = armed[3], armed[2]
                            armed = None
                            if j < n:
                                tg = tgt_of(L0, c0, sd)
                                if sd * (tg - p[j]) > half:
                                    kx, xp, how, net = do_exit(j, p[j], tg, sd, cf.TK)
                                    rows.append((sd, r, t[j], p[j], t[kx], xp, how, net))
                                    i = kx + 1
                                    continue
                        elif t[i] - armed[0] > cf.TIMEOUT:
                            armed = None
                i += 1
    return rows


def random_tape(seed):
    rng = np.random.default_rng(seed)
    n = 60_000
    t = np.cumsum(rng.integers(1, 400, n)).astype(np.int64)
    walk = np.cumsum(rng.normal(0, 0.004, n))
    for _ in range(25):                                                           # wicks: a spike and a return over 5 - 80 prints
        a = int(rng.integers(8000, n - 200))
        w = int(rng.integers(5, 80))
        amp = rng.choice([-1, 1]) * rng.uniform(0.5, 4.0)
        walk[a:a + w] += amp * np.linspace(1, 0.2, w)
    p = np.round((100.0 + walk) / 0.01) * 0.01
    return t, p


def test_kernel_equals_python_reference_on_random_tapes():
    for seed in range(6):
        t, p = random_tape(seed)
        w0 = int(t[0] // 1000) * 1000
        ns = int((t[-1] - w0) // 1000) - 700
        y, c, sg = cf.grid_filter(t, p, w0, ns)
        i0 = int(np.searchsorted(t, w0 + 1_000_000))
        i1 = int(np.searchsorted(t, w0 + ns * 1000 - 100_000))
        ladder = np.array([5.0, 12.0, 30.0, 70.0, 150.0])
        for mode in (0, 1):
            for f in (1.0, 0.5):
                for tf in ((0, 1) if mode == 0 else (0,)):
                    out = np.zeros((20000, 11))
                    n = cf.machines(t, p, i0, i1, w0, y, c, sg, ladder, 0.01, mode, f, tf, 0, out, 0)
                    ref = ref_machines(t, p, i0, i1, w0, y, c, sg, ladder, 0.01, mode, f, tf)
                    got = [(r[1], int(r[2]), int(r[3]), r[4], int(r[5]), r[6], int(r[7]), r[8]) for r in out[:n]]
                    key = lambda r: (r[0], r[1], r[2])
                    g, rf = sorted(got, key=key), sorted(ref, key=key)
                    assert len(g) == len(rf), (seed, mode, f, tf, len(g), len(rf))
                    for x, z_ in zip(g, rf):
                        assert x[:3] == (z_[0], z_[1], int(z_[2])) and abs(x[3] - z_[3]) < 1e-9 and x[4] == int(z_[4]) and abs(x[5] - z_[5]) < 1e-9 and x[6] == z_[6] and abs(x[7] - z_[7]) < 1e-9, (seed, mode, f, tf, x, z_)


def test_classes():
    # a wick: the extreme at T with price 96 under the centre 100, depth 4
    T = 1_000_000
    def mk(path):
        t = np.array([T - 1000, T] + [T + a for a, _ in path], dtype=np.int64)
        p = np.array([100.0, 96.0] + [b for _, b in path])
        return t, p
    D, pe = 4.0, 96.0
    # A: back to 99.5 within 1 s and stays
    t, p = mk([(500, 99.5)] + [(1000 * s, 99.9) for s in range(2, 310)])
    assert cf.classify(t, p, 1, 1.0, pe, D, T)[0] == cf.CLS_A
    # B: stays near 96.8 ... 97.2 for 300 s (about 20 % back)
    t, p = mk([(1000 * s, 96.8 + 0.4 * ((s % 3) / 2)) for s in range(1, 310)])
    r = cf.classify(t, p, 1, 1.0, pe, D, T)
    assert r[0] == cf.CLS_B and r[3] < 0.5 and r[4] < 0.5
    # C: back to half in 5 s, at 99 at 60 s
    t, p = mk([(5000, 98.2)] + [(1000 * s, 99.0) for s in range(6, 310)])
    assert cf.classify(t, p, 1, 1.0, pe, D, T)[0] == cf.CLS_C
    # the up wick (sd = -1) mirrors
    t = np.array([T - 1000, T, T + 500, T + 60_000, T + 300_000], dtype=np.int64)
    p = np.array([100.0, 104.0, 100.4, 100.1, 100.0])
    assert cf.classify(t, p, 1, -1.0, 104.0, 4.0, T)[0] == cf.CLS_A


def test_no_order_when_the_price_is_already_through():
    """The price drops to 97 and stays: one fill at the level 98.00 (the order was resting), then no new order while the last price is under the level (it would be a taker)."""
    t, p = make_tape([(3_600_000 + 100 * k, 97.0) for k in range(300)])
    tr, _, _ = run(t, p, [100.0], 0, 1.0)
    lg = [x for x in tr if x[1] == 1]
    assert len(lg) == 1 and abs(lg[0][4] - 98.0) < 1e-9 and lg[0][3] == 3_600_000
    assert lg[0][7] == 3                                                       # the tape ends before the time-out: end of tape
    t, p = make_tape([(3_600_000 + 100 * k, 97.0) for k in range(300)] + [(3_640_000, 100.05)])
    tr, _, _ = run(t, p, [100.0], 0, 1.0)
    assert len([x for x in tr if x[1] == 1]) == 1                              # the second second the price is under the level: still no second order


def test_selection_and_class_prediction():
    import coin_fit_agg as ag
    S = np.zeros((5, 6))
    S[:, :4] = [[1, -1, 0, 0], [2, -1, 0, 0], [1, 1, 0, 0], [-5, 0, 0, 0], [0, 0, 0, 0]]
    tl = np.array([0.0, 1e6, 2e6, 3e6, 50e6])
    idx = np.arange(5)
    vf, sc, ne, best = ag.choose(tl, idx, S, 3.5e6)             # windows 0..2 are known: sums 4, -1, 0, 0
    assert (vf, ne, best) == (0, 3, 0) and sc.tolist() == [4.0, -1.0, 0.0, 0.0]
    vf, sc, ne, best = ag.choose(tl, idx, S, 4.5e6)             # windows 0..3 known: sums -1, -1, 0, 0 -> no positive sum: stand aside
    assert vf == -1 and ne == 4
    assert ag.choose(tl, idx, S, 2.5e6)[0] is None             # two known windows only
    cls = np.array([0.0, 0.0, 2.0, 1.0, 2.0])
    pc, cnt = ag.predict_class(cls, tl, 4.5e6)                  # known 0..3: A A C B
    assert pc == 0.0 and cnt.tolist() == [2.0, 1.0, 1.0]
    pc, cnt = ag.predict_class(np.array([0.0, 2.0, 1.0, 2.0, 2.0]), tl, 4.5e6)   # A C B C -> C
    assert pc == 2.0
    pc, _ = ag.predict_class(np.array([0.0, 2.0, np.nan, np.nan, 2.0]), tl, 4.5e6)  # two classes known only
    assert pc != pc
