#!/usr/bin/env python3
"""H-362 scout (Fable 09.12): COUNT-ONLY feasibility of inefficiency candidates. No forward return, no outcome of any trade is computed
here — only how many events of each definition exist per month (docs/research/inefficiencies-2026-12-09.md).

  systemd-run --unit=tk-fab-h362-count --collect -p Nice=15 -p CPUQuota=100% -p MemoryMax=4G \
      /data/tk592/venv/bin/python /data/tk-fab-h362/count.py /data/bars/m42 /data/tk-fab-h362/count.json

Source: the merged minute bars `.m42` (o, h, l, c ×1e8, qv ×1e5 per minute + funding stamps), every coin of the store (delisted included).
Event definitions (all causal, fixed before the run):
  pdh / pdl     day high > previous day's high / day low < previous day's low (≤ 1 per coin, day, side)
  dN_up / dN_dn day high > max high of the previous N days (N = 3, 7, 30), no same event in the previous N days
  hc_up / hc_dn hourly CLOSE beyond the extreme of the previous 24 hourly bars, 24 h cooldown per side
  ap_up / ap_dn hourly bar first enters the 30 bps zone before the previous-24 h extreme that is ≥ 4 h old, 4 h cooldown per side
  rn            a round level (mantissa 1, 1.5, 2, 2.5, 3, 4, 5, 6, 7, 8, 9 × 10^k) inside the day's range and outside the previous 7 days' range
  burst         minute with range ≥ 100 bps and quote volume ≥ 10 × the previous day's median minute and ≥ 50 k$
  fund_ge_X     funding stamps with |rate| ≥ X bps (10 / 30 / 50 / 100 / 200), sign and interval (1 h / 4 h / 8 h) split
  cme           BTC / ETH weekends with |Sunday reopen − Friday close| ≥ 25 / 50 / 100 bps (CME hours, US DST aware)
Subsets: all coins; liquid = coin-months whose previous calendar month had a median daily quote volume ≥ 20 M$ (point-in-time); BTC.
"""
import collections
import datetime as dt
import glob
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bars42 as B  # noqa: E402

D = 1440
EPOCH = dt.date(1970, 1, 1)
MANT = np.array([1, 1.5, 2, 2.5, 3, 4, 5, 6, 7, 8, 9])


def ym(aday):
    d = EPOCH + dt.timedelta(days=int(aday))
    return f"{d.year}-{d.month:02d}"


def prev_ym(s):
    y, m = int(s[:4]), int(s[5:])
    return f"{y - 1}-12" if m == 1 else f"{y}-{m - 1:02d}"


def us_dst(d):
    """US daylight time: second Sunday of March … first Sunday of November."""
    def nth_sunday(y, mo, n):
        x = dt.date(y, mo, 1)
        x += dt.timedelta(days=(6 - x.weekday()) % 7)
        return x + dt.timedelta(days=7 * (n - 1))
    return nth_sunday(d.year, 3, 2) <= d < nth_sunday(d.year, 11, 1)


def rounds_between(lo, hi):
    """Round levels strictly inside (lo, hi)."""
    if not (lo > 0 and hi > lo):
        return []
    out = []
    k0, k1 = int(np.floor(np.log10(lo))) - 1, int(np.floor(np.log10(hi))) + 1
    for k in range(k0, k1 + 1):
        for m in MANT:
            r = m * 10.0 ** k
            if lo < r < hi:
                out.append(r)
    return out


def coin(path, acc, meta):
    sym = os.path.basename(path)[:-4]
    b, days, fund = B.read_store(path)
    if not days:
        return
    d0, d1 = days[0][0], days[-1][0]
    nd = d1 - d0 + 1
    hh = np.full(nd * 24, np.nan)
    hl = np.full(nd * 24, np.nan)
    hc = np.full(nd * 24, np.nan)
    ho = np.full(nd * 24, np.nan)
    dh = np.full(nd, np.nan)
    dl = np.full(nd, np.nan)
    dq = np.full(nd, np.nan)
    medq = np.full(nd, np.nan)
    burst = collections.Counter()
    prev_med = np.nan
    prev_day = None
    for d, off, ln in days:
        o, h, l, c, q = B.decode_day(b[off:off + ln]).astype(np.float64)
        ok = h > 0
        if not ok.any():
            continue
        i = d - d0
        H = np.where(ok, h, -np.inf).reshape(24, 60)
        L = np.where(ok, l, np.inf).reshape(24, 60)
        okh = ok.reshape(24, 60)
        anyh = okh.any(1)
        hh[i * 24:(i + 1) * 24] = np.where(anyh, H.max(1), np.nan)
        hl[i * 24:(i + 1) * 24] = np.where(anyh, L.min(1), np.nan)
        C = c.reshape(24, 60)
        O = o.reshape(24, 60)
        last = 59 - np.argmax(okh[:, ::-1], axis=1)
        first = np.argmax(okh, axis=1)
        hc[i * 24:(i + 1) * 24] = np.where(anyh, C[np.arange(24), last], np.nan)
        ho[i * 24:(i + 1) * 24] = np.where(anyh, O[np.arange(24), first], np.nan)
        dh[i], dl[i] = h[ok].max(), l[ok].min()
        usd = q / 1e5
        dq[i] = usd.sum()
        medq[i] = np.median(usd[ok])
        if prev_day == d - 1 and prev_med > 0:
            bm = ok & ((h - l) / np.where(ok, l, 1) >= 0.01) & (usd >= 10 * prev_med) & (usd >= 50_000)
            if bm.any():
                burst[ym(d)] += int(bm.sum())
                acc["burst_days"][ym(d)] += 1
        prev_med, prev_day = medq[i], d
    have = ~np.isnan(dh)
    # liquid coin-months (point-in-time: previous month's median daily $ volume)
    by_m = collections.defaultdict(list)
    for i in np.nonzero(have)[0]:
        by_m[ym(d0 + i)].append(dq[i])
    med_m = {m: float(np.median(v)) for m, v in by_m.items()}
    liquid = {m for m in by_m if med_m.get(prev_ym(m), 0) >= 20e6}
    for m in by_m:
        acc["coin_months"][m] += 1
        if m in liquid:
            acc["coin_months_liquid"][m] += 1
        if med_m.get(prev_ym(m), 0) >= 100e6:
            acc["coin_months_100m"][m] += 1
    subs = lambda m: ["all"] + (["liquid"] if m in liquid else []) + (["btc"] if sym == "BTCUSDT" else [])  # noqa: E731

    def add(name, m, n=1):
        for s in subs(m):
            acc[f"{name}|{s}"][m] += n

    for m, n in burst.items():
        add("burst", m, n)
    # daily-level breaks
    last_ev = {}
    for i in range(1, nd):
        if not have[i]:
            continue
        m = ym(d0 + i)
        if have[i - 1]:
            if dh[i] > dh[i - 1]:
                add("pdh", m)
            if dl[i] < dl[i - 1]:
                add("pdl", m)
        for N in (3, 7, 30):
            if i < N or not have[i - N:i].all():
                continue
            if dh[i] > dh[i - N:i].max() and i - last_ev.get((N, 1), -10**9) >= N:
                add(f"d{N}_up", m)
                last_ev[(N, 1)] = i
            if dl[i] < dl[i - N:i].min() and i - last_ev.get((N, -1), -10**9) >= N:
                add(f"d{N}_dn", m)
                last_ev[(N, -1)] = i
        if i >= 7 and have[i - 7:i].all():
            lo7, hi7 = dl[i - 7:i].min(), dh[i - 7:i].max()
            n = sum(1 for r in rounds_between(dl[i] / 1e8, dh[i] / 1e8) if not (lo7 / 1e8 <= r <= hi7 / 1e8))
            if n:
                add("rn", m, n)
    # hourly-level events
    import pandas as pd
    sh, sl = pd.Series(hh), pd.Series(hl)
    p_hi = sh.rolling(24, min_periods=22).max().shift(1).to_numpy()
    p_lo = sl.rolling(24, min_periods=22).min().shift(1).to_numpy()
    age_hi = sh.rolling(24, min_periods=22).apply(lambda x: 24 - np.nanargmax(x), raw=True).shift(1).to_numpy()
    age_lo = sl.rolling(24, min_periods=22).apply(lambda x: 24 - np.nanargmin(x), raw=True).shift(1).to_numpy()
    cool = {"hc1": -10**9, "hc-1": -10**9, "ap1": -10**9, "ap-1": -10**9}
    n_h = len(hh)
    up_c = np.nonzero(hc > p_hi)[0]
    dn_c = np.nonzero(hc < p_lo)[0]
    for idx, key, name in ((up_c, "hc1", "hc_up"), (dn_c, "hc-1", "hc_dn")):
        for t in idx:
            if t - cool[key] >= 24:
                add(name, ym(d0 + t // 24))
                cool[key] = t
    zone_up = (hh >= p_hi * (1 - 0.003)) & (age_hi >= 4)
    zone_dn = (hl <= p_lo * (1 + 0.003)) & (age_lo >= 4)
    for z, key, name in ((zone_up, "ap1", "ap_up"), (zone_dn, "ap-1", "ap_dn")):
        for t in np.nonzero(z)[0]:
            if t - cool[key] >= 4:
                add(name, ym(d0 + t // 24))
                cool[key] = t
    # funding stamps
    prev = None
    for mi, rate, _mark in fund:
        m = ym(mi // D)
        bps = abs(rate) / 1e4
        gap = (mi - prev) if prev is not None else None
        prev = mi
        iv = "na" if gap is None else ("1h" if gap <= 70 else ("4h" if gap <= 250 else "8h"))
        add("fund_stamps", m)
        for x in (10, 30, 50, 100, 200):
            if bps >= x:
                add(f"fund_ge_{x}", m)
                add(f"fund_ge_{x}_{'neg' if rate < 0 else 'pos'}", m)
                add(f"fund_ge_{x}_{iv}", m)
                acc[f"fund_coins_ge_{x}"][m].add(sym)
    # CME weekend gaps (BTC / ETH)
    if sym in ("BTCUSDT", "ETHUSDT"):
        for i in range(nd - 2):
            day = EPOCH + dt.timedelta(days=d0 + i)
            if day.weekday() != 4:
                continue
            hcl = 21 if us_dst(day) else 22
            a, z = i * 24 + hcl, (i + 2) * 24 + hcl + 1
            if z >= n_h or np.isnan(ho[a]) or np.isnan(ho[z]):
                continue
            g = abs(ho[z] / ho[a] - 1) * 1e4
            m = ym(d0 + i)
            acc[f"cme_weekends|{sym}"][m] += 1
            for x in (25, 50, 100):
                if g >= x:
                    acc[f"cme_ge_{x}|{sym}"][m] += 1
    meta[sym] = dict(first=str(EPOCH + dt.timedelta(days=d0)), last=str(EPOCH + dt.timedelta(days=d1)), days=int(have.sum()),
                     fund=len(fund), med_usd=float(np.nanmedian(dq)))


def main(src, out):
    acc = collections.defaultdict(collections.Counter)
    for x in (10, 30, 50, 100, 200):
        acc[f"fund_coins_ge_{x}"] = collections.defaultdict(set)
    meta = {}
    files = sorted(glob.glob(f"{src}/*.m42"))
    for k, f in enumerate(files):
        try:
            coin(f, acc, meta)
        except Exception as e:  # noqa: BLE001
            print("FAIL", f, repr(e), flush=True)
        if k % 25 == 0:
            print(k, len(files), flush=True)
    res = {}
    for name, v in acc.items():
        res[name] = {m: (len(n) if isinstance(n, set) else int(n)) for m, n in sorted(v.items())}
    json.dump(dict(counts=res, meta=meta), open(out, "w"), indent=0, sort_keys=True)
    print("DONE", len(meta), flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
