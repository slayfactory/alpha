#!/usr/bin/env python3
"""TK-1125 R4 feature pass: what is visible on the tape BEFORE the entry of every fill of the E1 composed base (1 998 fills, 56 coins, month 14.10-13.11.2026 UTC entry date).

Reference instant of every feature: te = t_in - 4 ms (the order has to be pulled before the filling print arrives: the strictest reading of «before the entry»); only prints with t < te are read, nothing from the fill print or later.
Windows: the last 1 / 5 / 30 / 300 s and the hour (3 600 s) before te. All distances in % of the price (the owner: «все нужно в ПРОЦЕНТАХ!»); V only where the burst unit is the question.
Per fill (columns in OUT_COLS): labels from the run (hold, net bps, MFE / MAE of the centre exit = rule `base`), static columns of the fill (depth, age, approach share), and
  tape speed       n_W, u_W (prints / s, quote $ / s over W), rel_W (u_W against the coin's own hour), fade ratios fade_n_1_5 / 5_30 / 30_300 and fade_u_... (faster window over the slower: < 1 = the tape fades, > 1 = it accelerates),
                   fade_peak = the last second's $ over the largest 1-s $ of the last 30 s, peak_age = seconds since that largest second
  repeated size    rep_W = share of prints whose size (quantity, 10 significant digits) occurs at least twice in the window, top_W = the share of the most common size, repu_W = the $ share of the repeated sizes (W = 5 / 30 s; NaN under 5 prints)
  taker flow       dir_W = the $ share of the prints in the leg's direction (sells for a long): < 0.5 = the flow has turned
  approach         ap_W = how far the price moved toward the level over W, % of the price per second (> 0 = the price is still approaching); gap = the distance of the last print to the level, %; rng30 = the 30-s range, %
  leg depth        depth_pct = (centre - level) / centre in %, depth_V (V = the burst unit), v_pct = V in % of the price
Usage (srv): python wick_r4_feats.py <run.npz> <out.csv.gz> [nproc]"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers as lv

DAY = 86_400_000
MS0 = 1_791_936_000_000
MS1 = 1_794_614_400_000
WS = (1, 5, 30, 300)
HOUR = 3600
LAT = 4.0                                                          # ms: the order is pulled before the filling print can arrive


def size_key(nv, pe8):
    """Quantity of every print as an integer key: notional / price, 10 significant digits (identical quantities give identical keys)."""
    q = nv / (pe8 / 1e8)
    q = np.where(q > 0, q, np.nan)
    m = np.floor(np.log10(q))
    k = np.rint(q * np.power(10.0, 9 - m))
    return np.where(np.isfinite(k), k, -1).astype(np.int64)


def rep_feats(key, nv):
    n = len(key)
    if n < 5:
        return np.nan, np.nan, np.nan
    u, inv, cnt = np.unique(key, return_inverse=True, return_counts=True)
    c = cnt[inv]
    rep = c >= 2
    tot = nv.sum()
    return float(rep.mean()), float(cnt.max() / n), float(nv[rep].sum() / tot) if tot > 0 else np.nan


def one_fill(t, p, nv, bu, key, cs, te, sd, level, centre, unit):
    """All the pre-entry features of one fill from the arrays of its coin (two days), prints with t < te only."""
    f = {}
    i1 = int(np.searchsorted(t, te, side="left"))
    if i1 == 0:
        return f
    pl = p[i1 - 1]
    f["gap_pct"] = sd * (pl - level) / level * 100
    cnt, usd = {}, {}
    for W in WS + (HOUR,):
        a = int(np.searchsorted(t, te - W * 1000.0, side="left"))
        cnt[W] = i1 - a
        usd[W] = cs[i1] - cs[a]
    for W in WS:
        f[f"n_{W}"] = cnt[W] / W
        f[f"u_{W}"] = usd[W] / W
    f["u_hour"] = usd[HOUR] / HOUR
    base = usd[HOUR] / HOUR
    for W in (1, 5, 30):
        f[f"rel_{W}"] = (usd[W] / W) / base if base > 0 else np.nan
        f[f"reln_{W}"] = (cnt[W] / W) / (cnt[HOUR] / HOUR) if cnt[HOUR] > 0 else np.nan
    for a_, b_ in ((1, 5), (5, 30), (30, 300)):
        f[f"fade_n_{a_}_{b_}"] = (cnt[a_] / a_) / (cnt[b_] / b_) if cnt[b_] > 0 else np.nan
        f[f"fade_u_{a_}_{b_}"] = (usd[a_] / a_) / (usd[b_] / b_) if usd[b_] > 0 else np.nan
    # the last second against the largest second of the last 30 s
    a30 = int(np.searchsorted(t, te - 30_000.0, side="left"))
    if i1 - a30 >= 2:
        sec = np.minimum(((t[a30:i1] - (te - 30_000.0)) // 1000).astype(np.int64), 29)
        bins = np.bincount(sec, weights=nv[a30:i1], minlength=30)
        pk = bins.max()
        f["fade_peak"] = bins[29] / pk if pk > 0 else np.nan
        f["peak_age"] = float(29 - int(np.argmax(bins)))
    else:
        f["fade_peak"], f["peak_age"] = np.nan, np.nan
    for W in (5, 30):
        a = int(np.searchsorted(t, te - W * 1000.0, side="left"))
        r, tp, ru = rep_feats(key[a:i1], nv[a:i1])
        f[f"rep_{W}"], f[f"top_{W}"], f[f"repu_{W}"] = r, tp, ru
    for W in (1, 5, 30):
        a = int(np.searchsorted(t, te - W * 1000.0, side="left"))
        tot = nv[a:i1].sum()
        dm = (bu[a:i1] == (sd < 0))                                   # a taker order in the leg's direction (a sell for a long)
        f[f"dir_{W}"] = float(nv[a:i1][dm].sum() / tot) if tot > 0 else np.nan
        k = int(np.searchsorted(t, te - W * 1000.0, side="left")) - 1  # the last print at or before the start of the window
        f[f"ap_{W}"] = sd * (p[k] - pl) / pl * 100 / W if k >= 0 else np.nan
    if i1 - a30 >= 1:
        f["rng30"] = float((p[a30:i1].max() - p[a30:i1].min()) / pl * 100)
    f["depth_pct"] = sd * (centre - level) / centre * 100
    f["depth_V"] = sd * (centre - level) / unit if unit > 0 else np.nan
    f["v_pct"] = unit / centre * 100
    return f


def coin_job(job):
    sym, rows = job                                                 # rows: (idx, t_in, sd, level, centre, unit)
    tp = lv.CoinTape2(sym)
    cache = {}

    def arrays(d):
        if d not in cache:
            a, b = tp.day(d - 1), tp.day(d)
            if b is None:
                cache[d] = None
            else:
                if a is None:
                    t, pe8, nv, bu = b[0], b[1], b[2], b[3]
                else:
                    t, pe8 = np.concatenate([a[0], b[0]]), np.concatenate([a[1], b[1]])
                    nv, bu = np.concatenate([a[2], b[2]]), np.concatenate([a[3], b[3]])
                cs = np.concatenate([[0.0], np.cumsum(nv)])
                cache[d] = (t, pe8 / 1e8, nv, bu, size_key(nv, pe8), cs)
            for o in [x for x in cache if x < d - 1]:
                del cache[o]
        return cache[d]

    out = []
    chk = bad = 0
    for k, (idx, ti, sd, L, ce, V) in enumerate(sorted(rows, key=lambda r: r[1])):
        d = int(ti // DAY)
        ar = arrays(d)
        if ar is None:
            out.append((idx, {}))
            continue
        te = ti - LAT
        f = one_fill(*ar, te, sd, L, ce, V)
        out.append((idx, f))
        if k % 5 == 0:                                              # look-ahead check: the same fill on a tape CUT at te must give the same features
            i1 = int(np.searchsorted(ar[0], te, side="left"))
            t, p, nv, bu, key, cs = ar
            g = one_fill(t[:i1], p[:i1], nv[:i1], bu[:i1], key[:i1], cs[:i1 + 1], te, sd, L, ce, V)
            chk += 1
            if set(f) != set(g) or any(not (f[x] == g[x] or (f[x] != f[x] and g[x] != g[x])) for x in f):
                bad += 1
    out.append((-1, {"chk": chk, "bad": bad}))
    return out


def main(run_npz, dst, nproc=4):
    z = np.load(run_npz, allow_pickle=True)
    C, cc, syms, X = z["C"], list(z["ccols"]), z["syms"], z["X"]
    xc = list(z["xcols"])
    assert str(z["rule_names"][0]) == "base"
    ix = {c: i for i, c in enumerate(cc)}
    sel = np.nonzero((C[:, ix["t_in"]] >= MS0) & (C[:, ix["t_in"]] < MS1))[0]
    by = {}
    for i in sel:
        by.setdefault(str(syms[int(C[i, ix["coin"]])]), []).append((int(i), float(C[i, ix["t_in"]]), float(C[i, ix["sd"]]), float(C[i, ix["level"]]), float(C[i, ix["centre"]]), float(C[i, ix["unit"]])))
    jobs = sorted(by.items(), key=lambda kv: -len(kv[1]))
    if os.environ.get("R4_ONLY"):
        want = set(os.environ["R4_ONLY"].split(","))
        jobs = [j for j in jobs if j[0] in want]
    t0 = time.time()
    res = {}
    chk = bad = 0
    with mp.Pool(nproc) as pool:
        for k, o in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            for i, f in o:
                if i < 0:
                    chk += f["chk"]
                    bad += f["bad"]
                else:
                    res[i] = f
            print(f"{k + 1} / {len(jobs)} {time.time() - t0:.0f} s", flush=True)
    rows = []
    for i in sorted(res):
        base = dict(idx=i, coin=str(syms[int(C[i, ix["coin"]])]), window_D=int(C[i, ix["D"]]), sd=int(C[i, ix["sd"]]), rung=int(C[i, ix["rung"]]), t_in=int(C[i, ix["t_in"]]),
                    level=C[i, ix["level"]], centre=C[i, ix["centre"]], unit=C[i, ix["unit"]],
                    t_out=int(X[i, 0, xc.index("t_out")]), how=int(X[i, 0, xc.index("how")]), net_bps=X[i, 0, xc.index("net")], mfe_bps=X[i, 0, xc.index("mfe")], mae_bps=X[i, 0, xc.index("mae")],
                    age_h=C[i, ix["age_h"]], share_10_60=C[i, ix["share"]], r10_pct=C[i, ix["r10"]] / C[i, ix["centre"]] * 100, r60_pct=C[i, ix["r60"]] / C[i, ix["centre"]] * 100,
                    depth_floor=C[i, ix["depth_floor"]], floor_V=C[i, ix["floor"]])
        base["hold_s"] = (base["t_out"] - base["t_in"]) / 1000.0
        base.update(res[i])
        rows.append(base)
    df = pd.DataFrame(rows)
    df.to_csv(dst, index=False, compression="gzip")
    print(f"look-ahead check (the same fill on a tape cut at te): {chk} fills, {bad} differ", flush=True)
    print(f"features: fills {len(df)}, coins {df.coin.nunique()}, no tape {int(df['n_1'].isna().sum())}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 4)
