#!/usr/bin/env python3
"""TK-1125 E1: pre-entry features of every base candidate of the month that need the tick store: the sweep of the taker order (levels swept in one ms, its $, the taker flow against the usual second; `tools/p42/tk985/ev_tape.py:226`) and the
«каскад уровней» in several definitions (owner on the cascade of levels: «не знаю надо потестить разное»): swing points of 1-minute bars over 1 h / 4 h / 24 h that lie just beyond the entry level in the direction of the leg.
Two sweep windows per fill: AT = the last second up to the fill instant (known only when the fill happens: a gate on it needs the order to be pulled after the fact, so it is read as a SIZE / EXIT signal, not an entry gate) and PRE = the second BEFORE the decision second (causal, usable as a gate).
Swing point = a 1-minute low (high) that is the lowest (highest) of the 2 m + 1 bars around it, m = 5; only bars with m bars of right context before the decision second count (nothing from the future).
sw_n[H][B] = the number of swing points beyond the entry level (below it for a long, above for a short) within B x V10 of the level (B = 5 / 10 / 20, V10 = the burst unit of the fill second) among the last H hours; sw_d[H] = the distance of the nearest one in V10 (nan = none).
Usage: python wick_e1_feats.py <run.npz> <out.npz> [nproc]   (srv; reads the day tape of the tick store)"""
import os
import sys
import time
import multiprocessing as mp

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import levers as lv

DAY = 86_400_000
MS0 = 1_791_936_000_000
MS1 = 1_794_614_400_000
M = 5
HS = (1, 4, 24)
BS = (5.0, 10.0, 20.0)
FE = ["at_lv", "at_usd", "at_burn", "at_dirshare", "pre_lv", "pre_usd", "pre_burn", "q_s60"] + [f"sw_n{h}h_{int(b)}V" for h in HS for b in BS] + [f"sw_d{h}h" for h in HS]


def sweep(t, p, nv, bu, a, b, sd):
    """taker order of the leg direction in prints [a, b): (levels swept in one ms, its $, the direction taker $)."""
    if b <= a:
        return 0, 0.0, 0.0
    dirm = (bu[a:b] == (sd < 0))
    n1 = float(nv[a:b][dirm].sum())
    tt, pp, nn = t[a:b][dirm], p[a:b][dirm], nv[a:b][dirm]
    best, busd = 0, 0.0
    if len(tt):
        ut, st = np.unique(tt, return_index=True)
        en = np.r_[st[1:], len(tt)]
        for a_, b_ in zip(st, en):
            lv_ = len(np.unique(pp[a_:b_]))
            if lv_ > best or (lv_ == best and nn[a_:b_].sum() > busd):
                best, busd = lv_, float(nn[a_:b_].sum())
    return best, busd, n1


def swings(t, p, lo_t, hi_t, sd):
    """Swing points (minute lows for a long, highs for a short) of the prints in [lo_t, hi_t) with m bars of right context -> (bar start times, levels)."""
    i0, i1 = np.searchsorted(t, lo_t, side="left"), np.searchsorted(t, hi_t, side="left")
    if i1 - i0 < 10:
        return np.zeros(0), np.zeros(0)
    tt, pp = t[i0:i1], p[i0:i1]
    mi = ((tt - lo_t) // 60_000).astype(np.int64)
    nb = int(mi[-1]) + 1
    first = np.r_[0, np.nonzero(np.diff(mi))[0] + 1]
    g = mi[first]
    if sd > 0:
        v = np.full(nb, np.inf)
        v[g] = np.minimum.reduceat(pp, first)
        pad = np.concatenate([np.full(M, np.inf), v, np.full(M, np.inf)])
        mn = np.lib.stride_tricks.sliding_window_view(pad, 2 * M + 1).min(axis=1)
        ok = (v == mn) & np.isfinite(v)
    else:
        v = np.full(nb, -np.inf)
        v[g] = np.maximum.reduceat(pp, first)
        pad = np.concatenate([np.full(M, -np.inf), v, np.full(M, -np.inf)])
        mx = np.lib.stride_tricks.sliding_window_view(pad, 2 * M + 1).max(axis=1)
        ok = (v == mx) & np.isfinite(v)
    ok[max(nb - M, 0):] = False                                     # the last m bars have no right context before the decision second
    idx = np.nonzero(ok)[0]
    return lo_t + idx * 60_000.0, v[idx]


def coin_job(job):
    sym, rows = job                                                 # rows: (idx, t_in, sd, level, unit)
    tp = lv.CoinTape2(sym)
    cache = {}

    def day(d):
        if d not in cache:
            cache[d] = tp.day(d)
            for o in [x for x in cache if x < d - 1]:
                del cache[o]
        return cache[d]
    out = []
    for idx, ti, sd, L, V in sorted(rows, key=lambda r: r[1]):
        us = float(((ti - 4.0) // 1000) * 1000)
        d = int(ti // DAY)
        a, b = day(d - 1), day(d)
        f = dict.fromkeys(FE, np.nan)
        if b is None:
            out.append([idx] + [f[x] for x in FE])
            continue
        if a is None:
            t, p, nv, bu = b[0], b[1] / 1e8, b[2], b[3]
        else:
            t = np.concatenate([a[0], b[0]])
            p = np.concatenate([a[1], b[1]]) / 1e8
            nv = np.concatenate([a[2], b[2]])
            bu = np.concatenate([a[3], b[3]])
        ie = int(np.searchsorted(t, ti, side="right"))
        iu = int(np.searchsorted(t, us, side="left"))
        i1 = int(np.searchsorted(t, ti - 1000, side="left"))
        iu1 = int(np.searchsorted(t, us - 1000, side="left"))
        i3600 = int(np.searchsorted(t, us - 3_600_000, side="left"))
        qs = nv[i3600:iu].sum() / 3600.0 if iu > i3600 else np.nan
        f["q_s60"] = qs
        lvn, usd_, n1 = sweep(t, p, nv, bu, i1, ie, sd)
        f["at_lv"], f["at_usd"] = lvn, usd_
        f["at_burn"] = n1 / qs if qs and qs > 0 else np.nan
        tot = nv[i1:ie].sum()
        f["at_dirshare"] = n1 / tot if tot > 0 else np.nan
        lvn, usd_, n1 = sweep(t, p, nv, bu, iu1, iu, sd)
        f["pre_lv"], f["pre_usd"] = lvn, usd_
        f["pre_burn"] = n1 / qs if qs and qs > 0 else np.nan
        for h in HS:
            st, lev = swings(t, p, us - h * 3_600_000.0, us, sd)
            dist = sd * (L - lev) / V if len(lev) and V > 0 else np.zeros(0)       # > 0: the swing point lies beyond the entry level (below it for a long)
            dist = dist[dist > 0]
            for bb in BS:
                f[f"sw_n{h}h_{int(bb)}V"] = float((dist <= bb).sum())
            f[f"sw_d{h}h"] = float(dist.min()) if len(dist) else np.nan
        out.append([idx] + [f[x] for x in FE])
    return out


def main(run_npz, dst, nproc=6):
    z = np.load(run_npz, allow_pickle=True)
    C, cc, syms = z["C"], list(z["ccols"]), z["syms"]
    ix = {c: i for i, c in enumerate(cc)}
    sel = np.nonzero((C[:, ix["t_in"]] >= MS0) & (C[:, ix["t_in"]] < MS1))[0]
    by = {}
    for i in sel:
        by.setdefault(str(syms[int(C[i, ix["coin"]])]), []).append((int(i), float(C[i, ix["t_in"]]), float(C[i, ix["sd"]]), float(C[i, ix["level"]]), float(C[i, ix["unit"]])))
    jobs = sorted(by.items(), key=lambda kv: -len(kv[1]))
    t0 = time.time()
    res = []
    with mp.Pool(nproc) as pool:
        for k, o in enumerate(pool.imap_unordered(coin_job, jobs, chunksize=1)):
            res.extend(o)
            print(f"{k + 1} / {len(jobs)} {time.time() - t0:.0f} s", flush=True)
    res.sort(key=lambda r: r[0])
    A = np.array(res, dtype=np.float64)
    np.savez_compressed(dst, idx=A[:, 0].astype(np.int64), F=A[:, 1:], cols=np.array(FE))
    print(f"features: fills {len(A)}, coins {len(jobs)}, wall {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 6)
