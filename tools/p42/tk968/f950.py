#!/usr/bin/env python3
"""TK-968: the TK-950 frame features (`tools/p42/tk950/frames3.py` FEATS, same definitions) and the eat events on an arbitrary frame range of a
continuous TK-955 window. Differences from frames3 (PS-1267): the wall peak P and the arrival are counted from `p_from` (anchor − 3 min), the
loop does not stop at the eat or at the price going through L (the park frames continue to the exit), variant (c) p99 is not computed, N is
given by the caller (the coin's median NATR proxy for every setup).

  compute(z, meta, w0, f_hi, p_from, N) -> (X (n, 28) float32, taus int64, info dict)
z: the TK-930 window dict (init book at w0, rows / trades after); frames τ = w0 + k·250 ms, k ≥ 1, τ ≤ f_hi.
"""
import bisect

import numpy as np

STEP = 250
EAT_FILL = 0.5
XS = (0.10, 0.01)
FEATS = ["bbL_N", "dmid1_N", "dmid3_N", "dmid10_N", "dmid30_N", "spread_bps", "ZL_norm", "ZL_P", "P_norm", "dZL1_P", "dZL3_P",
         "under_norm", "asks10_norm", "sell1_P", "sell3_P", "sell10_P", "buy1_P", "buy3_P", "buy10_P", "sell3_ns", "buy3_ns",
         "sellL3_P", "ntr3", "rows3_rel", "cancL3_P", "since_arr", "N", "arrived"]


def compute(z, meta, w0, f_hi, p_from, N):
    L, tick = float(meta["L"]), float(meta["tick"])
    m = (z["tr_px"] > 0) & (z["tr_qty"] > 0)  # TK-937 zero-price filter
    trt, trp, trq, sell = z["tr_t"][m], z["tr_px"][m], z["tr_qty"][m], z["tr_bm"][m].astype(bool)
    iL = int(round(L / tick))
    lz = trp <= L + 2.5 * tick
    lo = (trt >= p_from) & lz
    arr = int(trt[np.argmax(lo)]) if lo.any() else None
    ns = [float(x) for x in z["normsum"]]
    D = int(meta["D"])
    mt_b, mt_a = ns[0] / (D + 1), ns[1] / (D + 1)
    normL = float(z["norm5"][0, 2])
    nsm = (ns[0] + ns[1]) / 2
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

    P = 0.0
    T_eat = {x: None for x in XS}
    T_thru = None
    feats, taus = [], []
    hist = {}
    tau = w0 + STEP
    lo_k = int(round(L * (1 - 30e-4) / tick))
    while tau <= f_hi:
        while ri < len(rows) and rows[ri][0] < tau:
            rt, sn, u, bid, px, q = rows[ri]
            if sn:
                if snap_u != u:
                    b, a, snap_u = {}, {}, u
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
            ri += 1
        ZL = sum(b.get(iL + d, 0.0) for d in range(-2, 3)) * L
        if tau >= p_from:
            P = max(P, ZL)
        if not b or not a:
            feats.append([np.nan] * len(FEATS))
            taus.append(tau)
            tau += STEP
            continue
        bbk_ = max(b)
        bak = min(a)
        bb, ba = bbk_ * tick, bak * tick
        mid = (bb + ba) / 2
        hist[tau] = (mid, ZL)
        sL10 = flow(cs_sL, tau - 10_000, tau)
        if tau >= p_from:
            for x in XS:
                if T_eat[x] is None and P > 0 and ZL <= x * P and sL10 >= EAT_FILL * (P - ZL) and P >= normL:
                    T_eat[x] = tau
            if T_thru is None and bbk_ < iL - 3:
                T_thru = tau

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
        tau += STEP
    info = dict(arr=arr, t_eat10=T_eat[0.10], t_eat01=T_eat[0.01], t_thru=T_thru, P=P, normL=normL)
    return np.array(feats, np.float32).reshape(-1, len(FEATS)), np.array(taus, np.int64), info
