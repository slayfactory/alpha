#!/usr/bin/env python3
"""TK-944 (PS-1214): coin «character» measures from the coin's own past at each base trade's signal (causal), look-back 1 / 7 / 30 d.

  python3 feat.py <rows-2025.csv> <rows-2026.csv> <m42 store dir> <out.csv> [procs=6]

Bases K5N and K0, cell `none`. Measures (PS-1214): A wicks, B hourly-level pierces (low side + upper mirror), C past-break outcomes and past
base trades, D tick / Corwin–Schultz spread / vol-of-vol / NATR. Only minutes closed before the signal minute; an event counts only when
resolved before the signal. Empty = no events in the window.
"""
import collections
import csv
import math
import os
import sys
from multiprocessing import Pool

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import bars42 as B  # noqa: E402

MIN = 60000
DAY = 86400000
BASES = ("K5N", "K0")
WINS = (1, 7, 30)
K_PIV = 3            # pivot: strictly below / above the 3 hours each side
LIFE = 7 * 1440      # level life, minutes
TOL = 0.0005         # pierce tolerance 0,05 %
TB = 0.01            # true break 1 %
PB_TAKE, PB_STOP, PB_H = 0.02, 0.01, 240   # past break outcome: take −2 %, stop +1 % above L, 4 h
NAMES = ["lw5", "uw5", "lw1h", "uw1h", "spL1h", "spU1h", "spL5",
         "fb15", "fb60", "tb", "rep", "rep2", "vsos", "vdepth", "npierce", "fb15h", "tbh", "vsosh",
         "pb_take", "pb_stall", "pb_stop", "bt_n", "bt_stop", "bt_pnl",
         "tick", "cs", "vov", "natr"]
COLS = [f"{n}_{w}" for w in WINS for n in NAMES]


def load_rows(paths):
    out = []
    for p in paths:
        for r in csv.DictReader(open(p)):
            if r["cell"] != "none" or r["base"] not in BASES:
                continue
            out.append(dict(year=r["year"], base=r["base"], sym=r["sym"], sig=int(r["sig_abs"]), ent=int(r["ent"]), ext=int(r["ext"]),
                            day=r["day"], kind=r["kind"], pnl=float(r["pnl"])))
    return out


def minutes(path):
    b, days, _ = B.read_store(path)
    d0 = days[0][0]
    n = (days[-1][0] - d0 + 1) * B.D
    x = np.zeros((5, n), np.int64)
    for d, off, ln in days:
        x[:, (d - d0) * B.D:(d - d0 + 1) * B.D] = B.decode_day(b[off:off + ln])
    ok = x[4] > 0
    f = x[:4].astype(float) / 1e8
    f[:, ~ok] = np.nan
    return d0 * DAY, f[0], f[1], f[2], f[3], x[:4], ok


def candles(o, h, l, c, k):
    m = len(o) // k
    with np.errstate(all="ignore"):
        import warnings
        warnings.simplefilter("ignore")
        O = o[:m * k].reshape(m, k)
        C = c[:m * k].reshape(m, k)
        hh = np.nanmax(h[:m * k].reshape(m, k), axis=1)
        ll = np.nanmin(l[:m * k].reshape(m, k), axis=1)
        # first / last valid open / close
        fi = np.argmax(~np.isnan(O), axis=1)
        li = k - 1 - np.argmax(~np.isnan(C[:, ::-1]), axis=1)
        oo = O[np.arange(m), fi]
        cc = C[np.arange(m), li]
    return oo, hh, ll, cc


def csum(a):
    return np.concatenate([[0.0], np.cumsum(a)])


def levels(lo_h, hi_h, lo, hi, cl, side):
    """Pierce episodes and true breaks of hourly pivots on one side ('lo' = supports, 'hi' = resistances).
    Episodes: (level id, pierce minute m, kind: 'r' return at r / 'b' true break at b / 'n' none until death, end minute, depth at m).
    Breaks: (break minute b, outcome 'take' / 'stop' / 'stall', resolved minute)."""
    n = len(lo)
    nh = len(lo_h)
    ser = lo_h if side == "lo" else hi_h
    eps, brk = [], []
    s = -1 if side == "lo" else 1
    for j in range(K_PIV, nh - K_PIV):
        v = ser[j]
        if not np.isfinite(v):
            continue
        nb = np.concatenate([ser[j - K_PIV:j], ser[j + 1:j + 1 + K_PIV]])
        if side == "lo":
            if not np.all(v < nb):     # NaN neighbour → False → no pivot
                continue
        elif not np.all(v > nb):
            continue
        a = (j + K_PIV + 1) * 60
        e = min(n, a + LIFE)
        if a >= e:
            continue
        L = v
        if side == "lo":
            pr = np.flatnonzero(lo[a:e] < L * (1 - TOL)) + a
            back = np.flatnonzero(cl[a:e] > L) + a
            deep = np.flatnonzero(lo[a:e] <= L * (1 - TB)) + a
        else:
            pr = np.flatnonzero(hi[a:e] > L * (1 + TOL)) + a
            back = np.flatnonzero(cl[a:e] < L) + a
            deep = np.flatnonzero(hi[a:e] >= L * (1 + TB)) + a
        i = 0
        while i < len(pr):
            m = pr[i]
            k = np.searchsorted(back, m)
            r = back[k] if k < len(back) else None
            kb = np.searchsorted(deep, m)
            b = deep[kb] if kb < len(deep) else None
            dep = (L - lo[m]) / L if side == "lo" else (hi[m] - L) / L
            if b is not None and (r is None or b < r):
                eps.append((j, m, "b", b, dep))
                # past-break outcome, 4 h after the break minute close
                w0, w1 = b + 1, min(n, b + 1 + PB_H)
                if side == "lo":
                    tk = np.flatnonzero(lo[w0:w1] <= L * (1 - PB_TAKE))
                    st = np.flatnonzero(hi[w0:w1] >= L * (1 + PB_STOP))
                else:
                    tk = np.flatnonzero(hi[w0:w1] >= L * (1 + PB_TAKE))
                    st = np.flatnonzero(lo[w0:w1] <= L * (1 - PB_STOP))
                t1 = tk[0] if len(tk) else 10 ** 9
                s1 = st[0] if len(st) else 10 ** 9
                if s1 <= t1 and s1 < 10 ** 9:
                    brk.append((b, "stop", w0 + s1))
                elif t1 < 10 ** 9:
                    brk.append((b, "take", w0 + t1))
                elif w1 - w0 == PB_H:
                    brk.append((b, "stall", w1 - 1))
                break          # level dead
            if r is None:
                eps.append((j, m, "n", e - 1, dep))
                break
            eps.append((j, m, "r", r, dep))
            i = np.searchsorted(pr, r + 1)
    return eps, brk


def coin(task):
    sym, store, trs = task
    p = f"{store}/{sym}.m42"
    if not os.path.exists(p):
        return [(t, {}) for t in trs]
    t0, o, h, l, c, raw, ok = minutes(p)
    n = len(o)
    # candles
    o5, h5, l5, c5 = candles(o, h, l, c, 5)
    o1, h1, l1, c1 = candles(o, h, l, c, 60)
    with np.errstate(all="ignore"):
        r5 = h5 - l5
        v5 = np.isfinite(r5) & (r5 > 0)
        lw5 = np.where(v5, (np.minimum(o5, c5) - l5) / np.where(v5, r5, 1), 0.0)
        uw5 = np.where(v5, (h5 - np.maximum(o5, c5)) / np.where(v5, r5, 1), 0.0)
        r1 = h1 - l1
        v1 = np.isfinite(r1) & (r1 > 0)
        lw1 = np.where(v1, (np.minimum(o1, c1) - l1) / np.where(v1, r1, 1), 0.0)
        uw1 = np.where(v1, (h1 - np.maximum(o1, c1)) / np.where(v1, r1, 1), 0.0)
        lwc1 = np.where(v1, (np.minimum(o1, c1) - l1) / c1, np.nan)
        uwc1 = np.where(v1, (h1 - np.maximum(o1, c1)) / c1, np.nan)
        rc1 = np.where(np.isfinite(r1) & (c1 > 0), r1 / c1, np.nan)
        rc5 = np.where(np.isfinite(r5) & (c5 > 0), r5 / c5, np.nan)
        lwc5 = np.where(v5, (np.minimum(o5, c5) - l5) / c5, np.nan)
        # Corwin–Schultz per adjacent minute pair (pair ends at minute i)
        k_ = 3 - 2 * math.sqrt(2)
        bet = np.log(h[1:] / l[1:]) ** 2 + np.log(h[:-1] / l[:-1]) ** 2
        gam = np.log(np.maximum(h[1:], h[:-1]) / np.minimum(l[1:], l[:-1])) ** 2
        al = (np.sqrt(2 * bet) - np.sqrt(bet)) / k_ - np.sqrt(gam / k_)
        S = 2 * (np.exp(al) - 1) / (1 + np.exp(al))
        S = np.where(np.isfinite(S), np.maximum(S, 0), np.nan)
    S = np.concatenate([[np.nan], S])
    cs5 = [csum(v5), csum(lw5 * v5), csum(uw5 * v5)]
    cs1 = [csum(v1), csum(lw1 * v1), csum(uw1 * v1)]
    rcv = np.isfinite(rc1)
    cr1 = [csum(rcv), csum(np.where(rcv, rc1, 0)), csum(np.where(rcv, rc1 ** 2, 0))]
    sv = np.isfinite(S)
    cS = [csum(sv), csum(np.where(sv, S, 0))]
    # level events
    E = {}
    for side in ("lo", "hi"):
        eps, brk = levels(l1, h1, l, h, c, side)
        E[side] = (eps, brk)
    lo_eps = E["lo"][0]
    ep_m = np.array([e[1] for e in lo_eps], np.int64)
    ep_lv = np.array([e[0] for e in lo_eps], np.int64)
    ep_k = np.array([e[2] for e in lo_eps])
    ep_end = np.array([e[3] for e in lo_eps], np.int64)
    ep_dep = np.array([e[4] for e in lo_eps], float)
    ep_dur = ep_end - ep_m + 1
    hi_eps = E["hi"][0]
    hm = np.array([e[1] for e in hi_eps], np.int64)
    hk = np.array([e[2] for e in hi_eps])
    hend = np.array([e[3] for e in hi_eps], np.int64)
    hdur = hend - hm + 1
    brk = E["lo"][1]
    bk_b = np.array([x[0] for x in brk], np.int64)
    bk_o = np.array([x[1] for x in brk])
    bk_res = np.array([x[2] for x in brk], np.int64)
    out = []
    for t in trs:
        f = {}
        sm = (t["sig"] - t0) // MIN          # signal minute index; minutes < sm are closed
        if sm <= 0 or sm > n:
            out.append((t, f))
            continue
        for W in WINS:
            a = max(0, sm - W * 1440)
            # 5-min / 1-h candles fully closed before sm
            e5, a5 = sm // 5, (a + 4) // 5
            e1, a1 = sm // 60, (a + 59) // 60
            nv5 = cs5[0][e5] - cs5[0][a5]
            if nv5 > 0:
                f[f"lw5_{W}"] = (cs5[1][e5] - cs5[1][a5]) / nv5
                f[f"uw5_{W}"] = (cs5[2][e5] - cs5[2][a5]) / nv5
                nat5 = np.nanmean(rc5[a5:e5])
                x = lwc5[a5:e5]
                x = x[np.isfinite(x)]
                if len(x) and nat5 > 0:
                    f[f"spL5_{W}"] = float(np.mean(x >= nat5))
            nv1 = cs1[0][e1] - cs1[0][a1]
            nr = cr1[0][e1] - cr1[0][a1]
            natr = (cr1[1][e1] - cr1[1][a1]) / nr if nr > 0 else math.nan
            if nv1 > 0:
                f[f"lw1h_{W}"] = (cs1[1][e1] - cs1[1][a1]) / nv1
                f[f"uw1h_{W}"] = (cs1[2][e1] - cs1[2][a1]) / nv1
                if natr > 0:
                    x = lwc1[a1:e1]
                    y = uwc1[a1:e1]
                    f[f"spL1h_{W}"] = float(np.mean(x[np.isfinite(x)] >= natr))
                    f[f"spU1h_{W}"] = float(np.mean(y[np.isfinite(y)] >= natr))
            if nr >= 3:
                mu = natr
                var = (cr1[2][e1] - cr1[2][a1]) / nr - mu ** 2
                f[f"natr_{W}"] = mu
                if mu > 0:
                    f[f"vov_{W}"] = math.sqrt(max(var, 0)) / mu
            ns = cS[0][sm] - cS[0][a + 1] if a + 1 <= sm else 0
            if ns > 0:
                f[f"cs_{W}"] = (cS[1][sm] - cS[1][a + 1]) / ns
            rw = raw[:4, a:sm]
            rw = rw[:, ok[a:sm]]
            if rw.size:
                g = int(np.gcd.reduce(rw.ravel()))
                lc = c[a:sm][ok[a:sm]][-1]
                if g > 0 and lc > 0:
                    f[f"tick_{W}"] = g / 1e8 / lc * 1e4
            # low-side pierce episodes with pierce minute in [a, sm)  (pierce known at its minute close)
            sel = (ep_m >= a) & (ep_m < sm)
            if sel.any():
                d = ep_dur[sel]
                k = ep_k[sel]
                # fb15 / fb60: classification known 15 / 60 min after the pierce minute
                for N in (15, 60):
                    q = ep_m[sel] + N < sm
                    if q.any():
                        f[f"fb{N}_{W}"] = float(np.mean((k[q] == "r") & (d[q] <= N)))
                res = ep_end[sel] < sm
                if res.any():
                    f[f"tb_{W}"] = float(np.mean(k[res] == "b"))
                lv = ep_lv[sel]
                u, cnt = np.unique(lv, return_counts=True)
                f[f"rep_{W}"] = float(cnt.mean())
                f[f"rep2_{W}"] = float(np.mean(cnt >= 2))
                f[f"vsos_{W}"] = float(np.mean((k == "r") & (d == 1)))
                if natr > 0:
                    f[f"vdepth_{W}"] = float(np.mean(ep_dep[sel]) / natr)
            f[f"npierce_{W}"] = float(sel.sum()) / W
            hs = (hm >= a) & (hm < sm)
            if hs.any():
                q = hm[hs] + 15 < sm
                if q.any():
                    f[f"fb15h_{W}"] = float(np.mean((hk[hs][q] == "r") & (hdur[hs][q] <= 15)))
                res = hend[hs] < sm
                if res.any():
                    f[f"tbh_{W}"] = float(np.mean(hk[hs][res] == "b"))
                f[f"vsosh_{W}"] = float(np.mean((hk[hs] == "r") & (hdur[hs] == 1)))
            bs = (bk_b >= a) & (bk_res < sm)
            if bs.any():
                for o_ in ("take", "stall", "stop"):
                    f[f"pb_{o_}_{W}"] = float(np.mean(bk_o[bs] == o_))
        out.append((t, f))
    return out


def main():
    r25, r26, store, outp = sys.argv[1:5]
    procs = int(sys.argv[5]) if len(sys.argv) > 5 else 6
    rows = load_rows([r25, r26])
    # past base trades (same base, same coin), exits before the signal
    hist = collections.defaultdict(list)
    for r in rows:
        hist[(r["base"], r["sym"])].append(r)
    by = collections.defaultdict(list)
    for r in rows:
        by[r["sym"]].append(r)
    tasks = [(s, store, by[s]) for s in sorted(by)]
    res = []
    with Pool(procs) as pool:
        for k, part in enumerate(pool.imap_unordered(coin, tasks, chunksize=2)):
            res.extend(part)
            if k % 50 == 0:
                print(k, len(tasks), flush=True)
    with open(outp, "w", newline="") as fo:
        w = csv.writer(fo)
        w.writerow(["year", "base", "sym", "sig", "ent", "ext", "day", "kind", "pnl"] + COLS)
        for t, f in sorted(res, key=lambda x: (x[0]["base"], x[0]["sig"], x[0]["sym"])):
            for W in WINS:
                hs = [x for x in hist[(t["base"], t["sym"])] if x["ext"] < t["sig"] and x["ext"] >= t["sig"] - W * DAY]
                f[f"bt_n_{W}"] = len(hs)
                if hs:
                    f[f"bt_stop_{W}"] = sum(x["kind"] == "stop" for x in hs) / len(hs)
                    f[f"bt_pnl_{W}"] = sum(x["pnl"] for x in hs) / len(hs)
            w.writerow([t["year"], t["base"], t["sym"], t["sig"], t["ent"], t["ext"], t["day"], t["kind"], f"{t['pnl']:.5f}"]
                       + [("" if (c not in f or not np.isfinite(f[c])) else f"{f[c]:.6g}") for c in COLS])


if __name__ == "__main__":
    main()
