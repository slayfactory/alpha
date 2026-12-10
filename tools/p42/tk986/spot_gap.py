#!/usr/bin/env python3
"""TK-986 item 3 + 8: spot tape of the same coin (TK-907 spot store) vs the perpetual tape: coverage, clock lead-lag, and the spot-perpetual gap episodes as DATA (counts, no price outcome).

  python3 spot_gap.py <out json> <day> [<day> ...]        (srv, system python3 with numba; <= 1 core; days >= 2026-11-14 never opened)

Spot store: /data/spot/tick-store/<SPOTSYM>/<SPOTSYM>-<date>.tk (format v2, ms; the spot zip carries µs since 2025-01-01, the store keeps ms). Map futures -> spot: /data/spot/list/map.tsv (same / size-prefix 1000X -> X / alias / none).
Per coin-day (c539 coins with a spot pair, perp price divided by 1000 for the size-prefix rows):
  fresh seconds = seconds where BOTH tapes have a trade within 5 s before the second end; gap = ln(perp last) - ln(spot last) on the 1-s grid;
  dev = gap - median(gap over the previous full UTC hour of fresh seconds) (causal baseline; the first hour of a day is skipped);
  episode = |dev| >= 10 bps after >= 60 s without |dev| >= 10 bps (a not-fresh second breaks the run); end = first fresh second with |dev| < 3 bps; duration classes <= 10 s / <= 60 s / > 60 s / censored (no end by day end).
Lead-lag: ln-returns of the two last-price series on a 100-ms grid (all day), correlation at lags -2000..+2000 ms; peak lag > 0 = perp leads (spot is later); BTCUSDT also on a 10-ms grid within +-500 ms.
"""
import datetime as dt
import json
import os
import sys

import numpy as np
import numba

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ev_tape as et  # noqa: E402

SPOT = "/data/spot/tick-store"
R25, R26 = "/data/tk904/w/ticks", "/data/p42-tk599/tick-store"
MAP = "/data/spot/list/map.tsv"
C539 = "/data/p42-tk621/universe/symbols-crypto.txt"
DAY_MS = et.DAY_MS


def read(root, sym, day):
    if day * DAY_MS >= et.LAST_MS:
        return None
    date = (dt.date(1970, 1, 1) + dt.timedelta(days=day)).isoformat()
    p = f"{root}/{sym}/{sym}-{date}.tk"
    return et.read_day_file(p, day) if os.path.exists(p) else None


def grid(t, p, d0, step, n):
    ends = d0 + (np.arange(n, dtype=np.int64) + 1) * step
    idx = np.searchsorted(t, ends, "left") - 1
    ok = idx >= 0
    price = np.where(ok, p[np.maximum(idx, 0)].astype(np.float64) / 1e8, np.nan)
    age = np.where(ok, ends - t[np.maximum(idx, 0)], 10**12)
    return price, age


@numba.njit(cache=True)
def episodes(dev, fresh):
    n = dev.shape[0]
    cnt = 0; d10 = 0; d60 = 0; dgt = 0; cens = 0
    i = 3600; quiet = 0
    while i < n:
        if not fresh[i]:
            quiet = 0; i += 1; continue
        if abs(dev[i]) >= 0.0010:
            if quiet >= 60:
                cnt += 1
                j = i; end = -1
                while j < n:
                    if fresh[j] and abs(dev[j]) < 0.0003:
                        end = j; break
                    j += 1
                if end < 0:
                    cens += 1; i = n; break
                dur = end - i
                if dur <= 10: d10 += 1
                elif dur <= 60: d60 += 1
                else: dgt += 1
                i = end; quiet = 0
            else:
                quiet = 0
        else:
            quiet += 1
        i += 1
    return cnt, d10, d60, dgt, cens


def baseline(gap, fresh):
    n = gap.shape[0]
    base = np.full(n, np.nan)
    for h in range(1, n // 3600):
        g = gap[(h - 1) * 3600:h * 3600][fresh[(h - 1) * 3600:h * 3600]]
        if len(g) >= 600:
            base[h * 3600:(h + 1) * 3600] = np.median(g)
    return base


def leadlag(tp, pp, ts, ps, d0, step, lags, n):
    a, _ = grid(tp, pp, d0, step, n)
    b, _ = grid(ts, ps, d0, step, n)
    ra = np.diff(np.log(a)); rb = np.diff(np.log(b))
    m = np.isfinite(ra) & np.isfinite(rb)
    res = {}
    for L in lags:                                   # L steps: corr(perp[t], spot[t + L]) ; L > 0 = spot later = perp leads
        if L >= 0:
            x, y, mm = ra[:len(ra) - L], rb[L:], m[:len(ra) - L] & m[L:]
        else:
            x, y, mm = ra[-L:], rb[:len(rb) + L], m[-L:] & m[:len(rb) + L]
        x, y = x[mm], y[mm]
        res[L * step] = float(np.corrcoef(x, y)[0, 1]) if len(x) > 100 and x.std() > 0 and y.std() > 0 else None
    return res


def main():
    out = sys.argv[1]
    days = [(dt.date.fromisoformat(a) - dt.date(1970, 1, 1)).days for a in sys.argv[2:]]
    syms = set(open(C539).read().replace(",", " ").split())
    mp = {}
    for line in open(MAP):
        a = line.rstrip("\n").split("\t")
        if len(a) >= 3 and a[0] in syms and a[1] != "-":
            mp[a[0]] = (a[1], a[2])
    res = dict(n_c539=len(syms), n_with_spot=len(mp), kinds={k: sum(1 for v in mp.values() if v[1] == k) for k in set(v[1] for v in mp.values())}, days={})
    for d in days:
        date = (dt.date(1970, 1, 1) + dt.timedelta(days=d)).isoformat()
        d0 = d * DAY_MS
        rows = []
        for fs, (ss, kind) in sorted(mp.items()):
            if kind == "alias":
                continue
            sc = read(SPOT, ss, d)
            pf = read(R26, fs, d) or read(R25, fs, d)
            if sc is None or pf is None:
                rows.append(dict(sym=fs, status="spot_missing" if sc is None else "perp_missing"))
                continue
            scale = 1000.0 if kind == "prefix" else 1.0
            pr, ap = grid(pf[0], pf[1], d0, 1000, 86400)
            sr, as_ = grid(sc[0], sc[1], d0, 1000, 86400)
            pr = pr / scale
            fresh = (ap <= 5000) & (as_ <= 5000) & np.isfinite(pr) & np.isfinite(sr)
            gap = np.log(pr) - np.log(sr)
            base = baseline(gap, fresh)
            dev = np.where(np.isfinite(base), gap - base, 0.0)
            fr = fresh & np.isfinite(base)
            c = episodes(dev, fr)
            rows.append(dict(sym=fs, status="ok", fresh=int(fresh.sum()), eval=int(fr.sum()), ep=c[0], d10=c[1], d60=c[2], dgt=c[3], cens=c[4], spot_rows=int(len(sc[0])), perp_rows=int(len(pf[0])),
                             absdev_p50_bps=float(np.percentile(np.abs(dev[fr]), 50) * 1e4) if fr.any() else None, absdev_p99_bps=float(np.percentile(np.abs(dev[fr]), 99) * 1e4) if fr.any() else None))
        ll = {}
        for fs in ("BTCUSDT", "ETHUSDT", "SOLUSDT", "ATOMUSDT"):
            ss = mp.get(fs, (None,))[0]
            sc = read(SPOT, ss, d) if ss else None
            pf = read(R26, fs, d) or read(R25, fs, d)
            if sc is None or pf is None:
                continue
            ll[fs] = dict(ms100=leadlag(pf[0], pf[1], sc[0], sc[1], d0, 100, range(-20, 21), 864000))
            if fs == "BTCUSDT":
                ll[fs]["ms10"] = leadlag(pf[0], pf[1], sc[0], sc[1], d0, 10, range(-50, 51), 8640000)
        res["days"][date] = dict(rows=rows, leadlag=ll)
        print(date, sum(1 for r in rows if r["status"] == "ok"), "ok of", len(rows), flush=True)
        json.dump(res, open(out, "w"))


if __name__ == "__main__":
    main()
