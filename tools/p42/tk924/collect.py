#!/usr/bin/env python3
"""TK-924: far take (H10) — why far hits collapsed in Nov–Dec 2026. Collect step (descriptive, no rule).

  python3 collect.py <repo tools/p42 dir> <tk918 run root> <out dir> [procs]

1. trades: bases c0 / cn / c5n and the H10 cell (f50s25t24) of the TK-918 run, matched per trade (windows as tools/p42/tk918/stats.py).
2. bars: one pass over the Binance minute store /data/bars/m42 (all contracts), per coin:
   - per trade of the coin: NATR60 at the signal (engine definition: mean 1-min true range / close over the last 60 minutes,
     ≥ 30 minutes with data), МПП24 / МПУ24 from the entry price (max fall / rise within 24 h after the entry minute),
     first touch of 10 NATR down vs +2,5 % up within 24 h (tie in one minute = stop);
   - per coin-day: open, high, low, close, quote volume, median NATR60, hourly closes (for RV);
   - per coin-month: far-move supply from every hour start t with a valid NATR60: fall ≥ 10 NATR within 24 h, the same before +2,5 %,
     rise ≥ 10 NATR within 24 h; МПП24 NATR buckets of those hours.
Output: <out>/trades.pkl, <out>/coins/<sym>.pkl.
"""
import csv
import datetime as dt
import os
import pickle
import sys
from multiprocessing import Pool

import numpy as np

TOOLS, RUN, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
PROCS = int(sys.argv[4]) if len(sys.argv) > 4 else 4
sys.path.insert(0, TOOLS)
sys.path.insert(0, os.path.join(TOOLS, "tk918"))
import bars42 as B  # noqa: E402
from stats import W25, W26, FWD, FWD_D, K, ms, dstr  # noqa: E402

STORE = "/data/bars/m42"
FWDC = "/data/p42-tk803/w-2026-12-05/n2/cache"
FWD_T0 = (dt.date(2026, 11, 5) - dt.date(1970, 1, 1)).days
NMIN = 0.004  # natr_min of the bases (0,4 %)
D = 1440
D0 = (dt.date(2024, 12, 20) - dt.date(1970, 1, 1)).days  # warm-up before 2025-01-01
DREP = (dt.date(2025, 1, 1) - dt.date(1970, 1, 1)).days
BASES = ("c0", "cn", "c5n")
CELL = "f50s25t24"
X, STOP = 10.0, 0.025
EDGES = (2, 4, 6, 8, 10, 15)


def bucket(v):
    for i, e in enumerate(EDGES):
        if v < e:
            return i
    return len(EDGES)


def load(cell):
    out = {}
    for y, wins in (("2025", W25), ("2026", W26 + [FWD])):
        for w, t0, lo, hi in wins:
            d = f"{RUN}/fwd/{cell}" if w == "fwd" else f"{RUN}/hist/{w}/{cell}"
            b = ms(t0)
            for r in csv.DictReader(open(f"{d}/short-trades.csv")):
                ent = b + int(r["entry_ms"])
                day = dstr(ent)
                if not lo <= day <= hi:
                    continue
                if w == "fwd" and day > FWD_D and r["kind"] == "forced":
                    continue
                out[(w, r["sym"], int(r["sig_ms"]))] = dict(year=y, w=w, sym=r["sym"], sig=b + int(r["sig_ms"]), ent=ent, ext=b + int(r["exit_ms"]),
                                                            kind=r["kind"], takes=int(r["takes"]), usd=float(r["net"]) * K, px=int(r["entry_px_e8"]))
    return out


def trades():
    rows = []
    for base in BASES:
        b, c = load(base), load(base + CELL)
        for k in sorted(set(b) | set(c)):
            xb, xc = b.get(k), c.get(k)
            x = xb or xc
            rows.append(dict(base=base, year=x["year"], w=k[0], sym=k[1], sig=x["sig"], ent=x["ent"], px=x["px"],
                             bk=xb["kind"] if xb else None, bu=xb["usd"] if xb else 0.0, ck=xc["kind"] if xc else None, cu=xc["usd"] if xc else 0.0,
                             hit=bool(xb and xc and xc["takes"] > xb["takes"]), ns=bool(xb and xc and xc["kind"] == "stop" and xb["kind"] != "stop"),
                             inb=xb is not None, inc=xc is not None))
    pickle.dump(rows, open(f"{OUT}/trades.pkl", "wb"))
    return rows


def coin(args):
    sym, trs = args
    b, days, _ = B.read_store(f"{STORE}/{sym}.m42")
    days = [(d, off, ln) for d, off, ln in days if d >= D0]
    if not days:
        return sym, None
    dmin, dmax = days[0][0], days[-1][0]
    ext = None
    fp = f"{FWDC}/{sym}.b42"
    if os.path.exists(fp):  # forward cache (aggTrades → minutes, T0 2026-11-05 … D) extends the store past its last day
        nn_, m_, _ = B.load_full(fp)
        ext = m_.astype(np.float64)
        dmax = max(dmax, FWD_T0 + nn_ // D - 1)
    n = (dmax - dmin + 1) * D
    o, h, l, c, q = (np.zeros(n) for _ in range(5))
    for d, off, ln in days:
        x = B.decode_day(b[off:off + ln]).astype(np.float64)
        s = (d - dmin) * D
        o[s:s + D], h[s:s + D], l[s:s + D], c[s:s + D], q[s:s + D] = x
    neq = 0
    if ext is not None:
        last = days[-1][0]
        for k in range(ext.shape[1] // D):
            d = FWD_T0 + k
            if d < dmin:
                continue
            s = (d - dmin) * D
            x = ext[:, k * D:(k + 1) * D]
            if d <= last:
                if (x[0] != 0).any() and o[s:s + D].any():
                    neq += int(not np.array_equal(x[:4], np.stack([o[s:s + D], h[s:s + D], l[s:s + D], c[s:s + D]])))
                continue
            o[s:s + D], h[s:s + D], l[s:s + D], c[s:s + D], q[s:s + D] = x
    ok = o != 0
    # true range as src/breakout/data.rs tr_prefix: prev close = last known close
    prevc = np.where(ok, c, np.nan)
    idx = np.where(ok, np.arange(n), 0)
    np.maximum.accumulate(idx, out=idx)
    lastc = prevc[idx]
    pc = np.concatenate([[np.nan], lastc[:-1]])
    tr = np.where(ok, h - l, 0.0)
    m = ok & np.isfinite(pc) & (pc != 0)
    tr[m] = np.maximum.reduce([tr[m], np.abs(h[m] - pc[m]), np.abs(l[m] - pc[m])])
    trp = np.concatenate([[0.0], np.cumsum(tr)])
    cnt = np.concatenate([[0], np.cumsum(ok)])
    natr = np.full(n, np.nan)
    t = np.arange(59, n)
    kk = cnt[t + 1] - cnt[t - 59]
    v = ok[t] & (kk * 2 >= 60)
    natr[t[v]] = (trp[t[v] + 1] - trp[t[v] - 59]) / (kk[v] * c[t[v]])
    hh = np.where(ok, h, -np.inf)
    ll = np.where(ok, l, np.inf)
    t0abs = dmin * D  # absolute minute of index 0

    def fwd(i, px, nat):
        """from minute index i (exclusive) over 24 h: МПП, МПУ, first touch."""
        hs, ls = hh[i + 1:i + 1 + D], ll[i + 1:i + 1 + D]
        if not np.isfinite(ls).any():
            return None
        mpp = (px - ls[np.isfinite(ls)].min()) / px
        mpu = (hs[np.isfinite(hs)].max() - px) / px
        tk = np.nonzero(ls <= px * (1 - X * nat))[0]
        sp = np.nonzero(hs >= px * (1 + STOP))[0]
        a = tk[0] if len(tk) else 10 ** 9
        s_ = sp[0] if len(sp) else 10 ** 9
        res = "take" if a < s_ else "stop" if s_ < 10 ** 9 else "time"
        return mpp, mpu, res, int(np.isfinite(ls).sum())

    tout = []
    for r in trs:
        sm = r["sig"] // 60000 - t0abs
        em = r["ent"] // 60000 - t0abs
        if not (0 <= sm < n and 0 <= em < n):
            tout.append(None)
            continue
        nat = natr[sm] if np.isfinite(natr[sm]) else natr[sm - 1] if sm > 0 else np.nan
        px = float(r["px"])  # entry_px_e8, same scale as the bars
        f = fwd(em, px, nat) if np.isfinite(nat) and nat > 0 else None
        tout.append(dict(natr=nat, f=f))
    # coin-day
    cd = {}
    for d in range(max(dmin, DREP), dmax + 1):
        s = (d - dmin) * D
        okd = ok[s:s + D]
        if okd.sum() < 720:
            continue
        nz = np.nonzero(okd)[0]
        hcl = []
        for hr in range(24):
            seg = np.nonzero(okd[hr * 60:(hr + 1) * 60])[0]
            hcl.append(c[s + hr * 60 + seg[-1]] if len(seg) else np.nan)
        nd = natr[s:s + D][okd]
        cd[d] = (o[s + nz[0]], h[s:s + D][okd].max(), l[s:s + D][okd].min(), c[s + nz[-1]], q[s:s + D].sum() / 1e5,
                 float(np.nanmedian(nd)) if np.isfinite(nd).any() else np.nan, np.array(hcl))
    # far-move supply per month (hour starts)
    sup = {}
    hs_ = np.arange(max(0, (DREP - dmin) * D), n - D, 60)
    hs_ = hs_[ok[hs_] & np.isfinite(natr[hs_]) & (natr[hs_] > 0)]
    if len(hs_):
        W = np.lib.stride_tricks.sliding_window_view
        Lw = W(ll[1:], D)[hs_]
        Hw = W(hh[1:], D)[hs_]
        cc, nn = c[hs_], natr[hs_]
        lmin = np.min(Lw, axis=1)
        hmax = np.max(Hw, axis=1)
        mpp = (cc - lmin) / cc / nn
        dn = lmin <= cc * (1 - X * nn)
        up = hmax >= cc * (1 + X * nn)
        tk = np.where((Lw <= (cc * (1 - X * nn))[:, None]).any(1), np.argmax(Lw <= (cc * (1 - X * nn))[:, None], axis=1), 10 ** 9)
        st = np.where((Hw >= (cc * (1 + STOP))[:, None]).any(1), np.argmax(Hw >= (cc * (1 + STOP))[:, None], axis=1), 10 ** 9)
        dns = tk < st
        p5d = lmin <= cc * 0.95
        p5u = hmax >= cc * 1.05
        mon = [(dt.date(1970, 1, 1) + dt.timedelta(int((t0abs + i) // D))).strftime("%Y-%m") for i in hs_]
        hi = nn >= NMIN
        for i, mo in enumerate(mon):
            for tag, on in (("all", True), ("hi", hi[i])):
                if not on:
                    continue
                a = sup.setdefault((mo, tag), np.zeros(6 + len(EDGES) + 1))
                a[0] += 1
                a[1] += dn[i]
                a[2] += dns[i]
                a[3] += up[i]
                a[4] += p5d[i]
                a[5] += p5u[i]
                if np.isfinite(mpp[i]):
                    a[6 + bucket(mpp[i])] += 1
    return sym, dict(trades=tout, days=cd, sup=sup, neq=neq, end=dmax)


def main():
    os.makedirs(f"{OUT}/coins", exist_ok=True)
    rows = trades()
    by = {}
    for i, r in enumerate(rows):
        by.setdefault(r["sym"], []).append((i, r))
    syms = sorted(fn[:-4] for fn in os.listdir(STORE) if fn.endswith(".m42"))
    jobs = [(s, [r for _, r in by.get(s, [])]) for s in syms]
    miss = sorted(set(by) - set(syms))
    print("trades", len(rows), "coins", len(syms), "trade coins w/o bars", miss, flush=True)
    with Pool(PROCS) as p:
        for k, (sym, res) in enumerate(p.imap_unordered(coin, jobs, chunksize=4)):
            if res is None:
                continue
            res["idx"] = [i for i, _ in by.get(sym, [])]
            pickle.dump(res, open(f"{OUT}/coins/{sym}.pkl", "wb"))
            if k % 50 == 0:
                print(k, sym, flush=True)
    print("done", flush=True)


if __name__ == "__main__":
    main()
