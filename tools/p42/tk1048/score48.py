#!/usr/bin/env python3
"""TK-1048 step R1: the per-coin monthly risk scores in plain market terms (protocol §3), known BEFORE each month (windows end strictly before 00:00 UTC of the 1st).

Columns per (month, coin): natr30h (hourly bars, plain mean TR / mean close, 30 d) · natr14d (daily Wilder ATR14 / last close) · natr5m (5-minute bars, 30 d) ·
big60 (p90 of the daily range, 60 d) · mad (1.4826 x median |r - median r| of 1-minute log returns, 30 d, in %) · mad0 (median |r|, check column) ·
zshare (share of zero-return minutes) · mad_fb (1 = zshare >= 0.5: the value is the 5-minute MAD / sqrt(5), frozen fallback G8) · age · valid-day counts.
Unscored = empty cell (new listing; the protocol's «+U» form keeps these coins).

MAD is the OPTIMIZED form (owner: «Мад только сразу делай оптимизированным»): one pass over each coin's bars (every day decoded once, `feat.Coin.day` caches it), the month's returns
concatenated, the median by `np.partition` (O(n) select, never a sort; two selects for the strict MAD). The rolling log-bucket median of TK-1050 (3.7-5.6 ms a coin-series) is the
engine / live form and is not needed for a monthly score. Reuses `tools/p42/tk1040/coinfeat.py` (pool, MCoin, months) and `tools/p42/tk1003/feat.py` (`Coin`): no second reader.
Hard guard: no day >= 2026-12-11 is ever read (PS-1384 / forward days).

  srv: /data/tk592/venv/bin/python -I score48.py <out.csv> [--mask] [--smoke] [--months 2025-08,2025-09] [--shard i/n]   (shard = coins syms[i::n]; the csv files are concatenated by `cat`, header of the first only)
  any: python score48.py --selftest      (synthetic arrays, no /data)
"""
import csv
import datetime as dt
import math
import sys
import time

import numpy as np

EPOCH = dt.date(1970, 1, 1)
DAY_LIMIT = (dt.date(2026, 12, 11) - EPOCH).days  # exclusive: days >= this are never read
S = 1e8


def eday(s):
    return (dt.date.fromisoformat(s) - EPOCH).days


def bars_natr(h, l, c, ex):
    """NATR % = 100 x mean(TR) / mean(close) over the existing bars; TR = max(H-L, |H-Cprev|, |L-Cprev|), Cprev = the previous existing bar's close (first bar: H-L)."""
    i = np.flatnonzero(ex)
    if len(i) < 2:
        return float("nan")
    hh, ll, cc = h[i], l[i], c[i]
    tr = hh - ll
    tr[1:] = np.maximum(tr[1:], np.maximum(np.abs(hh[1:] - cc[:-1]), np.abs(ll[1:] - cc[:-1])))
    return float(100.0 * tr.mean() / cc.mean())


def agg(h, l, c, ok, w):
    """minute arrays (valid mask ok) -> bars of w minutes: H, L, last valid close, exists (>= 1 valid minute)."""
    n = len(h) // w * w
    ok = ok[:n].reshape(-1, w)
    H = np.where(ok, h[:n].reshape(-1, w), -np.inf).max(1)
    L = np.where(ok, l[:n].reshape(-1, w), np.inf).min(1)
    ex = ok.any(1)
    last = w - 1 - np.argmax(ok[:, ::-1], axis=1)
    C = c[:n].reshape(-1, w)[np.arange(len(ex)), last]
    return np.where(ex, H, 0.0), np.where(ex, L, 0.0), np.where(ex, C, 0.0), ex


def atr14_wilder(h, l, c, ex):
    """Textbook daily ATR14 / last close, % : first ATR = mean of the first 14 TRs, then Wilder smoothing; needs >= 20 existing days."""
    i = np.flatnonzero(ex)
    if len(i) < 20:
        return float("nan")
    hh, ll, cc = h[i], l[i], c[i]
    tr = hh - ll
    tr[1:] = np.maximum(tr[1:], np.maximum(np.abs(hh[1:] - cc[:-1]), np.abs(ll[1:] - cc[:-1])))
    a = tr[:14].mean()
    for t in tr[14:]:
        a = (a * 13 + t) / 14
    return float(100.0 * a / cc[-1])


def sel(a, k):
    """k-th smallest (0-based) by a partial select, O(n); `a` is consumed (partitioned in place)."""
    a.partition(k)
    return a[k]


def mad_of(r):
    """strict MAD = 1.4826 x median |r - median r| (lower medians), and MAD0 = 1.4826 x median |r|, both in the unit of r."""
    n = len(r)
    k = (n - 1) // 2
    a0 = np.abs(r)
    m = sel(r.copy(), k)
    a1 = np.abs(r - m)
    return 1.4826 * sel(a1, k), 1.4826 * sel(a0, k)


def window_feats(day, d0):
    """features at 00:00 UTC of epoch day d0 from days < d0 only; `day(d)` -> int64 (5, 1440) o h l c q (1e8 scale), zeros = no bars."""
    f = dict.fromkeys(("natr30h", "natr14d", "natr5m", "big60", "mad", "mad0", "zshare", "mad_fb"), float("nan"))
    if d0 > DAY_LIMIT:
        raise RuntimeError("window ends at a day >= 2026-12-11: forward days are not read")
    # ---- 60-day daily range (BIG60): one decode per day, 1-minute days kept for the last 30
    rng = []
    X = []
    for d in range(d0 - 60, d0):
        if d >= DAY_LIMIT:
            raise RuntimeError("day >= 2026-12-11 requested")
        x = day(d)
        ok = (x[3] > 0) & (x[0] > 0)
        nv = int(ok.sum())
        if nv >= 1200:
            i = np.flatnonzero(ok)
            rng.append((x[1][ok].max() - x[2][ok].min()) / x[0][i[0]])
        if d >= d0 - 30:
            X.append(x[:4])
    f["nvd60"] = len(rng)
    if len(rng) >= 30:
        v = np.sort(np.array(rng))
        f["big60"] = float(100.0 * v[math.ceil(0.9 * len(v)) - 1])  # nearest rank, up
    # ---- the 30-day window on minute arrays
    Xc = np.concatenate(X, axis=1).astype(np.float64) / S
    o, h, l, c = Xc
    ok = (c > 0) & (o > 0)
    okd = ok.reshape(30, 1440)
    nvd = okd.sum(1)
    hb = agg(h, l, c, ok, 60)
    hours_d = hb[3].reshape(30, 24).sum(1)
    f["nvd30h"] = int((hours_d >= 20).sum())
    f["nvd30m"] = int((nvd >= 1200).sum())
    if f["nvd30h"] >= 14:
        f["natr30h"] = bars_natr(*hb[:3], hb[3])
        mb = agg(h, l, c, ok, 5)
        f["natr5m"] = bars_natr(*mb[:3], mb[3])
    db = agg(h, l, c, ok, 1440)
    f["natr14d"] = atr14_wilder(db[0], db[1], db[2], db[3] & (nvd >= 60))
    # ---- MAD of 1-minute log returns (pairs of consecutive minutes that both have a bar)
    if f["nvd30m"] >= 14:
        both = ok[1:] & ok[:-1]
        r = np.log(c[1:][both] / c[:-1][both])
        if len(r) >= 16000:
            f["zshare"] = float((r == 0).mean())
            m1, m0 = mad_of(r)
            f["mad"], f["mad0"], f["mad_fb"] = 100.0 * m1, 100.0 * m0, 0
            if f["zshare"] >= 0.5:  # G8 frozen fallback: 5-minute returns on the grid of 5-minute closes, scaled to the 1-minute unit by 1/sqrt(5)
                g = hb_close5(c, ok)
                if len(g) >= 3000:
                    m1, m0 = mad_of(g)
                    f["mad"], f["mad0"], f["mad_fb"] = 100.0 * m1 / math.sqrt(5), 100.0 * m0 / math.sqrt(5), 1
                else:
                    f["mad"] = f["mad0"] = float("nan")
    return f


def hb_close5(c, ok):
    """log returns between consecutive 5-minute grid closes (minute index % 5 == 4) when both closes exist."""
    n = len(c) // 5 * 5
    g = c[:n].reshape(-1, 5)[:, 4]
    gk = ok[:n].reshape(-1, 5)[:, 4]
    both = gk[1:] & gk[:-1]
    return np.log(g[1:][both] / g[:-1][both])


KEYS = ["month", "sym", "in_pool", "natr30h", "natr14d", "natr5m", "big60", "mad", "mad0", "zshare", "mad_fb", "age", "first", "nvd30h", "nvd30m", "nvd60"]


def selftest():
    rng = np.random.default_rng(1048)
    # MAD: partition select equals brute force
    for n in (1001, 1002, 43000):
        r = rng.standard_t(3, n) * 1e-3
        r[rng.random(n) < 0.3] = 0.0
        k = (n - 1) // 2
        s = np.sort(r)
        m = s[k]
        ref1 = 1.4826 * np.sort(np.abs(r - m))[k]
        ref0 = 1.4826 * np.sort(np.abs(r))[k]
        a, b = mad_of(r)
        assert abs(a - ref1) < 1e-15 and abs(b - ref0) < 1e-15, (n, a, ref1, b, ref0)
    # NATR on hourly bars: naive loop
    H = rng.random(50) + 1.0
    L = H - rng.random(50) * 0.5
    C = L + (H - L) * rng.random(50)
    ex = rng.random(50) < 0.9
    got = bars_natr(H, L, C, ex)
    idx = [i for i in range(50) if ex[i]]
    trs = []
    for j, i in enumerate(idx):
        t = H[i] - L[i]
        if j:
            p = C[idx[j - 1]]
            t = max(t, abs(H[i] - p), abs(L[i] - p))
        trs.append(t)
    assert abs(got - 100 * np.mean(trs) / np.mean(C[idx])) < 1e-12
    # synthetic coin-month: 60 days of a random walk, 2 % holes; time of the compute part
    nd = 120
    px = 100 * np.exp(np.cumsum(rng.standard_t(3, nd * 1440) * 5e-4))
    hole = rng.random(nd * 1440) < 0.02
    o = np.r_[px[0], px[:-1]]
    hi = np.maximum(o, px) * (1 + rng.random(nd * 1440) * 1e-3)
    lo = np.minimum(o, px) * (1 - rng.random(nd * 1440) * 1e-3)
    arr = np.stack([o, hi, lo, px, np.ones(nd * 1440)]) * S
    arr[:, hole] = 0
    arr = arr.astype(np.int64)
    day = lambda d: arr[:, (d - 100) * 1440:(d - 99) * 1440]
    f = window_feats(day, 160)
    assert all(not math.isnan(f[k]) for k in ("natr30h", "natr14d", "natr5m", "big60", "mad", "mad0")), f
    assert f["mad_fb"] == 0 and f["zshare"] < 0.01, f
    t = time.perf_counter()
    for _ in range(20):
        window_feats(day, 160)
    ms = (time.perf_counter() - t) / 20 * 1e3
    # fallback path: a coin with ~70 % zero-return minutes (price carried forward 70 % of the minutes)
    ch = rng.random(nd * 1440) < 0.3
    cl = px[np.maximum.accumulate(np.where(ch, np.arange(nd * 1440), 0))]
    o2 = np.r_[cl[0], cl[:-1]]
    z = (np.stack([o2, np.maximum(o2, cl), np.minimum(o2, cl), cl, np.ones(nd * 1440)]) * S).astype(np.int64)
    dayz = lambda d: z[:, (d - 100) * 1440:(d - 99) * 1440]
    fz = window_feats(dayz, 160)
    assert fz["mad_fb"] == 1 and fz["zshare"] > 0.6 and fz["mad"] > 0, fz
    print("selftest ok; compute part (no decode) %.2f ms a coin-month on this machine (synthetic, 90 days windows)" % ms, "| fallback case:", {k: fz[k] for k in ("zshare", "mad_fb")})
    # the forward guard
    try:
        window_feats(day, DAY_LIMIT + 1)
        raise SystemExit("guard failed")
    except RuntimeError:
        print("guard ok: a window ending after 2026-12-10 raises")


def main():
    sys.path.insert(1, "/data/tk1048/code")
    import coinfeat as CF  # noqa: E402  (tools/p42/tk1040/coinfeat.py, with feat.py / ev_tape.py beside)

    out = sys.argv[1]
    mask, smoke = "--mask" in sys.argv, "--smoke" in sys.argv
    months = CF.MONTHS
    if "--months" in sys.argv:
        months = sys.argv[sys.argv.index("--months") + 1].split(",")
    elif smoke:
        months = months[:2]
    pools = CF.pool_by_month()
    syms = sorted(set().union(*[pools[m] for m in months]))
    if smoke:
        syms = syms[:40]
    if "--shard" in sys.argv:
        i, n = map(int, sys.argv[sys.argv.index("--shard") + 1].split("/"))
        syms = syms[i::n]
    rows, t0 = [], time.perf_counter()
    for k, sym in enumerate(syms):
        co = CF.MCoin(sym)
        if not co.idx and not co.cn:
            continue
        for m in months:
            d0 = eday(f"{m}-01")
            co.mask = d0 if mask else None
            if mask:
                co.mem = {}
            f = window_feats(co.day, d0)
            f.update(month=m, sym=sym, in_pool=int(sym in pools[m]), age=d0 - co.first, first=co.first)
            rows.append(f)
        co.mem.clear()
        if (k + 1) % 50 == 0:
            print(f"{k + 1}/{len(syms)} coins, {time.perf_counter() - t0:.0f} s", file=sys.stderr, flush=True)
    with open(out, "w", newline="") as fh:
        w = csv.DictWriter(fh, KEYS)
        w.writeheader()
        for r in rows:
            w.writerow({k: (f"{r[k]:.8g}" if isinstance(r[k], float) else r.get(k, "")) for k in KEYS})
    print(f"wrote {out}: {len(rows)} coin-months, {len(syms)} coins, {len(months)} months, {time.perf_counter() - t0:.0f} s", file=sys.stderr)


if __name__ == "__main__":
    selftest() if "--selftest" in sys.argv else main()
