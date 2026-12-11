#!/usr/bin/env python3
"""TK-996 plants (no outcome read): (1) the dense numba kernel == `tk956/book.py::replay` on real stores (best bid / ask, band depth, touch depth, random taus);
(2) flow functions on hand-built prints; (3) the aggressor flag: taker-sell prints sit at / under the mid of the book, taker-buy at / over.

  /data/tk943/venv/bin/python plant.py <store dir> <n files> [seed]        (srv)
"""
import glob
import os
import random
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bookcond as B  # noqa: E402
import book as BK  # noqa: E402


def py_state(c, st, taus, lo_abs, hi_abs):
    out = []
    for tau, b, a in BK.replay(c, taus):
        bb = max(b) if b else None
        ba = min(a) if a else None
        dl = sum((k + st.k0) * q for k, q in b.items() if lo_abs <= k + st.k0 <= hi_abs) * st.depth_scale()
        dt = 0.0
        if bb is not None:
            import math
            lowk = int(math.ceil(0.999 * (bb + st.k0) - 1e-9))
            dt = sum((k + st.k0) * q for k, q in b.items() if lowk <= k + st.k0 <= bb + st.k0) * st.depth_scale()
        out.append((None if bb is None else bb + st.k0, None if ba is None else ba + st.k0, dl, dt))
    return out


def check_replay(path, rng, n_taus=40):
    meta, c = B.pack.read(path)
    st = B.Store(path)
    if not st.ok or len(st.bt) < 1000:
        return None
    t0, t1 = int(st.bt[0]), int(st.bt[-1])
    taus = sorted(rng.randint(t0, t1) for _ in range(n_taus))
    # band around a mid-ish level: take the best bid of the python replay at a random tau as L
    ref0 = list(BK.replay(c, [taus[len(taus) // 2]]))[0]
    b0 = ref0[1]
    if not b0:
        return None
    L = (max(b0) + st.k0) * st.tick * 0.998
    lo, hi = B.band_abs(L, st.tick)
    k = st.book(taus, [lo] * len(taus), [hi] * len(taus))
    ref = py_state(c, st, taus, lo, hi)
    bad = 0
    for i, (bb, ba, dl, dt) in enumerate(ref):
        kb, ka, kdl, kdt = (None if k[i, 0] < 0 else int(k[i, 0])), (None if k[i, 1] < 0 else int(k[i, 1])), k[i, 3], k[i, 4]
        if kb != bb or ka != ba or abs(kdl - dl) > 1e-6 * max(1.0, abs(dl)) or abs(kdt - dt) > 1e-6 * max(1.0, abs(dt)):
            bad += 1
            if bad <= 3:
                print("  MISMATCH", i, taus[i], (kb, ka, kdl, kdt), (bb, ba, dl, dt))
    return len(taus), bad, len(st.bt), st.nK


def check_flow():
    st = object.__new__(B.Store)
    st.k0, st.tick, st.qd, st.qs = 0, 0.5, 0, 1.0
    # prints: (t ms, price ticks, qty, buyer_is_maker)
    t0 = 10_000_000
    rows = [(t0 + 100, 200, 4, True), (t0 + 100, 200, 9, False), (t0 + 1500, 200, 2, True), (t0 + 2500, 202, 6, True), (t0 + 2999, 202, 1, True), (t0 + 3000, 200, 100, True)]
    st.tr_t = np.array([r[0] for r in rows], np.int64)
    st.tr_k = np.array([r[1] for r in rows], np.int64)
    st.tr_q = np.array([r[2] for r in rows], np.int64)
    st.tr_bm = np.array([r[3] for r in rows], bool)
    # (t0, t0 + 3000): the sells at +100 (4 x 100), +1500 (2 x 100), +2500 (6 x 101), +2999 (1 x 101); the print at +3000 excluded (strict), the buy excluded
    exp = 4 * 100.0 + 2 * 100.0 + 6 * 101.0 + 1 * 101.0
    got = st.sell_notional(t0 - 1, t0 + 3000)
    assert abs(got - exp) < 1e-9, (got, exp)
    assert abs(st.sell_notional(t0 + 100, t0 + 3000) - (exp - 400.0)) < 1e-9          # t > t0 + 100 strict
    # reference: fill = t0 + 1_800_000 + 3000; the prints above sit in the buckets 0, 1, 2 (aligned at fill - 30 min = t0 + 3000 - ... ) -> build explicitly
    fill = t0 + 1_800_000
    st.tr_t = np.array([fill - 1_800_000 + 500, fill - 1_800_000 + 1500, fill - 1_800_000 + 1600, fill - 5000], np.int64)
    st.tr_k = np.array([200, 200, 200, 200], np.int64)
    st.tr_q = np.array([1, 2, 3, 7], np.int64)
    st.tr_bm = np.array([True, True, True, True])
    med, nw = st.sell_ref(fill, 1)
    assert nw == 1800 and med == 0.0, (med, nw)                                       # mostly empty seconds
    med2, nw2 = st.sell_ref(fill, 1800)
    assert nw2 == 1 and abs(med2 - 100.0 * (1 + 2 + 3 + 7)) < 1e-9, (med2, nw2)      # one window = everything
    med3, nw3 = st.sell_ref(fill, 1799)
    assert nw3 == 2
    assert B.band_abs(100.0, 0.5) == (int(np.ceil(99.9 / 0.5 - 1e-6)), 200), B.band_abs(100.0, 0.5)
    assert B.band_abs(0.0012345, 0.0000001)[1] == 12345
    print("flow plants OK")


def check_aggressor(path, rng, n=4000):
    st = B.Store(path)
    meta, c = B.pack.read(path)
    idx = np.array(sorted(rng.sample(range(len(st.tr_t)), min(n, len(st.tr_t)))))
    taus = st.tr_t[idx]
    taus = np.unique(taus)
    o = st.book(taus, [0] * len(taus), [0] * len(taus))
    sel = {int(t): i for i, t in enumerate(taus)}
    sell_below = sell_n = buy_above = buy_n = 0
    for j in idx:
        t = int(st.tr_t[j])
        r = o[sel[t]]
        if r[0] < 0 or r[1] < 0:
            continue
        mid = (r[0] + r[1]) / 2.0
        k = st.tr_k[j] + st.k0
        if st.tr_bm[j]:
            sell_n += 1
            sell_below += k <= mid
        else:
            buy_n += 1
            buy_above += k >= mid
    print(f"aggressor: taker-sell prints at/under the mid {sell_below}/{sell_n}; taker-buy at/over {buy_above}/{buy_n}")
    assert sell_n and buy_n and sell_below / sell_n > 0.9 and buy_above / buy_n > 0.9


def main(store, nfiles, seed=1):
    rng = random.Random(seed)
    check_flow()
    fs = [f for f in glob.glob(f"{store}/*/*.t956") if 1_000_000 < os.path.getsize(f) < 20_000_000]
    rng.shuffle(fs)
    done = 0
    for f in fs:
        if done >= int(nfiles):
            break
        try:
            r = check_replay(f, rng)
        except Exception as e:  # noqa: BLE001
            print("skip", f, repr(e)[:100])
            continue
        if r is None:
            continue
        print(f"replay {os.path.relpath(f, store)}: taus {r[0]} mismatches {r[1]} rows {r[2]} levels {r[3]}")
        assert r[1] == 0
        if done == 0:
            check_aggressor(f, rng)
        done += 1
    print("PLANTS OK", done, "stores")


if __name__ == "__main__":
    main(*sys.argv[1:4])
