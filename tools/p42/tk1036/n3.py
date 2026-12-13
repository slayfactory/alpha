#!/usr/bin/env python3
"""TK-1036 N3 = the shape twin of the retest events (protocol section 6.3 / 8; defined before the run).

Real events = the R-pool band entries of the TK-1029 scan (d 0.3 %, W 15 min, band entry at / after our exit; 268 rows of kb/task/TK-1029/retests.csv).
For every real event up to 3 pseudo-events (seed 10363, 6 tries each) on the SAME coin and the SAME calendar month, causal:
  random start a in the month; H = the highest print of the 60 completed minutes before a minute k (>= a); the pseudo-break = the first print <= H x 0.99 of the first such minute;
  the pseudo-entry = the first later print >= H x (1 - d) within W min of the break (the break is skipped, the scan goes on, when no print returns);
  scan horizon 24 h after a. No look at the held / failed label, the level or our trades.
Proximity print (critic's ask): how many draws land within +-60 min of a real setup (a base entry) of the same coin.

  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python n3.py <retests.csv> <out.json> [break fraction, default 0.99]   (one process)
The break depth D of the MD readings: 0.997 (D 0.3 %) and 0.98 (D 2 %) - the same 268 events set gives the draw count.
"""
import csv
import datetime as dt
import json
import sys

import numpy as np

import collect as C           # tools/p42/tk1026/collect.py (path, full, STORES)
import lib as L

H1, H24, MIN = 3_600_000, 86_400_000, 60_000
BREAK, WINDOW_MIN, DRAWS, TRIES, SEED = 0.99, 15, 3, 6, 10363


def month_range(ms):
    d = dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc)
    m0 = dt.datetime(d.year, d.month, 1, tzinfo=dt.timezone.utc)
    m1 = dt.datetime(d.year + (d.month == 12), 1 if d.month == 12 else d.month + 1, 1, tzinfo=dt.timezone.utc)
    return int(m0.timestamp() * 1000), int(m1.timestamp() * 1000)


def find_shape(t, p, a, d=0.003, w_min=WINDOW_MIN):
    """first pseudo-event at / after a in the ticks t (ms), p (e8): dict(tb, pb, H, tin, pin) or None. Ticks start at a - 60 min."""
    t0 = a - H1
    nmin = int((t[-1] - t0) // MIN) + 1
    mi = ((t - t0) // MIN).astype(np.int64)
    first = np.r_[0, np.flatnonzero(np.diff(mi)) + 1]
    mh = np.full(nmin, -1, np.int64)
    ml = np.full(nmin, 10**14, np.int64)
    mh[mi[first]] = np.maximum.reduceat(p, first)
    ml[mi[first]] = np.minimum.reduceat(p, first)
    if nmin <= 60:
        return None
    hm = np.lib.stride_tricks.sliding_window_view(mh, 60).max(1)       # hm[j] = max of minutes j .. j+59  ->  H of minute k = hm[k - 60]
    ks = np.arange(60, nmin)
    Hk = hm[ks - 60]
    cand = ks[(Hk > 0) & (ml[ks] * 10000 <= Hk * int(BREAK * 10000))]
    skip_until = 0
    for k in cand:
        H = int(hm[k - 60])
        i0 = int(np.searchsorted(t, t0 + int(k) * MIN, "left"))
        i1 = int(np.searchsorted(t, t0 + (int(k) + 1) * MIN, "left"))
        q = p[i0:i1]
        j = int(np.argmax(q * 10000 <= H * int(BREAK * 10000)))
        if q[j] * 10000 > H * int(BREAK * 10000):
            continue
        ib = i0 + j
        if t[ib] < skip_until:
            continue
        j1 = int(np.searchsorted(t, t[ib] + w_min * MIN, "right"))
        r = p[ib + 1:j1]
        thr = H * (10000 - int(d * 10000)) // 10000
        hit = np.flatnonzero(r >= thr)
        if len(hit):
            ie = ib + 1 + int(hit[0])
            return dict(tb=int(t[ib]), pb=int(p[ib]), H=H, tin=int(t[ie]), pin=int(p[ie]))
        skip_until = int(t[ib]) + w_min * MIN
    return None


def draw(sym, per, m0, hi, rng, d=0.003):
    for _try in range(TRIES):
        a = int(rng.integers(m0, hi))
        t, p, okd = C.path(per, sym, a - H1, a + H24)
        if not C.full(okd, a - H1, a + H24) or len(t) < 100:
            continue
        r = find_shape(t, p, a, d)
        if r:
            r["a"] = a
            return r
    return None


def real_events(path):
    ev, setups = [], {}
    for r in csv.DictReader(open(path)):
        setups.setdefault(r["sym"], []).append((int(r["ent"]), int(r["sig"])))
        if r["t_in"] and r["t_break"] and int(r["t_in"]) >= int(r["ext"]) and int(r["t_in"]) - int(r["t_break"]) <= WINDOW_MIN * MIN:
            ev.append(dict(period=r["period"], sym=r["sym"], ent=int(r["ent"]), ext=int(r["ext"]), tb=int(r["t_break"]), tin=int(r["t_in"])))
    return ev, setups


def main(csv_path, out):
    ev, setups = real_events(csv_path)
    rng = np.random.default_rng(SEED)
    draws, miss = [], 0
    for e in ev:
        m0, m1 = month_range(e["tin"])
        hi = min(m1, C.T.LAST_MS - H24 - H1)
        for k in range(DRAWS):
            r = draw(e["sym"], e["period"], m0, hi, rng)
            if r is None:
                miss += 1
                continue
            r.update(period=e["period"], sym=e["sym"], k=k, ev=e["tin"])
            draws.append(r)
    near_any = near_own = 0
    for r in draws:
        s = setups.get(r["sym"], [])
        near_any += int(any(abs(r["tin"] - ent) <= H1 for ent, _sg in s))
        own = [x for x in ev if x["tin"] == r["ev"] and x["sym"] == r["sym"]]
        near_own += int(any(abs(r["tin"] - x["ent"]) <= H1 for x in own))
    res = dict(events=len(ev), draws=len(draws), draws_possible=len(ev) * DRAWS, missed=miss, near_any_setup_pm60=near_any, near_own_setup_pm60=near_own, seed=SEED)
    json.dump(dict(res=res, draws=draws), open(out, "w"))
    print(json.dumps(res))


if __name__ == "__main__":
    if len(sys.argv) > 3:
        BREAK = float(sys.argv[3])
    main(sys.argv[1], sys.argv[2])
