#!/usr/bin/env python3
"""TK-1001: the daily table of the 539 contracts (UTC days 2025-08-01 … 2026-12-10) from stored 1-minute bars, no download.

  /data/tk592/venv/bin/python -I market.py <out.npz>          (srv; numpy + zstandard; imports bars42 from the same directory)

Sources: the merged store `/data/bars/m42/<SYM>.m42` (days to 2026-11-24) and the TK-1000 window cache `/data/tk1000/w/n2/cache/<SYM>.b42` (T0 2026-11-05, to 2026-12-10); on the days both hold, the cache wins and the two are compared (printed).
Per contract and day: open (first minute with a bar), high, low, close (last minute with a bar), number of minutes with a bar `nv` (a day with nv < 60 is empty = NaN).
Also writes the BTC minute closes of the whole period (`btc_min`, `btc_t0_min`) for the trade-level look.
"""
import datetime as dt
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(1, "/data/tk1001/code")
import bars42  # noqa: E402

UNIVERSE = "/data/tk1000/w/universe/symbols-crypto-c539.txt"
STORE = "/data/bars/m42"
CACHE = "/data/tk1000/w/n2/cache"
D0, D1 = dt.date(2025, 8, 1), dt.date(2026, 12, 10)
CACHE_T0 = dt.date(2026, 11, 5)
EPOCH = dt.date(1970, 1, 1)
MINV = 60


def ab(d):
    return (d - EPOCH).days


def day_stats(day):
    """day: int64 (5, 1440) → (o, h, l, c, nv) of the minutes with a bar."""
    ok = (day[3] > 0) & (day[0] > 0)
    nv = int(ok.sum())
    if nv < MINV:
        return (np.nan,) * 4 + (nv,)
    idx = np.flatnonzero(ok)
    return (day[0][idx[0]] / 1e8, day[1][ok].max() / 1e8, day[2][ok].min() / 1e8, day[3][idx[-1]] / 1e8, nv)


def main(out):
    syms = open(UNIVERSE).read().strip().split(",")
    days = [D0 + dt.timedelta(k) for k in range((D1 - D0).days + 1)]
    nd, ns = len(days), len(syms)
    A = np.full((4, ns, nd), np.nan)
    NV = np.zeros((ns, nd), np.int32)
    src = np.zeros((ns, nd), np.int8)        # 1 = store, 2 = cache
    cmp_n = cmp_bad = 0
    for i, s in enumerate(syms):
        by = {}
        p = f"{STORE}/{s}.m42"
        if os.path.exists(p):
            b, ds, _ = bars42.read_store(p)
            for d, off, ln in ds:
                if ab(D0) <= d <= ab(D1):
                    by[d] = (1, bars42.decode_day(b[off:off + ln]))
        pc = f"{CACHE}/{s}.b42"
        if os.path.exists(pc):
            n, m, _ = bars42.load_full(pc)
            for k in range(0, n // 1440):
                d = ab(CACHE_T0) + k
                if d > ab(D1) or d < ab(D0):
                    continue
                dd = m[:, k * 1440:(k + 1) * 1440]
                if (dd[3] > 0).sum() < MINV:
                    continue
                if d in by:
                    a, c = day_stats(by[d][1]), day_stats(dd)
                    if a[4] >= MINV:
                        cmp_n += 1
                        cmp_bad += int(abs(a[0] - c[0]) > 1e-9 * a[0] or abs(a[3] - c[3]) > 1e-9 * a[3])
                by[d] = (2, dd)
        for d, (sr, dd) in by.items():
            j = d - ab(D0)
            o, h, l, c, nv = day_stats(dd)
            A[:, i, j] = (o, h, l, c)
            NV[i, j] = nv
            src[i, j] = sr
    # BTC minutes of the whole period (store, cache over it)
    t0 = ab(D0) * 1440
    btc = np.zeros(((ab(D1) + 1) * 1440 - t0, 4), np.int64)       # o, h, l, c ×1e8
    b, ds, _ = bars42.read_store(f"{STORE}/BTCUSDT.m42")
    for d, off, ln in ds:
        if ab(D0) <= d <= ab(D1):
            x = bars42.decode_day(b[off:off + ln])
            btc[d * 1440 - t0:(d + 1) * 1440 - t0] = x[:4].T
    n, m, _ = bars42.load_full(f"{CACHE}/BTCUSDT.b42")
    c0 = ab(CACHE_T0) * 1440
    for k in range(n):
        if (m[3, k] > 0) and c0 + k - t0 < len(btc):
            btc[c0 + k - t0] = m[:4, k]
    np.savez_compressed(out, O=A[0], H=A[1], L=A[2], C=A[3], nv=NV, src=src, syms=np.array(syms), day0=np.array([ab(D0)]), btc_min=btc, btc_t0_min=np.array([t0]))
    have = np.isfinite(A[0]).sum()
    print(f"contracts {ns} days {nd} contract-days with a bar {have} of {ns * nd}; overlap store/cache {cmp_n} contract-days, open/close differ in {cmp_bad}")
    print("contract-days from the cache:", int((src == 2).sum()), "from the store:", int((src == 1).sum()))
    j = days.index(dt.date(2026, 12, 10))
    print("contracts with a bar on 2026-12-10:", int(np.isfinite(A[0][:, j]).sum()), "on 2026-11-24:", int(np.isfinite(A[0][:, days.index(dt.date(2026, 11, 24))]).sum()),
          "on 2025-08-01:", int(np.isfinite(A[0][:, 0]).sum()))


if __name__ == "__main__":
    main(sys.argv[1])
