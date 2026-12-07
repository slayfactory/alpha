#!/usr/bin/env python3
"""TK-943 A (prereg PS-1215): per L2 window — frames every 250 ms after the price reaches L, the «eaten» label (the bid density at
L ± 2 ticks falls to <= 10 % of its peak by taker sells; label = eaten within the next 2 s) and López-normalised book + tape features.

  python3 frames.py <events.jsonl list: rundir:kind,...> <join.csv> <natr.csv> <out.npz> [jobs]

rundir = extract.py output (meta.jsonl + w/*.npz). kind «tfill» = the k5n2 touch fills (trades, window centre = the fill);
kind «touch» = TK-930 held touches (window centre re-centred on the lowest clean print, TK-937). Only windows with status ok.
"""
import csv
import json
import math
import os
import sys
from multiprocessing import Pool

import numpy as np

STEP = 250
X_EAT = 0.10
EAT_FILL = 0.5
HORIZON = 2_000
SCAN = 55_000
WIN = 60_000
FEATS = ["bbL_N", "dmid1_N", "dmid3_N", "dmid10_N", "dmid30_N", "spread_bps", "ZL_norm", "ZL_P", "P_norm", "dZL1_P", "dZL3_P",
         "under_norm", "asks10_norm", "sell1_P", "sell3_P", "sell10_P", "buy1_P", "buy3_P", "buy10_P", "sell3_ns", "buy3_ns",
         "sellL3_P", "ntr3", "rows3_rel", "cancL3_P", "since_arr", "N"]
NATR = {}
WALL_MIN = float(os.environ.get("TK943_WALL", "1"))
HOLD_MS = int(os.environ.get("TK943_HOLD", "0"))


def clean(z):
    m = (z["tr_px"] > 0) & (z["tr_qty"] > 0)
    return z["tr_t"][m], z["tr_px"][m], z["tr_qty"][m], z["tr_bm"][m].astype(bool)


def one(arg):
    rundir, kind, meta = arg
    try:
        return _one(rundir, kind, meta)
    except Exception as ex:  # noqa: BLE001
        return dict(key=(meta["sym"], int(meta["t_in"])), err=repr(ex)), None


def _one(rundir, kind, meta):
    sym, L, tick = meta["sym"], float(meta["L"]), float(meta["tick"])
    zf = np.load(f"{rundir}/w/{sym}-{meta['t']}.npz")
    z = {k: zf[k] for k in zf.files}
    key = (sym, int(meta["t_in"]))
    if "norm5" not in z:
        return dict(key=key, err="no normal"), None
    trt, trp, trq, trbm = clean(z)
    t = int(meta["t"])
    if kind == "touch":  # TK-937 re-centre: the first lowest clean print in the pivot minute
        i = np.where((trt >= meta["t_in"]) & (trt < meta["t_in"] + 60_000))[0]
        if len(i):
            t = int(trt[i[int(np.argmin(trp[i]))]])
    w0, w1 = int(meta["t"]) - WIN, int(meta["t"]) + WIN
    iL = int(round(L / tick))
    lz = trp <= L + 2.5 * tick
    lo = (trt >= (t - 5_000 if kind == "tfill" else w0)) & lz
    arr = int(trt[np.argmax(lo)]) if lo.any() else None
    if arr is None:
        return dict(key=key, err="no arrival"), None
    ns = [float(x) for x in z["normsum"]]
    D = int(meta["D"])
    mt_b, mt_a = ns[0] / (D + 1), ns[1] / (D + 1)
    normL = float(z["norm5"][0, 2])
    nsm = (ns[0] + ns[1]) / 2
    N = NATR.get(key) or NATR.get(sym) or NATR.get("*")
    b = {int(round(p / tick)): q for p, q in zip(z["init_b_px"].tolist(), z["init_b_q"].tolist())}
    a = {int(round(p / tick)): q for p, q in zip(z["init_a_px"].tolist(), z["init_a_q"].tolist())}
    rows = list(zip(z["u_t"].tolist(), z["u_snap"].tolist(), z["u_u"].tolist(), z["u_bid"].tolist(), z["u_px"].tolist(), z["u_qty"].tolist()))
    ri, snap_u = 0, None
    dec_t, dec_v = [], []  # bid $ decreases at L ± 2 ticks (time, $)
    row_t = []
    sell = trbm  # bm = the buyer is the maker -> a taker sell
    usd = trp * trq
    cs_s = np.concatenate([[0.0], np.cumsum(np.where(sell, usd, 0.0))])
    cs_b = np.concatenate([[0.0], np.cumsum(np.where(~sell, usd, 0.0))])
    cs_sL = np.concatenate([[0.0], np.cumsum(np.where(sell & lz, usd, 0.0))])

    def flow(cs, lo_t, hi_t):
        i0, i1 = np.searchsorted(trt, lo_t, "left"), np.searchsorted(trt, hi_t, "left")
        return float(cs[i1] - cs[i0])

    fr = []  # per frame: tau, bb, ba, ZL, P
    P = 0.0
    T_eat = None
    feats, labels_tau = [], []
    hist = {}
    tau = w0 + STEP
    end = min(arr + SCAN, w1 - 500)
    while tau <= end:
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
                    dec_v.append((old - q) * px)
            if q == 0.0:
                side.pop(k, None)
            else:
                side[k] = q
            row_t.append(rt)
            ri += 1
        ZL = sum(b.get(iL + d, 0.0) for d in range(-2, 3)) * L
        P = max(P, ZL)
        if tau >= arr:
            bbk = max(b) if b else None
            bak = min(a) if a else None
            if bbk is None or bak is None:
                break
            bb, ba = bbk * tick, bak * tick
            mid = (bb + ba) / 2
            hist[tau] = (mid, ZL)
            sL10 = flow(cs_sL, tau - 10_000, tau)
            # amendment A2 (PS-1221): the eat check comes before the «price went through» stop (a sweep that eats the wall and goes
            # through L in the same frame was lost); WALL_MIN / HOLD_MS = the standing-wall variant
            if P > 0 and ZL <= X_EAT * P and sL10 >= EAT_FILL * (P - ZL) and P >= WALL_MIN * normL and tau - arr >= HOLD_MS:
                T_eat = tau
                break
            if bbk < iL - 3:
                break
            fr.append((tau, bb, ba, ZL, P))
            # features
            def back(dt_):
                k_ = tau - dt_
                return hist.get(k_ - (k_ - arr) % STEP) if k_ >= arr else None
            f = {}
            f["bbL_N"] = 1e4 * (bb / L - 1) / N
            for s in (1, 3, 10, 30):
                h = back(s * 1000)
                if h is None:  # before arrival: the mid at arrival frame is the oldest kept; use the replay mid then
                    h = hist[min(hist)]
                f[f"dmid{s}_N"] = 1e4 * (mid / h[0] - 1) / N
            f["spread_bps"] = 1e4 * (ba - bb) / mid
            f["ZL_norm"] = ZL / normL if normL > 0 else np.nan
            f["ZL_P"] = ZL / P if P > 0 else np.nan
            f["P_norm"] = P / normL if normL > 0 else np.nan
            for s in (1, 3):
                h = back(s * 1000) or hist[min(hist)]
                f[f"dZL{s}_P"] = (ZL - h[1]) / P if P > 0 else 0.0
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
            rt_ = np.asarray(row_t)
            r3 = float(np.sum(rt_ >= tau - 3000))
            pre = rt_[rt_ < arr]
            base_rate = len(pre) / max((arr - w0) / 3000, 1) if len(pre) else 0.0
            f["rows3_rel"] = r3 / base_rate if base_rate > 0 else np.nan
            dv = sum(v for tt, v in zip(dec_t, dec_v) if tt >= tau - 3000)
            f["cancL3_P"] = max(dv - sL3, 0.0) / Pd
            f["since_arr"] = (tau - arr) / 1000
            f["N"] = N
            feats.append([f[k] for k in FEATS])
            labels_tau.append(tau)
        tau += STEP
    y = [1 if (T_eat is not None and tau_ < T_eat <= tau_ + HORIZON) else 0 for tau_ in labels_tau]
    info = dict(key=key, kind=kind, arr=arr, t_eat=T_eat, n=len(feats), P=P, normL=normL, day=meta["day"])
    if not feats:
        return info, None
    bbs = [x[1] for x in fr]
    return info, (np.array(feats, dtype=np.float32), np.array(y, dtype=np.int8), np.array(labels_tau, dtype=np.int64), np.array(bbs))


def main(spec, join, natr, out, jobs=4):
    for r in csv.DictReader(open(natr)):
        NATR[(r["sym"], int(r["t"]))] = float(r["N"])
    by = {}
    for (s, _), v in list(NATR.items()):
        by.setdefault(s, []).append(v)
    for s, v in by.items():
        NATR[s] = float(np.median(v))
    NATR["*"] = float(np.median(list(v for vs in by.values() for v in vs)))
    want = {(r["sym"], int(r["t_entry"])) for r in csv.DictReader(open(join)) if r["t_fill"] == "1"}
    args = []
    for part in spec.split(","):
        rundir, kind = part.split(":")
        for l in open(f"{rundir}/meta.jsonl"):
            m = json.loads(l)
            if m.get("status") != "ok":
                continue
            if kind == "tfill" and (m["sym"], int(m["t_in"])) not in want:
                continue
            if kind == "touch" and m["ev"] != "touch":
                continue
            args.append((rundir, kind, m))
    if os.environ.get("TK943_LIMIT"):
        args = args[: int(os.environ["TK943_LIMIT"])]
    X, Y, T, BB, EV = [], [], [], [], []
    infos = []
    with Pool(jobs) as p:
        for info, arr_ in p.imap_unordered(one, args, chunksize=4):
            infos.append(info)
            if arr_ is None:
                continue
            j = len(infos) - 1
            X.append(arr_[0]); Y.append(arr_[1]); T.append(arr_[2]); BB.append(arr_[3]); EV.append(np.full(len(arr_[1]), j, np.int32))
    np.savez_compressed(out, X=np.concatenate(X), y=np.concatenate(Y), tau=np.concatenate(T), bb=np.concatenate(BB), ev=np.concatenate(EV),
                        feats=np.array(FEATS))
    with open(out.replace(".npz", "-events.jsonl"), "w") as fo:
        for i in infos:
            fo.write(json.dumps(i, default=str) + "\n")
    ok = [i for i in infos if "err" not in i]
    print(f"events {len(args)} · ok {len(ok)} · eaten {sum(i['t_eat'] is not None for i in ok)} · frames {sum(len(y) for y in Y)} · "
          f"positive frames {int(sum(y.sum() for y in Y))} · errors {len(infos) - len(ok)}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5]) if len(sys.argv) > 5 else 4)
