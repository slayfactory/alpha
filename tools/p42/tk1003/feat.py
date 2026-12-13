#!/usr/bin/env python3
"""TK-1003 step 0: every stored engine row of the two base cells with the coin-kind features known BEFORE the entry.

  ssh srv 'systemd-run --unit=tk1003-feat --collect --wait --pipe -p MemoryMax=8G -p CPUQuota=200% -p Nice=15 /data/tk592/venv/bin/python -I - ' < tools/p42/tk1003/feat.py > kb/task/TK-1003/data/rows.csv

Cells: K0N + e = x_e25_cn from /data/tk1000/p/run (entry days to 10.12.2026); K5N + e = k5n_e25 from /data/tk999/p/run (the stored `fwd`, to 08.12.2026,
`forced` rows after 24.11 dropped as ev_tape does). ALL rows of a cell are written (fc = 1 → the first-come one-position set the owner's tables use).
Reads only the stored 1-minute bars (`/data/bars/m42`, the TK-1000 window cache) and the stored engine rows; no engine run, no download.

Features (all computed from data strictly before the entry minute):
  liq30   median over the 30 UTC days before the entry day of the day's quote volume, USDT (days with >= 60 minute bars; >= 10 such days, else empty)
  vol30   median over the same days of (high - low) / open, %
  age     entry day - first day of the coin in the minute store (the store starts 12.12.2024: age_floor = 1 means the coin was already there, age is a lower bound)
  pre1 / pre4 / pre24   coin move before the entry over 1 h / 4 h / 24 h, % (entry price against the last close that long before)
  rng24 / pos24         24 h range (high - low) / low %, and the entry price's place inside it, %
  fund_bps  the last funding rate on the coin at or before the entry minute, bps per interval (rate_e8 / 1e4)
  beta30    slope of the coin's hourly returns on BTC's hourly returns over the 30 days before the entry day (>= 100 paired hours, else empty)
"""
import bisect
import csv
import datetime as dt
import math
import os
import sys

import numpy as np

sys.path.insert(1, "/data/tk985/code-s1b-a3")
sys.path.insert(1, "/data/tk1001/code")
import bars42  # noqa: E402
import ev_tape as T  # noqa: E402

STORE, CACHE = "/data/bars/m42", "/data/tk1000/w/n2/cache"
EPOCH = dt.date(1970, 1, 1)
CACHE_T0 = (dt.date(2026, 11, 5) - EPOCH).days
D0, D1 = "2025-08-01", "2026-12-10"
CELLS = (("K0N", "/data/tk1000/p/run", "x_e25_cn", "2026-12-10"), ("K5N", "/data/tk999/p/run", "k5n_e25", "2026-12-08"))


class Coin:
    def __init__(self, sym):
        self.idx, self.b, self.fund = {}, None, []
        p = f"{STORE}/{sym}.m42"
        if os.path.exists(p):
            self.b, ds, fu = bars42.read_store(p)
            self.idx = {d: (off, ln) for d, off, ln in ds}
            self.fund = [(m, r) for m, r, _ in fu]
        self.cn, self.cm = 0, None
        pc = f"{CACHE}/{sym}.b42"
        if os.path.exists(pc):
            self.cn, self.cm, fu = bars42.load_full(pc)
            self.fund += [(CACHE_T0 * 1440 + m, r) for m, r, _ in fu]
        self.fund = sorted(dict(self.fund).items())
        self.fm = [m for m, _ in self.fund]
        self.first = min(self.idx) if self.idx else CACHE_T0
        self.mem, self.sm = {}, {}

    def day(self, d):
        if d in self.mem:
            return self.mem[d]
        out = None
        k = d - CACHE_T0
        if self.cm is not None and 0 <= k and (k + 1) * 1440 <= self.cn:
            dd = self.cm[:, k * 1440:(k + 1) * 1440]
            if (dd[3] > 0).sum() >= 1:
                out = dd
        if out is None and d in self.idx:
            off, ln = self.idx[d]
            out = bars42.decode_day(self.b[off:off + ln])
        if out is None:
            out = np.zeros((5, 1440), np.int64)
        self.mem[d] = out
        return out

    def span(self, m0, m1):
        d0, d1 = m0 // 1440, m1 // 1440
        a = np.concatenate([self.day(d)[:4] for d in range(d0, d1 + 1)], axis=1) / 1e8
        return a[:, m0 - d0 * 1440:m1 - d0 * 1440 + 1]

    def dsum(self, d):
        """(quote volume USDT, open, high, low, nv, hourly closes (24, NaN = no bar)) of one UTC day, None if the coin has < 60 minute bars."""
        if d in self.sm:
            return self.sm[d]
        x = self.day(d)
        ok = (x[3] > 0) & (x[0] > 0)
        nv = int(ok.sum())
        if nv < 60:
            r = None
        else:
            i = np.flatnonzero(ok)
            hc = x[3][59::60] / 1e8
            hc = np.where(x[3][59::60] > 0, hc, np.nan)
            r = (float(x[4][ok].sum()) / 1e5, x[0][i[0]] / 1e8, x[1][ok].max() / 1e8, x[2][ok].min() / 1e8, nv, hc)
        self.sm[d] = r
        self.mem.pop(d, None)
        return r

    def fund_at(self, m):
        k = bisect.bisect_right(self.fm, m) - 1
        return self.fund[k][1] / 1e4 if k >= 0 else float("nan")


def last_close(c, i, back=30):
    for j in range(i, max(i - back, -1), -1):
        if c[j] > 0:
            return float(c[j])
    return float("nan")


def med(v):
    return float(np.median(v)) if len(v) else float("nan")


def feats(co, btc, ent_ms, ent_px):
    m = ent_ms // 60000
    d = m // 1440
    o = {}
    S = [co.dsum(x) for x in range(d - 30, d)]
    S = [s for s in S if s]
    o["liq30"] = med([s[0] for s in S]) if len(S) >= 10 else float("nan")
    o["vol30"] = med([(s[2] - s[3]) / s[1] * 100 for s in S]) if len(S) >= 10 else float("nan")
    a = co.span(m - 1440 - 30, m + 1)
    c, h, l = a[3], a[1], a[2]
    px = ent_px / 1e8
    i = 1470
    for k, name in ((60, "pre1"), (240, "pre4"), (1440, "pre24")):
        v = last_close(c, i - k)
        o[name] = (px / v - 1) * 100 if v == v else float("nan")
    hh, ll = h[i - 1440:i], l[i - 1440:i]
    ok = (hh > 0) & (ll > 0)
    if ok.sum() >= 720:
        hi, lo = hh[ok].max(), ll[ok].min()
        o["pos24"] = (px - lo) / (hi - lo) * 100 if hi > lo else float("nan")
        o["rng24"] = (hi - lo) / lo * 100
    else:
        o["pos24"] = o["rng24"] = float("nan")
    o["age"] = d - co.first
    o["age_floor"] = int(bool(co.idx) and co.first == STORE0)
    o["fund_bps"] = co.fund_at(m)
    # beta on BTC, hourly closes of the 30 days before the entry day
    xc, xb = [], []
    for x in range(d - 30, d):
        s, sb = co.dsum(x), btc.dsum(x)
        xc.append(s[5] if s else np.full(24, np.nan))
        xb.append(sb[5] if sb else np.full(24, np.nan))
    xc, xb = np.concatenate(xc), np.concatenate(xb)
    with np.errstate(invalid="ignore", divide="ignore"):
        rc, rb = xc[1:] / xc[:-1] - 1, xb[1:] / xb[:-1] - 1
    g = np.isfinite(rc) & np.isfinite(rb)
    if g.sum() >= 100 and rb[g].var() > 0:
        o["beta30"] = float(np.cov(rc[g], rb[g])[0, 1] / rb[g].var(ddof=1))
    else:
        o["beta30"] = float("nan")
    return o


FIELDS = ["cell", "w", "sym", "sig", "ent", "ext", "day", "kind", "cl", "pnl", "pct", "fc", "hold_min", "liq30", "vol30", "age", "age_floor", "pre1", "pre4", "pre24", "rng24", "pos24", "fund_bps", "beta30"]
STORE0 = 0


def main():
    global STORE0
    STORE0 = min(d for d, _, _ in bars42.read_store(f"{STORE}/BTCUSDT.m42")[1])
    w = csv.writer(sys.stdout)
    w.writerow(FIELDS)
    coins = {}
    btc = Coin("BTCUSDT")
    coins["BTCUSDT"] = btc
    for cell, root, name, last in CELLS:
        T.WINDOWS["fwd"] = ("2026-11-05", "2026-11-25", last)
        T.FWD_FORCED_AFTER = "2026-11-24"
        rows = [r for r in T.load_cell(root, name) if D0 <= r["day"] <= last]
        print(f"# {cell} {name}: {len(rows)} rows, {sum(r['fc'] for r in rows)} first-come", file=sys.stderr)
        for r in rows:
            s = r["sym"]
            if s not in coins:
                coins[s] = Coin(s)
            f = feats(coins[s], btc, r["ent"], r["ent_px"])
            w.writerow([cell, r["w"], s, r["sig"], r["ent"], r["ext"], r["day"], r["kind"], r["cl"], f"{r['pnl']:.6f}", f"{r['pnl'] / 25.0:.6f}", r["fc"], f"{(r['ext'] - r['ent']) / 60000.0:.3f}"]
                      + [("" if (isinstance(f[k], float) and not math.isfinite(f[k])) else (f"{f[k]:.6g}" if isinstance(f[k], float) else f[k])) for k in ("liq30", "vol30", "age", "age_floor", "pre1", "pre4", "pre24", "rng24", "pos24", "fund_bps", "beta30")])
    print(f"# coins read: {len(coins)}", file=sys.stderr)


if __name__ == "__main__":
    main()
