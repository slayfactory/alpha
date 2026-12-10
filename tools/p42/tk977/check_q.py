#!/usr/bin/env python3
"""TK-977 mechanical check of `book_q.queries` against an independent pure-python reference (tk956 `book.replay` dict book + the
print adjustment + a plain walk), on random query times of one store coin-day. No outcome is computed.

  python3 check_q.py <store .t956> [n=300]
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk956"))
import book  # noqa: E402
import pack  # noqa: E402
from run import Q, store_arrays, SIZES  # noqa: E402


def ref_walk(levels, amt, mode):
    """levels: [(px, qty)] in walk order; -> avg or nan (mode 0 notional, mode 1 qty, no remainder pricing)."""
    got = qty = 0.0
    for p, q in levels:
        if q <= 0:
            continue
        if mode == 0:
            if got + p * q >= amt:
                return amt / (qty + (amt - got) / p)
            got += p * q
            qty += q
        else:
            if qty + q >= amt:
                return (got + (amt - qty) * p) / amt
            got += p * q
            qty += q
    return np.nan


def main(path, n=300):
    A, meta, S = store_arrays(path)
    _, c = pack.read(path)
    rng = np.random.default_rng(1)
    ts = np.sort(rng.integers(S["d0"] + 3_600_000, S["t_hi"] - 60_000, n))
    q = Q()
    bbuy = q.add(ts, 1, 0)
    bsell = q.add(ts, -1, 0)
    bxs = q.add(ts, -1, 1, np.broadcast_to(np.array([3e3 / A["px"][len(A["px"]) // 2], 1.0]), (n, 2)).copy())
    r = q.run(A)
    tick, k0, kmin = S["tick"], S["k0"], S["kmin"]
    sc = 10.0 ** (-int(meta["qd"]))
    tr_t, tr_k, tr_q, tr_s = A["tr_t"], A["tr_k"] + kmin, A["tr_q"], A["tr_sell"]
    bt = A["bt"]
    bad = 0
    nfin = 0
    for i, (tau, b, a) in enumerate(book.replay(c, ts)):
        b = {k: v * sc for k, v in b.items()}
        a = {k: v * sc for k, v in a.items()}
        bb_, ba_ = (max(b) if b else None), (min(a) if a else None)
        kb = r[bbuy][0][i] + kmin if r[bbuy][0][i] >= 0 else None
        ka = r[bbuy][1][i] + kmin if r[bbuy][1][i] >= 0 else None
        if (bb_, ba_) != (kb, ka):
            bad += 1
            print("bbo", i, tau, bb_, ba_, kb, ka)
            continue
        if bb_ is None or ba_ is None or bb_ >= ba_:
            continue
        lt = bt[np.searchsorted(bt, tau, "left") - 1]
        j0, j1 = np.searchsorted(tr_t, lt, "right"), np.searchsorted(tr_t, tau, "left")
        b2, a2 = dict(b), dict(a)
        for j in range(j0, j1):
            d = b2 if tr_s[j] else a2
            if tr_k[j] in d:
                d[tr_k[j]] = max(d[tr_k[j]] - tr_q[j], 0.0)
        asks = [((k + k0) * tick, a2[k]) for k in sorted(a2)]
        bids = [((k + k0) * tick, b2[k]) for k in sorted(b2, reverse=True)]
        for z in range(2):
            for nm, lv, blk, amt, mode in (("buy", asks, bbuy, SIZES[z], 0), ("sell", bids, bsell, SIZES[z], 0),
                                           ("xsell", bids, bxs, r and None, 1)):
                if mode == 1:
                    amt = [3e3 / A["px"][len(A["px"]) // 2], 1.0][z]
                ref = ref_walk(lv, amt, mode)
                got = r[blk][3][i, z]
                if np.isfinite(ref):
                    nfin += 1
                    if not np.isclose(ref, got, rtol=1e-12, atol=0):
                        bad += 1
                        print(nm, i, tau, z, ref, got)
                elif mode == 0 and np.isfinite(got):
                    bad += 1
                    print(nm, "ref nan", i, tau, z, got)
    print(f"check_q {os.path.basename(path)}: {n} times, {nfin} finite walks compared, mismatches {bad}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main(sys.argv[1], *(int(x) for x in sys.argv[2:]))
