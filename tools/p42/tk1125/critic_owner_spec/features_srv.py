#!/usr/bin/env python3
"""TK-1125 turbo-critic (owner spec review, 18.12.2026): causal pre-entry features of every h6c-all fill of the month 14.10-13.11.2026 (+ the owner's two example trades). Read-only count, no engine."""
import csv, sys, os, time, multiprocessing as mp
import numpy as np
sys.path.insert(0, "/data/tk1125/code-k1")
import levers as lv
DAY = 86_400_000
FE = ["age_h", "trend60", "er60", "ext_age_min", "lvl24", "sh10_60", "sh60_600", "r10_bps", "burn1", "burn10", "sweep_lv", "sweep_usd", "imp_bps_per_k", "dirshare1", "n1s", "q_s60"]

def coin_job(job):
    sym, rows, tk = job
    tp = lv.CoinTape2(sym)
    out = []
    days = sorted({int(float(r["t_in"]) // DAY) for r in rows})
    cache = {}
    def day(d):
        if d not in cache:
            cache[d] = tp.day(d)
            for o in [x for x in cache if x < d - 1]:
                del cache[o]
        return cache[d]
    rows = sorted(rows, key=lambda r: float(r["t_in"]))
    for r in rows:
        ti = float(r["t_in"]); sd = float(r["sd"]); L = float(r["level"])
        us = ((ti - 4.0) // 1000) * 1000
        d = int(ti // DAY)
        parts = [day(d - 1), day(d)]
        if parts[1] is None:
            out.append([r["set"], sym, r["t_in"]] + [np.nan] * len(FE)); continue
        if parts[0] is None:
            t, p, nv, bu = parts[1][0], parts[1][1] / 1e8, parts[1][2], parts[1][3]
        else:
            t = np.concatenate([parts[0][0], parts[1][0]]); p = np.concatenate([parts[0][1], parts[1][1]]) / 1e8
            nv = np.concatenate([parts[0][2], parts[1][2]]); bu = np.concatenate([parts[0][3], parts[1][3]])
        f = dict.fromkeys(FE, np.nan)
        k = np.searchsorted(tk, ti, side="right") - 1
        f["age_h"] = (ti - tk[k]) / 3.6e6 if k >= 0 else np.nan
        ie = int(np.searchsorted(t, ti, side="right"))            # prints up to and including the fill instant
        iu = int(np.searchsorted(t, us, side="left"))             # prints before the decision second
        i10 = int(np.searchsorted(t, us - 10_000, side="left"))
        i60 = int(np.searchsorted(t, us - 60_000, side="left"))
        i600 = int(np.searchsorted(t, us - 600_000, side="left"))
        i3600 = int(np.searchsorted(t, us - 3_600_000, side="left"))
        i24 = int(np.searchsorted(t, us - DAY, side="left"))
        if i10 > i3600 + 10:
            seg = p[i3600:i10]
            rng = seg.max() - seg.min()
            pre = seg[-1]
            f["trend60"] = sd * (pre - seg[0]) / rng if rng > 0 else 0.0      # > 0: the 60 min before the leg drifted AGAINST the wick (a long after a rise), < 0: the wick continues the drift
            mi = ((t[i3600:i10] - (us - 3_600_000)) // 60_000).astype(np.int64)
            last = np.r_[np.nonzero(np.diff(mi))[0], len(mi) - 1]
            cl = seg[last]
            den = np.abs(np.diff(cl)).sum()
            f["er60"] = abs(cl[-1] - cl[0]) / den if den > 0 else 0.0
            # extreme age: minutes back from 60 s before the second to the last print at or beyond the fill level (cap 24 h)
            a = p[i24:i60]; ta = t[i24:i60]
            hit = np.nonzero(sd * (L - a) >= 0)[0]
            f["ext_age_min"] = (us - ta[hit[-1]]) / 60_000 if len(hit) else 1440.0
            # hourly extremes of the last 24 h lying between the fill level and the pre-leg price = levels the leg pierced
            hh = ((ta - (us - DAY)) // 3_600_000).astype(np.int64)
            cnt = 0
            for h in range(24):
                m = hh == h
                if m.any():
                    e = a[m].min() if sd > 0 else a[m].max()
                    if sd * (pre - e) > 0 and sd * (e - L) > 0:
                        cnt += 1
            f["lvl24"] = cnt
        if ie > i600 + 5:
            r10 = p[i10:ie].max() - p[i10:ie].min(); r60 = p[i60:ie].max() - p[i60:ie].min(); r600 = p[i600:ie].max() - p[i600:ie].min()
            f["sh10_60"] = r10 / r60 if r60 > 0 else np.nan
            f["sh60_600"] = r60 / r600 if r600 > 0 else np.nan
            f["r10_bps"] = r10 / p[ie - 1] * 1e4
        qs = nv[i3600:iu].sum() / 3600.0 if iu > i3600 else np.nan     # usual $ a second of the hour before
        f["q_s60"] = qs
        i1 = int(np.searchsorted(t, ti - 1000, side="left"))
        i10b = int(np.searchsorted(t, ti - 10_000, side="left"))
        dirm = (bu[i1:ie] == (sd < 0))                                # taker flow in the leg direction: sells for a long entry, buys for a short
        n1 = nv[i1:ie][dirm].sum()
        f["n1s"] = n1
        f["burn1"] = n1 / qs if qs and qs > 0 else np.nan
        dm10 = (bu[i10b:ie] == (sd < 0))
        f["burn10"] = nv[i10b:ie][dm10].sum() / (10 * qs) if qs and qs > 0 else np.nan
        tot = nv[i1:ie].sum()
        f["dirshare1"] = n1 / tot if tot > 0 else np.nan
        tt = t[i1:ie][dirm]; pp = p[i1:ie][dirm]; nn = nv[i1:ie][dirm]
        best = 0; busd = 0.0
        if len(tt):
            ut, st = np.unique(tt, return_index=True)
            en = np.r_[st[1:], len(tt)]
            for a_, b_ in zip(st, en):
                lv_ = len(np.unique(pp[a_:b_]))
                if lv_ > best or (lv_ == best and nn[a_:b_].sum() > busd):
                    best = lv_; busd = float(nn[a_:b_].sum())
            f["imp_bps_per_k"] = (pp.max() - pp.min()) / pp[0] * 1e4 / (n1 / 1000.0) if n1 > 0 else np.nan
        f["sweep_lv"] = best; f["sweep_usd"] = busd
        out.append([r["set"], sym, r["t_in"]] + [f[x] for x in FE])
    return out

if __name__ == "__main__":
    src, dst = sys.argv[1], sys.argv[2]
    M, asyms, df, rank, widx = lv.build_ctx("/data/tk1125/coin-fit/s1/attrs.npz", "/data/tk1125/setups/tape/events.npz", "/data/tk1125/levers/watch/watch.npz")
    rows = list(csv.DictReader(open(src, encoding="utf-8")))
    by = {}
    for r in rows:
        by.setdefault(r["coin"], []).append(r)
    jobs = []
    for sym, L in by.items():
        g = df[df["sym"] == sym]
        tk = np.sort(((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64))
        jobs.append((sym, L, tk))
    jobs.sort(key=lambda j: -len(j[1]))
    t0 = time.time()
    w = csv.writer(open(dst, "w", newline="", encoding="utf-8")); w.writerow(["set", "coin", "t_in"] + FE)
    with mp.Pool(int(sys.argv[3]) if len(sys.argv) > 3 else 6) as pool:
        for k, o in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            w.writerows(o)
    print(f"fills {len(rows)}, coins {len(jobs)}, wall {time.time() - t0:.0f} s", flush=True)
