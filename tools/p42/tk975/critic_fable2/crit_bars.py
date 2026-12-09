#!/usr/bin/env python3
"""Critic TK-975 (fable2, 10.12.2026): independent recompute of the fixed cell on minute bars + baselines.
Own level / event code (pandas rolling, no code shared with tk975.py except the m42 day decoder).

  python3 crit_bars.py run <src m42|k24> <out_dir>      per-coin trades of all variants -> <out_dir>/<src>-<SYM>.npz
  (analysis: crit_an.py)

Variants (column `var`):
  0  D1 replica: 30-day extreme (43 200 min, age >= 4 320), Z 10, entry zone + 3.39 bps, exits from minute m+1, take touch, stop -150 flat
  1  same events, harsh fills: take needs 2 bps trade-through, stop filled at min(stop, bar open) - 3 bps, time exit - 1.5 bps
  2  same events, entry at the OPEN of minute m+1 (+1 bps), harsh fills (fully causal on bars)
  3  same events, no speed cap (all first touches)
  10 + k: level-age ladder with the D1 fill model, speed cap 38: k=0 1-day (age 240), 1 7-day (1 440), 2 14-day (2 880), 3 60-day (8 640)
  20 random lines (start every 120 min, line 20 bps away, zone 10 bps before it), speed cap 38, D1 fill model; column `dist` = bps from
     the line to the 30-day extreme on the trade side (nan if none)
  21 random lines, harsh fills + next-minute-open entry (pair of var 2)
"""
import datetime as dt
import glob
import os
import sys

import numba
import numpy as np
import pandas as pd

sys.path.insert(0, "/data/tk-975/code/tools/p42")
import bars42 as B  # noqa: E402

D = 1440
Z, TAKE, STOP, HOLD, CAP, SLIP = 10.0, 200.0, 150.0, 30, 38.0, 3.39
BUSY_MIN = 1830 / 60.0
E0 = dt.date(1970, 1, 1)


def aday(d):
    return (d - E0).days


def load_m42(sym):
    b, days, _ = B.read_store(f"/data/bars/m42/{sym}.m42")
    a0, a1 = min(d for d, _, _ in days), max(d for d, _, _ in days)
    n = (a1 - a0 + 1) * D
    cols = np.zeros((5, n))
    ok = np.zeros(n, bool)
    for d, off, ln in days:
        k = (d - a0) * D
        cols[:, k:k + D] = B.decode_day(b[off:off + ln])
        ok[k:k + D] = True
    ok &= cols[1] > 0
    return a0 * D, cols[0], cols[1], cols[2], cols[3], cols[4] / 1e5, ok


def load_k24(sym):
    a = np.load(f"/data/tk-975/crit3/k24/{sym}.npz")
    t = a["t"]
    m0 = int(t.min()) // D * D
    n = (int(t.max()) // D + 1) * D - m0
    cols = np.zeros((5, n))
    ok = np.zeros(n, bool)
    i = t - m0
    for k, key in enumerate("ohlc"):
        cols[k, i] = a[key] * 1e8
    cols[4, i] = a["qv"]
    ok[i] = True
    ok &= cols[1] > 0
    return m0, cols[0], cols[1], cols[2], cols[3], cols[4], ok


def ym(minute):
    d = E0 + dt.timedelta(days=int(minute) // D)
    return f"{d.year}-{d.month:02d}"


def levels(x, ok, w, age):
    """prior-window extreme (q-space), aged flag, level-episode id. x = +high or -low, nan where missing."""
    s = pd.Series(np.where(ok, x, np.nan))
    lvl = s.rolling(w, min_periods=int(0.9 * w)).max().shift(1).to_numpy()
    rec = s.rolling(age - 1, min_periods=1).max().shift(1).to_numpy()
    aged = ~np.isnan(lvl) & ~(rec >= lvl)
    prev_l = np.r_[np.nan, lvl[:-1]]
    prev_a = np.r_[False, aged[:-1]]
    new = aged & (~prev_a | (lvl != prev_l))
    return lvl, aged, np.cumsum(new)


def first_touches(o, x, ok, lvl, aged, eid, d, m_lo, m_hi):
    zq = lvl - np.abs(lvl) * Z / 1e4
    mm = np.arange(len(x))
    cand = ok & aged & (d * o < zq) & (x >= zq) & (mm >= m_lo) & (mm < m_hi)
    out, seen = [], set()
    for m in np.nonzero(cand)[0]:
        if eid[m] in seen:
            continue
        seen.add(eid[m])
        out.append((int(m), float(lvl[m])))
    return out


@numba.njit(cache=True)
def sim(o, h, l, c, m, d, qe, qt, k0, harsh):
    qs = qe - abs(qe) * STOP / 1e4
    thr = abs(qt) * 2.0 / 1e4 if harsh else 0.0
    for k in range(k0, m + HOLD + 1):
        if d == 1:
            fav, adv, op = h[k], l[k], o[k]
        else:
            fav, adv, op = -l[k], -h[k], -o[k]
        if adv <= qs:
            if harsh:
                f = min(qs, op) if k > k0 else qs
                return 2, (f - qe) / abs(qe) * 1e4 - 3.0, k
            return 2, -STOP, k
        if fav >= qt + thr:
            return 1, (qt - qe) / abs(qe) * 1e4, k
    g = (d * c[m + HOLD] - qe) / abs(qe) * 1e4
    return 3, g - (1.5 if harsh else 0.0), m + HOLD


def trade_rows(var, evs, d, o, h, l, c, ok, rank_of, m0, cap, mode, extra=None):
    """mode 0 = D1 fills, 1 = harsh fills, 2 = next-minute open + harsh. -> rows (var, d, m_abs, k_exit_abs, kind, g, sp, rank, extra)."""
    rows, busy = [], -1.0
    n = len(o)
    for i, (m, lq) in enumerate(evs):
        if m + HOLD + 1 >= n or m < 2:
            continue
        rk = rank_of.get(ym(m0 + m), 999)
        if rk > 100:
            continue
        if not ok[m - 1:m + HOLD + 1].all() or c[m + HOLD] <= 0:
            continue
        zq = lq - abs(lq) * Z / 1e4
        sp = (zq - d * o[m - 1]) / abs(zq) * 1e4
        if sp > cap or m < busy:
            continue
        qt = lq + abs(lq) * TAKE / 1e4
        if mode == 2:
            qe = d * o[m + 1] + abs(o[m + 1]) * 1.0 / 1e4
            if qe >= qt:
                continue
        else:
            qe = zq + abs(zq) * SLIP / 1e4
        kind, g, kx = sim(o, h, l, c, m, d, qe, qt, m + 1, mode >= 1)
        busy = m + BUSY_MIN
        rows.append((var, d, m0 + m, m0 + kx, kind, g, sp, rk, np.nan if extra is None else extra[i]))
    return rows


def run_coin(args):
    src, sym, ranks, lo, hi, out = args
    dst = f"{out}/{src}-{sym}.npz"
    if os.path.exists(dst):
        return
    m0, o, h, l, c, qv, ok = (load_m42 if src == "m42" else load_k24)(sym)
    n = len(o)
    m_lo, m_hi = aday(lo) * D - m0, (aday(hi) + 1) * D - m0
    rows = []
    rng = np.random.default_rng(31337 + sum(map(ord, sym)))
    for d in (1, -1):
        x = h if d == 1 else -l
        lv30, ag30, id30 = levels(x, ok, 43_200, 4_320)
        ev = first_touches(o, x, ok, lv30, ag30, id30, d, m_lo, m_hi)
        rows += trade_rows(0, ev, d, o, h, l, c, ok, ranks, m0, CAP, 0)
        rows += trade_rows(1, ev, d, o, h, l, c, ok, ranks, m0, CAP, 1)
        rows += trade_rows(2, ev, d, o, h, l, c, ok, ranks, m0, CAP, 2)
        rows += trade_rows(3, ev, d, o, h, l, c, ok, ranks, m0, 1e9, 0)
        for k, (w, age) in enumerate(((1_440, 240), (10_080, 1_440), (20_160, 2_880), (86_400, 8_640))):
            lv, ag, eid = levels(x, ok, w, age)
            evk = first_touches(o, x, ok, lv, ag, eid, d, m_lo, m_hi)
            rows += trade_rows(10 + k, evk, d, o, h, l, c, ok, ranks, m0, CAP, 0)
        # random lines
        starts = np.arange(max(m_lo, 2), min(m_hi, n) - 400, 120)
        starts = starts + rng.integers(0, 120, size=len(starts))
        fq = np.where(ok, x, -np.inf)
        evp, dist = [], []
        for s in starts:
            if not ok[s]:
                continue
            lq = d * o[s] * (1 + d * 2 * Z / 1e4)
            zq = lq - abs(lq) * Z / 1e4
            seg = fq[s + 1:s + 361] >= zq
            if not seg.any():
                continue
            m = s + 1 + int(np.argmax(seg))
            if d * o[m] >= zq:
                continue
            evp.append((int(m), float(lq)))
            dist.append((lv30[m] - lq) / abs(lq) * 1e4 if not np.isnan(lv30[m]) else np.nan)
        rows += trade_rows(20, evp, d, o, h, l, c, ok, ranks, m0, CAP, 0, dist)
        rows += trade_rows(21, evp, d, o, h, l, c, ok, ranks, m0, CAP, 2, dist)
    a = np.array(rows, np.float64).reshape(-1, 9)
    np.savez_compressed(dst, a=a, sym=np.array(sym))
    print(sym, len(a), flush=True)


def ranks_rankpit():
    r = {}
    for line in open("/data/tk973/rankpit.csv").read().split("\n")[1:]:
        if line:
            m, k, s, _ = line.split(",")
            r.setdefault(s, {})[m] = int(k)
    return r


def ranks_k24(out):
    """month -> rank by quote volume of the 90 days before the 1st of the month, all downloaded USDT symbols (point-in-time)."""
    cache = f"{out}/k24-dayvol.npz"
    if os.path.exists(cache):
        z = np.load(cache, allow_pickle=True)
        syms, dv, a0 = list(z["syms"]), z["dv"], int(z["a0"])
    else:
        files = sorted(glob.glob("/data/tk-975/crit3/k24/*.npz"))
        a0, a1 = aday(dt.date(2023, 10, 1)), aday(dt.date(2024, 12, 31))
        syms, dv = [], np.zeros((len(files), a1 - a0 + 1))
        for i, f in enumerate(files):
            a = np.load(f)
            syms.append(os.path.basename(f)[:-4])
            di = a["t"] // D - a0
            q = (di >= 0) & (di <= a1 - a0)
            np.add.at(dv[i], di[q], a["qv"][q])
        np.savez(cache, syms=np.array(syms), dv=dv, a0=a0)
    r = {}
    for mth in range(1, 13):
        a1 = aday(dt.date(2024, mth, 1)) - a0
        tot = dv[:, a1 - 90:a1].sum(1)
        order = np.argsort(-tot)
        for k, i in enumerate(order[:300], 1):
            if tot[i] > 0:
                r.setdefault(syms[i], {})[f"2024-{mth:02d}"] = k
    return r


def main():
    src, out = sys.argv[2], sys.argv[3]
    os.makedirs(out, exist_ok=True)
    if src == "m42":
        ranks = ranks_rankpit()
        lo, hi = dt.date(2025, 1, 1), dt.date(2026, 11, 24)
        have = lambda s: os.path.exists(f"/data/bars/m42/{s}.m42")  # noqa: E731
    else:
        ranks = ranks_k24(out)
        lo, hi = dt.date(2024, 1, 1), dt.date(2024, 12, 11)
        have = lambda s: True  # noqa: E731
    jobs = [(src, s, r, lo, hi, out) for s, r in sorted(ranks.items()) if min(r.values()) <= 100 and have(s)]
    print("coins", len(jobs), flush=True)
    import multiprocessing as mp
    with mp.Pool(2) as p:
        list(p.imap_unordered(run_coin, jobs))
    print("ALLDONE", flush=True)


if __name__ == "__main__":
    main()
