#!/usr/bin/env python3
"""TK-905 (H14): premium to the index (Binance `premiumIndexKlines` 1m) and the last funding rate at the signal of every P-42 trade.

  python3 prem.py need <out tasks> <keys.csv>…           keys = sym,sig_ms[,…] with sig_ms ABSOLUTE (TK-903 union csv, or ftab keys made absolute)
  python3 prem.py feat <out.csv> <data dir> <keys.csv>…  → sym,sig_ms,entry_ms,p0,p0_age_s,p15,p60,f8,fr,f_int_h,f_age_h (p* and f8 in bp)

Causal: a premium minute is used only if it closed before the signal (open_time + 60 s ≤ sig); p0 = the close of the last closed minute (≤ 5 min old, else NaN),
p15 / p60 = the mean close of the 15 / 60 minutes ending at that minute (≥ 10 / ≥ 40 present, else NaN). Funding = the last settled rate (funding time ≤ sig,
not older than 2 intervals, else NaN), f8 = rate × 8 / interval h (bp per 8 h). Funding rows: the monthly `fundingRate` zips (2025-12 … 2026-11, interval column)
+ `/data/klines/binance/<SYM>/funding.csv` (from 01.09, interval = the gap to the previous row); one row per funding minute.
"""
import csv
import datetime as dt
import io
import math
import os
import sys
import zipfile

MIN = 60_000
MONTHS = [f"2025-12"] + [f"2026-{m:02d}" for m in range(1, 12)]
KL = "/data/klines/binance"


def day(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%Y-%m-%d")


def keys(paths):
    out = {}
    for p in paths:
        for r in csv.DictReader(open(p, newline="")):
            out[(r["sym"], int(r["sig_ms"]))] = int(r.get("entry_ms") or r["sig_ms"])
    return out


def need(out, paths):
    k = keys(paths)
    prem, fund = set(), set()
    for sym, sig in k:
        for t in (sig - 61 * MIN, sig):
            prem.add((sym, day(t)))
        for m in MONTHS:
            fund.add((sym, m))
    with open(out, "w") as f:
        for s, d in sorted(prem):
            f.write(f"{s} premium {d}\n")
        for s, m in sorted(fund):
            f.write(f"{s} fundingRate {m}\n")
    print(f"{len(k)} keys → {len(prem)} premium coin-days, {len(fund)} funding coin-months → {out}")


def rows_zip(path):
    with zipfile.ZipFile(path) as z:
        txt = z.read(z.namelist()[0]).decode()
    return [line.split(",") for line in txt.splitlines() if line and line[0].isdigit()]


class Prem:
    def __init__(self, root):
        self.root, self.cache = root, {}

    def minutes(self, sym, d):
        k = (sym, d)
        if k not in self.cache:
            p = f"{self.root}/{sym}/{sym}-1m-{d}.zip"
            self.cache[k] = {int(r[0]) // MIN: float(r[4]) for r in rows_zip(p)} if os.path.exists(p) else None
        return self.cache[k]

    def bar(self, sym, m):
        d = self.minutes(sym, day(m * MIN))
        return None if d is None else d.get(m)

    def at(self, sym, sig):
        m0 = (sig - MIN) // MIN  # last minute with open + 60 s ≤ sig
        p0 = age = float("nan")
        for k in range(6):
            v = self.bar(sym, m0 - k)
            if v is not None:
                p0, age = v * 1e4, (sig - (m0 - k + 1) * MIN) / 1000
                break

        def mean(n, need_):
            xs = [self.bar(sym, m0 - k) for k in range(n)]
            xs = [x for x in xs if x is not None]
            return sum(xs) / len(xs) * 1e4 if len(xs) >= need_ else float("nan")
        return p0, age, mean(15, 10), mean(60, 40)


class Fund:
    def __init__(self, root):
        self.root, self.cache = root, {}

    def rows(self, sym):
        if sym in self.cache:
            return self.cache[sym]
        by = {}
        for m in MONTHS:
            p = f"{self.root}/funding/{sym}/{sym}-fundingRate-{m}.zip"
            if os.path.exists(p):
                for r in rows_zip(p):
                    by[int(r[0]) // MIN] = (float(r[2]), float(r[1]))
        p = f"{KL}/{sym}/funding.csv"
        if os.path.exists(p):
            kl = sorted((int(r["funding_time"]) // MIN, float(r["funding_rate"])) for r in csv.DictReader(open(p)))
            z0 = max(by, default=None)
            for i, (m, rate) in enumerate(kl):
                if m in by:
                    continue
                prev = kl[i - 1][0] if i else (z0 if z0 is not None and z0 < m else None)
                by[m] = (rate, round((m - prev) / 60) if prev is not None else float("nan"))
        self.cache[sym] = sorted((m, r, h) for m, (r, h) in by.items())
        return self.cache[sym]

    def at(self, sym, sig):
        rs = self.rows(sym)
        lo, hi = 0, len(rs)
        while lo < hi:
            mid = (lo + hi) // 2
            if rs[mid][0] * MIN <= sig:
                lo = mid + 1
            else:
                hi = mid
        if lo == 0:
            return (float("nan"),) * 4
        m, r, h = rs[lo - 1]
        age = (sig - m * MIN) / 3_600_000
        if not h == h or h <= 0 or age > 2 * h:
            return (float("nan"), r * 1e4, h, age)
        return r * 8 / h * 1e4, r * 1e4, h, age


def feat(out, root, paths):
    k = keys(paths)
    P, F = Prem(root), Fund(root)
    n_p = n_f = 0
    with open(out, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "sig_ms", "entry_ms", "p0", "p0_age_s", "p15", "p60", "f8", "fr", "f_int_h", "f_age_h"])
        for (sym, sig), ent in sorted(k.items(), key=lambda x: x[0][1]):
            p = P.at(sym, sig)
            fu = F.at(sym, sig)
            n_p += p[0] == p[0]
            n_f += fu[0] == fu[0]
            w.writerow([sym, sig, ent] + [("" if not x == x else f"{x:.6g}") for x in p + fu])
    print(f"{len(k)} keys: p0 defined {n_p}, f8 defined {n_f} → {out}")


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "need":
        need(sys.argv[2], sys.argv[3:])
    elif cmd == "feat":
        feat(sys.argv[2], sys.argv[3], sys.argv[4:])
    else:
        sys.exit(__doc__)
