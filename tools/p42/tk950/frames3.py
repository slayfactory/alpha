#!/usr/bin/env python3
"""TK-950 A3 (prereg PS-1225): frames every 250 ms over the WHOLE ±60 s window (the approach before the price reaches L included),
the A2a eat rule at two thresholds (≤ 10 % and ≤ 1 % of the peak), the p99 eligibility of variant (c), TK-943 features + `arrived`,
and per-window pricing paths (replay best bid changes, clean taker-sell prints).

  python3 frames3.py <rundir:kind,...> <natr.csv> <out prefix> [jobs]

kind: tfill = /data/tk943/win (touch fills), trade = /data/tk930/run base-trade windows, touch = /data/tk930/run held touches.
Out: <prefix>.npz (frames), <prefix>-events.jsonl (per window), <prefix>-paths.npz (pricing paths, keyed by window index).
"""
import bisect
import json
import os
import sys
from multiprocessing import Pool

import numpy as np

STEP = 250
WIN = 60_000
EAT_FILL = 0.5
XS = (0.10, 0.01)
BAND = 0.03
FEATS = ["bbL_N", "dmid1_N", "dmid3_N", "dmid10_N", "dmid30_N", "spread_bps", "ZL_norm", "ZL_P", "P_norm", "dZL1_P", "dZL3_P",
         "under_norm", "asks10_norm", "sell1_P", "sell3_P", "sell10_P", "buy1_P", "buy3_P", "buy10_P", "sell3_ns", "buy3_ns",
         "sellL3_P", "ntr3", "rows3_rel", "cancL3_P", "since_arr", "N", "arrived"]
NATR = {}


def one(arg):
    try:
        return _one(*arg)
    except Exception as ex:  # noqa: BLE001
        return dict(key=(arg[2]["sym"], int(arg[2]["t_in"])), kind=arg[1], err=repr(ex)), None


def _one(rundir, kind, meta):
    sym, L, tick = meta["sym"], float(meta["L"]), float(meta["tick"])
    zf = np.load(f"{rundir}/w/{sym}-{meta['t']}.npz")
    z = {k: zf[k] for k in zf.files}
    key = (sym, int(meta["t_in"]))
    if "norm5" not in z:
        return dict(key=key, kind=kind, err="no normal"), None
    m = (z["tr_px"] > 0) & (z["tr_qty"] > 0)  # TK-937 zero-price filter
    trt, trp, trq, sell = z["tr_t"][m], z["tr_px"][m], z["tr_qty"][m], z["tr_bm"][m].astype(bool)
    t = int(meta["t"])
    w0, w1 = t - WIN, t + WIN
    iL = int(round(L / tick))
    lz = trp <= L + 2.5 * tick
    lo = (trt >= w0) & lz
    arr = int(trt[np.argmax(lo)]) if lo.any() else None
    ns = [float(x) for x in z["normsum"]]
    D = int(meta["D"])
    mt_b, mt_a = ns[0] / (D + 1), ns[1] / (D + 1)
    normL = float(z["norm5"][0, 2])
    nsm = (ns[0] + ns[1]) / 2
    N = NATR.get(key) or NATR.get(sym) or NATR.get("*")
    b = {int(round(p / tick)): q for p, q in zip(z["init_b_px"].tolist(), z["init_b_q"].tolist())}
    a = {int(round(p / tick)): q for p, q in zip(z["init_a_px"].tolist(), z["init_a_q"].tolist())}
    ut = z["u_t"]
    rows = list(zip(ut.tolist(), z["u_snap"].tolist(), z["u_u"].tolist(), z["u_bid"].tolist(), z["u_px"].tolist(), z["u_qty"].tolist()))
    ri, snap_u = 0, None
    dec_t, dec_cs = [], [0.0]
    usd = trp * trq
    cs_s = np.concatenate([[0.0], np.cumsum(np.where(sell, usd, 0.0))])
    cs_b = np.concatenate([[0.0], np.cumsum(np.where(~sell, usd, 0.0))])
    cs_sL = np.concatenate([[0.0], np.cumsum(np.where(sell & lz, usd, 0.0))])

    def flow(cs, lo_t, hi_t):
        i0, i1 = np.searchsorted(trt, lo_t, "left"), np.searchsorted(trt, hi_t, "left")
        return float(cs[i1] - cs[i0])

    bbk = max(b) if b else None
    bid_t, bid_k = [w0], [bbk if bbk is not None else -1]
    P = 0.0
    T_eat = {x: None for x in XS}
    T_thru = None
    samples, q99 = [], None
    lo_band, hi_band = int(round(L * (1 - BAND) / tick)), int(round(L * (1 + BAND) / tick))
    feats, taus, bbs, elig = [], [], [], []
    hist = {}
    tau = w0 + STEP
    end = w1 - 500
    while tau <= end:
        while ri < len(rows) and rows[ri][0] < tau:
            rt, sn, u, bid, px, q = rows[ri]
            if sn:
                if snap_u != u:
                    b, a, snap_u = {}, {}, u
                    bbk = None
            else:
                snap_u = None
            k = int(round(px / tick))
            side = b if bid else a
            if bid and abs(k - iL) <= 2:
                old = side.get(k, 0.0)
                if q < old:
                    dec_t.append(rt)
                    dec_cs.append(dec_cs[-1] + (old - q) * px)
            if q == 0.0:
                side.pop(k, None)
            else:
                side[k] = q
            if bid:
                nb = bbk
                if q > 0 and (bbk is None or k > bbk):
                    nb = k
                elif q == 0.0 and k == bbk:
                    nb = max(b) if b else None
                if nb != bbk or sn:
                    bbk = nb if not sn else (max(b) if b else None)
                    bid_t.append(rt)
                    bid_k.append(bbk if bbk is not None else -1)
            ri += 1
        ZL = sum(b.get(iL + d, 0.0) for d in range(-2, 3)) * L
        P = max(P, ZL)
        if (tau - w0) % 1000 == 0 and b:  # variant (c): the coin's bid book 5-level $ sums within ±3 % of L, sampled every 1 s
            ks = [k for k in b if lo_band <= k <= hi_band]
            if ks:
                k0 = min(ks) - 2
                dense = np.zeros(max(ks) - k0 + 3)
                for k in ks:
                    dense[k - k0] = b[k] * k * tick
                w5 = np.convolve(dense, np.ones(5), "same")
                samples.extend(w5[np.array(ks) - k0].tolist())
                q99 = float(np.percentile(samples, 99))
        if not b or not a:
            tau += STEP
            continue
        bbk_ = max(b)
        bak = min(a)
        bb, ba = bbk_ * tick, bak * tick
        mid = (bb + ba) / 2
        hist[tau] = (mid, ZL)
        sL10 = flow(cs_sL, tau - 10_000, tau)
        for x in XS:
            if T_eat[x] is None and P > 0 and ZL <= x * P and sL10 >= EAT_FILL * (P - ZL) and P >= normL:
                T_eat[x] = tau
        if bbk_ < iL - 3:
            T_thru = tau
            break
        if T_eat[XS[-1]] is not None:
            break

        def back(dt_):
            return hist.get(tau - dt_) or hist[min(hist)]
        f = {}
        f["bbL_N"] = 1e4 * (bb / L - 1) / N
        for s in (1, 3, 10, 30):
            f[f"dmid{s}_N"] = 1e4 * (mid / back(s * 1000)[0] - 1) / N
        f["spread_bps"] = 1e4 * (ba - bb) / mid
        f["ZL_norm"] = ZL / normL if normL > 0 else np.nan
        f["ZL_P"] = ZL / P if P > 0 else np.nan
        f["P_norm"] = P / normL if normL > 0 else np.nan
        for s in (1, 3):
            f[f"dZL{s}_P"] = (ZL - back(s * 1000)[1]) / P if P > 0 else 0.0
        lo_k = int(round(L * (1 - 30e-4) / tick))
        f["under_norm"] = sum(b.get(k, 0.0) for k in range(lo_k, iL - 2)) * L / max(mt_b * max(iL - 3 - lo_k, 1), 1e-9)
        hi_k = int(round(ba * (1 + 10e-4) / tick))
        f["asks10_norm"] = sum(a.get(k, 0.0) for k in range(bak, hi_k + 1)) * ba / max(mt_a * (hi_k - bak + 1), 1e-9)
        Pd = P if P > 0 else np.nan
        for s in (1, 3, 10):
            f[f"sell{s}_P"] = flow(cs_s, tau - s * 1000, tau) / Pd
            f[f"buy{s}_P"] = flow(cs_b, tau - s * 1000, tau) / Pd
        f["sell3_ns"] = flow(cs_s, tau - 3000, tau) / nsm if nsm > 0 else np.nan
        f["buy3_ns"] = flow(cs_b, tau - 3000, tau) / nsm if nsm > 0 else np.nan
        sL3 = flow(cs_sL, tau - 3000, tau)
        f["sellL3_P"] = sL3 / Pd
        f["ntr3"] = float(np.searchsorted(trt, tau) - np.searchsorted(trt, tau - 3000))
        r3 = float(np.searchsorted(ut, tau) - np.searchsorted(ut, tau - 3000))
        pre = float(np.searchsorted(ut, tau - 3000) - np.searchsorted(ut, w0))
        rate = pre / ((tau - 3000 - w0) / 3000) if tau - 3000 - w0 >= 3000 else 0.0
        f["rows3_rel"] = r3 / rate if rate > 0 else np.nan
        i3 = bisect.bisect_left(dec_t, tau - 3000)
        dv = dec_cs[-1] - dec_cs[i3]
        f["cancL3_P"] = max(dv - sL3, 0.0) / Pd
        arrived = arr is not None and tau >= arr
        f["since_arr"] = (tau - arr) / 1000 if arrived else 0.0
        f["arrived"] = 1.0 if arrived else 0.0
        f["N"] = N
        feats.append([f[k] for k in FEATS])
        taus.append(tau)
        bbs.append(bb)
        elig.append(q99 is not None and P >= q99)
        tau += STEP
    info = dict(key=key, kind=kind, day=meta["day"], t=t, L=L, tick=tick, arr=arr, t_eat10=T_eat[0.10], t_eat01=T_eat[0.01], t_thru=T_thru,
                P=P, normL=normL, q99=q99, n=len(feats))
    sm = sell
    paths = dict(bid_t=np.array(bid_t, np.int64), bid_px=np.array(bid_k, np.float64) * tick, s_t=trt[sm].astype(np.int64), s_px=trp[sm].astype(np.float64))
    if not feats:
        return info, (None, paths)
    return info, ((np.array(feats, np.float32), np.array(taus, np.int64), np.array(bbs), np.array(elig, bool)), paths)


def main(spec, natr, out, jobs=6):
    import csv
    for r in csv.DictReader(open(natr)):
        NATR[(r["sym"], int(r["t"]))] = float(r["N"])
    by = {}
    for (s, _), v in list(NATR.items()):
        by.setdefault(s, []).append(v)
    for s, v in by.items():
        NATR[s] = float(np.median(v))
    NATR["*"] = float(np.median([v for vs in by.values() for v in vs]))
    args = []
    for part in spec.split(","):
        rundir, kind = part.split(":")
        ev = {"tfill": "tfill", "trade": "trade", "touch": "touch"}[kind]
        for l in open(f"{rundir}/meta.jsonl"):
            m = json.loads(l)
            if m.get("status") == "ok" and m["ev"] == ev:
                args.append((rundir, kind, m))
    if os.environ.get("TK950_LIMIT"):
        args = args[: int(os.environ["TK950_LIMIT"])]
    X, T, BB, EL, EV, infos, P = [], [], [], [], [], [], {}
    with Pool(jobs) as p:
        for info, res in p.imap_unordered(one, args, chunksize=4):
            j = len(infos)
            infos.append(info)
            if res is None:
                continue
            fr, paths = res
            for k, v in paths.items():
                P[f"{j}_{k}"] = v
            if fr is None:
                continue
            X.append(fr[0]); T.append(fr[1]); BB.append(fr[2]); EL.append(fr[3]); EV.append(np.full(len(fr[1]), j, np.int32))
    np.savez_compressed(f"{out}.npz", X=np.concatenate(X), tau=np.concatenate(T), bb=np.concatenate(BB), elig=np.concatenate(EL),
                        ev=np.concatenate(EV), feats=np.array(FEATS))
    np.savez_compressed(f"{out}-paths.npz", **P)
    with open(f"{out}-events.jsonl", "w") as fo:
        for i in infos:
            fo.write(json.dumps(i, default=str) + "\n")
    ok = [i for i in infos if "err" not in i]
    print(f"windows {len(args)} · ok {len(ok)} · eaten10 {sum(i['t_eat10'] is not None for i in ok)} · eaten01 {sum(i['t_eat01'] is not None for i in ok)} · "
          f"frames {sum(len(x) for x in T)} · errors {len(infos) - len(ok)}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 6)
