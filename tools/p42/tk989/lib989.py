#!/usr/bin/env python3
"""TK-989: pure functions of the fill-line comparison (no IO): real-print prices of a leg, deviations, closer-line labels, day-block bootstrap.

Prices are ints in 1e-8 (as the engine, the book and the tape store), notionals in $. A leg arrives at A (= the engine fill ms, trigger + 4 ms);
the real prints are public aggTrades rows (t ms, price e8, notional $, taker_buy) of the same side as the leg: taker buys for an exit (a buy),
taker sells for an entry (a sell). A window (A + lo, A + hi] excludes t = A (the engine knows every print with t <= A at arrival).
"""
import numpy as np

PX = 1e8
WINDOWS = {"R1": (0, 50), "R2": (50, 250), "R3": (0, 1000)}


def same_side(buy_leg, taker_buy):
    """mask of the prints of the leg's side: an exit (buy) meets taker buys, an entry (sell) meets taker sells."""
    return taker_buy if buy_leg else ~taker_buy


def dev_bps(x, ref, buy_leg):
    """+ = x is worse for us than ref (a buy pays more, a sell receives less)."""
    s = 1.0 if buy_leg else -1.0
    return s * (x - ref) / ref * 1e4


def first_print(t, p, tb, A, buy_leg):
    """(price e8, gap ms) of the first same-side print with t > A, or (nan, nan)."""
    i0 = int(np.searchsorted(t, A, "right"))
    m = same_side(buy_leg, tb[i0:])
    j = np.flatnonzero(m)
    if len(j) == 0:
        return float("nan"), float("nan")
    k = i0 + int(j[0])
    return float(p[k]), float(t[k] - A)


def window_vwap(t, p, v, tb, A, lo, hi, N, buy_leg):
    """VWAP (price e8, by quantity) of the first N $ of same-side prints in (A + lo, A + hi], the last print used pro rata.
    -> (vwap, flow $ of the window); vwap = nan when the window holds < N $ (thin)."""
    i0 = int(np.searchsorted(t, A + lo, "right"))
    i1 = int(np.searchsorted(t, A + hi, "right"))
    m = same_side(buy_leg, tb[i0:i1])
    pp, vv = p[i0:i1][m].astype(np.float64), v[i0:i1][m]
    flow = float(vv.sum())
    if flow + 1e-9 < N or N <= 0:
        return float("nan"), flow
    cum = np.cumsum(vv)
    k = min(int(np.searchsorted(cum, N, "left")), len(cum) - 1)  # float sums can fall a hair short of N
    use = vv[: k + 1].copy()
    use[-1] -= cum[k] - N
    qty = use / (pp[: k + 1] / PX)
    return float(use.sum() / qty.sum() * PX), flow


def last_print(t, p, tb, A, buy_leg):
    """price e8 of the last same-side print with t <= A (the engine's price for an exit), nan if none."""
    i1 = int(np.searchsorted(t, A, "right"))
    j = np.flatnonzero(same_side(buy_leg, tb[:i1]))
    return float(p[j[-1]]) if len(j) else float("nan")


def closer(dE, dB, margin=1.0):
    """per leg: 'E' if |dev(pE, pR)| < |dev(pB, pR)| - margin, 'B' if the book is closer by the same margin, else 'T'."""
    a, b = abs(dE), abs(dB)
    return np.where(a < b - margin, "E", np.where(b < a - margin, "B", "T"))


def day_boot(day, *vals, fn, draws=2000, seed=989, ci=(5, 95)):
    """day-block bootstrap: resample the days with replacement; fn(*per-draw sums per value array) -> statistic.
    vals = arrays aligned with day; the per-day sums of every array are resampled together.
    -> (point estimate, lo, hi)."""
    day = np.asarray(day)
    ud, inv = np.unique(day, return_inverse=True)
    sums = [np.bincount(inv, weights=np.asarray(x, dtype=np.float64), minlength=len(ud)) for x in vals]
    point = fn(*[s.sum() for s in sums])
    rng = np.random.default_rng(seed)
    n = len(ud)
    out = np.empty(draws)
    for i in range(draws):
        idx = rng.integers(0, n, n)
        out[i] = fn(*[s[idx].sum() for s in sums])
    return float(point), float(np.nanpercentile(out, ci[0])), float(np.nanpercentile(out, ci[1]))


def mean_ratio(a, b):
    return a / b if b else float("nan")


def leg_prices(t, p, v, tb, A, N, buy_leg):
    """the real-print prices of one leg arriving at A with notional N $ on the public prints (t, p, v, tb):
    -> dict p_last (last same-side print <= A, the engine's price rule), p_r0 + gap g (first print > A), p_r1 / p_r2 / p_r3 with their window flow $."""
    out = dict(p_last=last_print(t, p, tb, A, buy_leg))
    out["p_r0"], out["g"] = first_print(t, p, tb, A, buy_leg)
    for name, (lo, hi) in WINDOWS.items():
        px, flow = window_vwap(t, p, v, tb, A, lo, hi, N, buy_leg)
        out["p_" + name.lower()], out["f_" + name.lower()] = px, flow
    return out


def tick_e8(p):
    """the price tick of a coin-day file = the gcd of ALL its price steps (ints e8; prereg § 9.7); 0 if no step."""
    d = np.unique(np.abs(np.diff(np.asarray(p, dtype=np.int64))))
    d = d[d > 0]
    return int(np.gcd.reduce(d)) if len(d) else 0


def era(day):
    """book window era of a day (TK-986 § 2.1.2): 100 ms to 2025-08-12, 50 ms to 2026-04-12, «step» to 2026-05-11, 25 ms after."""
    return "100ms" if day <= "2025-08-12" else ("50ms" if day <= "2026-04-12" else ("step" if day <= "2026-05-11" else "25ms"))


W_ERA = {"100ms": 100, "50ms": 50, "step": 50, "25ms": 25}  # B' freshening start tb - W; «step» takes the larger neighbour (50): prereg names no W for it
VT_EDGE = 990  # the vendor tape window is the capture times +- ~1 000 ms: a group later than the last capture + 990 ms has no vendor tape


def last_print_ms(t, tb, A, buy_leg):
    """ms of the last same-side print with t <= A, nan if none."""
    i1 = int(np.searchsorted(t, A, "right"))
    j = np.flatnonzero(same_side(buy_leg, tb[:i1]))
    return float(t[j[-1]]) if len(j) else float("nan")


def book_rule(bids, asks, vtape, vt, tb, t, N, buy_leg, W=0, freshen=None, walk_usd=None):
    """B-rule(t) / B'-rule(t) (prereg § 2): the stored capture (bids, asks) taken at tb, brought forward with the vendor prints in [tb - W, t) (never the group's own,
    which sit at t), then the walk of N $ (a buy walks the asks, a sell the bids). vtape = list of (t, p, q, seller_aggr), vt = its numpy times.
    -> (vwap e8, top e8, exhausted); (nan, nan, True) on an empty side. freshen / walk_usd injected from sim984."""
    lo = tb - W
    i0, i1 = int(np.searchsorted(vt, lo, "left")), int(np.searchsorted(vt, t, "left"))
    b, a = freshen(bids, asks, vtape[i0:i1], lo, t)
    lv = a if buy_leg else b
    if not lv:
        return float("nan"), float("nan"), True
    _, vw, exh = walk_usd(lv, N)
    return float(vw), float(lv[0][0]), bool(exh)


def plant_tape(A, N, buy_leg, p_e, levels, lam, t_prev=200, t_grp=10, PXs=1e8, QXs=1e3):
    """synthetic PUBLIC tape of ONE leg for the G-plant test (prereg § 3): one same-side row at A - t_prev at the engine price, then a group of exactly N $ at
    A + t_grp priced row by row at (1 - lam) * p_e + lam * (the level of the book walk); lam = 0 -> truth = engine, lam = 1 -> truth = book.
    levels = [(p, q)] best first of the book the leg meets at A + t_grp. -> (t, p, v, taker_buy) arrays."""
    rows = [(A - t_prev, int(round(p_e)), 1.0)]
    need = float(N)
    for p, q in levels:
        v = p / PXs * q / QXs
        take = min(v, need)
        rows.append((A + t_grp, int(round((1 - lam) * p_e + lam * p)), take))
        need -= take
        if need <= 1e-9:
            break
    else:
        if need > 1e-9:
            rows.append((A + t_grp, int(round((1 - lam) * p_e + lam * levels[-1][0])), need))
    t = np.array([r[0] for r in rows], dtype=np.int64)
    p = np.array([r[1] for r in rows], dtype=np.int64)
    v = np.array([r[2] for r in rows])
    return t, p, v, np.full(len(rows), bool(buy_leg))


def fresh_enough(age, limit):
    """staleness match (prereg § 9.1-2): a group is read only if the age of the quote it is scored against is <= the limit (p95 of the leg's own staleness)."""
    return np.asarray(age) <= limit


AGE_B = ((0, 25, "<=25"), (25, 100, "25-100"), (100, 250, "100-250"), (250, 1000, "250-1000"))
AGE_E = ((0, 5, "<=5"), (5, 50, "5-50"), (50, 500, "50-500"), (500, 1e12, ">500"))


def age_bucket(age, buckets):
    for lo, hi, name in buckets:
        if (age <= hi and age >= lo) if lo == 0 else (lo < age <= hi):
            return name
    return "na"


def tick_bucket(tick_bps):
    return "<1" if tick_bps < 1 else ("1-5" if tick_bps <= 5 else ">5")


def find_groups(t, p, v, tb, A, N, buy_leg, ss=None, win=1000, nearest=10):
    """anchored real takers (prereg § 2): runs of consecutive rows of ONE taker side with the same ms stamp, side = the leg's side, notional G >= N,
    inside [A - win, A + win]; the nearest `nearest` by |t - A|. -> list of dict(t, dt, G, top, vwap, e_price) (prices e8; e_price = the price of the last
    same-side row before the group in file order, nan if none). ss = flatnonzero of the leg's side over the whole tape (precomputed per trade)."""
    i0 = int(np.searchsorted(t, A - win, "left"))
    i1 = int(np.searchsorted(t, A + win, "right"))
    while i0 > 0 and t[i0 - 1] == t[i0] and tb[i0 - 1] == tb[i0]:
        i0 -= 1  # a run is never cut at the window edge
    if i1 <= i0:
        return []
    if ss is None:
        ss = np.flatnonzero(same_side(buy_leg, tb))
    ts, ps, vs, bs = t[i0:i1], p[i0:i1], v[i0:i1], tb[i0:i1]
    brk = np.concatenate([[True], (ts[1:] != ts[:-1]) | (bs[1:] != bs[:-1])])
    starts = np.flatnonzero(brk)
    ends = np.concatenate([starts[1:], [len(ts)]])
    cand = []
    for s, e in zip(starts.tolist(), ends.tolist()):
        if bool(bs[s]) != buy_leg:
            continue
        G = float(vs[s:e].sum())
        if G + 1e-9 >= N:
            cand.append((abs(int(ts[s]) - A), int(ts[s]), s, e, G))
    cand.sort()
    out = []
    for _, tt_, s, e, G in cand[:nearest]:
        cum = np.cumsum(vs[s:e])
        k = min(int(np.searchsorted(cum, N, "left")), len(cum) - 1)
        use = vs[s:s + k + 1].copy()
        use[-1] -= cum[k] - N
        pp = ps[s:s + k + 1].astype(np.float64)
        vwap = float(use.sum() / (use / (pp / PX)).sum() * PX)
        pos = int(np.searchsorted(ss, i0 + s)) - 1
        out.append(dict(t=tt_, dt=tt_ - A, G=G, top=float(ps[s]), vwap=vwap, e_price=float(p[ss[pos]]) if pos >= 0 else float("nan"),
                        e_t=float(t[ss[pos]]) if pos >= 0 else float("nan")))
    return out
