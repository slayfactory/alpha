#!/usr/bin/env python3
"""TK-954: the pressure-robot park as causal per-frame features on the TK-950 windows (owner 07.12: «добавь в лайт на проверку весь парк
существующих роботов оказывающих давление»).

Every detector we have (TK-935 24 shapes as continuous measures, TK-938 / TK-940 combos, TK-930 walls and spoof pulls, TK-931 liquidation flow,
tape bursts), both book sides, at every 250 ms frame of every TK-950 window (the same grid as `tools/p42/tk950/frames3.py`: τ = w0 + k·250 ms,
k ≥ 1, τ ≤ w1 − 500 ms; here the WHOLE grid, no stop at the eat — the frames are joined to TK-950's by (window, τ)). A frame at τ uses only
book rows and trades with time < τ and liquidations received before τ (no look-ahead). López normalisation: $ ÷ the coin's normal level
(nl = mean of the coin's normal $ per level over the first 20 ticks of the side, TK-935), depth ÷ the coin's mean $ per tick, flows as
shares and rates, distances in bps.

  python3 park.py <rundir:kind,...> <liq dir> <out prefix> [jobs]

kind: tfill = /data/tk943/win, trade / touch = /data/tk930/run (as frames3). Out: <prefix>.npz (X float32, tau, win; feats; win keys),
<prefix>-features.tsv (name, family, source task, definition).
"""
import glob
import json
import os
import sys
from collections import defaultdict, deque
from multiprocessing import Pool

import numpy as np

STEP = 250
WIN = 60_000
EPS = 1e-9
SPAN = 0.04  # dense book ±4 % of L
# TK-940 / TK-938 fixed cuts (outcome-blind pooled percentiles of the blinking-bids share, TK-935 / TK-940 tables)
BLINK_P60 = 0.0191
BLINK_Q75 = 0.0357

FEATS = []  # (name, family, source, definition)


def F(name, fam, src, d):
    FEATS.append((name, fam, src, d))


# book state at τ
for X in (5, 15, 50):
    F(f"wb{X}_r", "walls", "TK-930/935/940", f"biggest single bid level within {X} bps under the best bid ÷ the coin's normal level at its tick distance")
    F(f"wa{X}_r", "walls", "TK-930/935", f"biggest single ask level within {X} bps over the best ask ÷ normal at its distance")
F("wb_r", "walls", "TK-935 S2 (Wb)", "biggest bid level between L + 3 ticks and the best bid ÷ normal at its distance")
F("wb_bps", "walls", "TK-935 S2 (Wb)", "its distance under the best bid, bps")
F("bmax_r", "walls", "TK-935 (Bmax)", "biggest bid level within 1 % under the best bid ÷ normal")
F("bmax_bps", "walls", "TK-935 (Bmax)", "its distance, bps")
F("amax_r", "walls", "TK-935 S5 (Amax)", "biggest ask level within 1 % over the best ask ÷ normal")
F("amax_bps", "walls", "TK-935 S5 (Amax)", "its distance, bps")
F("zb_m", "depth", "TK-935 S1", "bids between L + 3 ticks and the best bid ÷ the coin's mean $ per tick × ticks")
F("zu_m", "depth", "TK-935 S4", "bids from L − 3 ticks down to L − 60 bps ÷ mean normal")
F("za_m", "depth", "TK-935 S3", "asks within 50 bps over the best ask ÷ mean normal")
for X in (10, 50):
    F(f"db{X}_m", "depth", "TK-935", f"bids within {X} bps under the best bid ÷ mean normal")
    F(f"da{X}_m", "depth", "TK-935", f"asks within {X} bps over the best ask ÷ mean normal")
    F(f"imb{X}", "queue", "TK-935 S16/S17", f"(bids − asks) ÷ (bids + asks), $ within {X} bps of the best")
F("bbq", "queue", "TK-935 S16/S17", "best-bid queue $ ÷ nl")
F("baq", "queue", "TK-935 S16/S17", "best-ask queue $ ÷ nl")
F("imb1", "queue", "TK-935 S16/S17", "best-queue imbalance (bid − ask) ÷ (bid + ask)")
F("imb1_10", "queue", "TK-935 S16/S17", "best-queue imbalance, mean of the 1-s samples over the last 10 s")
F("za_g30", "depth", "TK-935 S3", "asks within 50 bps now ÷ 30 s ago (asks stacking onto the price)")
F("zu_g30", "depth", "TK-935 S6", "bids under L now ÷ 30 s ago (bids under L pulled)")
F("zb_g10", "depth", "TK-935 S1", "bids between the price and L now ÷ 10 s ago")
F("bb_d10", "tape", "TK-935", "best bid change over 10 s, bps")
# flows (book rows matched to trades, TK-935 pressure accounting)
ZONES = ("bnear", "bL", "bunder", "anear", "aabove")
KINDS = ("add", "cancel", "fill", "refill", "blink")
for z in ZONES:
    for k in KINDS:
        for w in (10, 30):
            F(f"{k}_{z}_{w}", {"blink": "blink", "refill": "iceberg"}.get(k, "flow"), "TK-935 pressure",
              f"{k} $ in zone {z} over the last {w} s ÷ nl")
F("blink_bids", "blink", "TK-935 S9 / TK-938", "blink cycles on bids (near, L, under) ÷ book rows, last 30 s")
F("blink_asks", "blink", "TK-935 S10", "blink cycles on asks ÷ book rows, last 30 s")
F("blink_bids10", "blink", "TK-935 S9", "the same over 10 s")
F("blink_asks10", "blink", "TK-935 S10", "the same over 10 s")
F("refill_bids", "iceberg", "TK-935 S11", "refill ÷ fill on bids near + at L, last 30 s")
F("refill_asks", "iceberg", "TK-935 S12", "refill ÷ fill on asks near, last 30 s")
F("ladder_b30", "layering", "TK-935 S14", "bid ladders (≥ 3 levels within 10 ticks, each add ≥ 2 nl within 5 s) completed in the last 30 s")
F("ladder_a30", "layering", "TK-935 S13", "ask ladders completed in the last 30 s")
F("ladder_b10", "layering", "TK-935 S14", "bid ladders, last 10 s")
F("ladder_a10", "layering", "TK-935 S13", "ask ladders, last 10 s")
F("rate_ratio", "stuffing", "TK-935 S15", "book rows per s over the last 10 s ÷ over [−60, −10) s")
F("rate1_ratio", "stuffing", "TK-935 S15", "book rows per s over the last 1 s ÷ over [−60, −10) s")
F("bid_cancel_add", "spoof", "TK-935 S19", "bids near + at L: cancelled ÷ added $, last 30 s")
F("ask_cancel_add", "spoof", "TK-935 S19 (asks)", "asks near: cancelled ÷ added $, last 30 s")
for sd in ("b", "a"):
    for w in (10, 30):
        F(f"pull_{sd}{w}", "spoof", "TK-930 spoof pulls", f"{'bid' if sd == 'b' else 'ask'} levels ≥ 5 × normal cancelled without a fill within 1 % of the best, $ ÷ nl, last {w} s")
        F(f"pulln_{sd}{w}", "spoof", "TK-930 spoof pulls", f"count of such pulls, last {w} s")
# tape
for w in (1, 10, 60):
    F(f"sell{w}", "tape", "TK-935 S7/S18", f"taker sells $ ÷ nl, last {w} s")
    F(f"buy{w}", "tape", "TK-935 S7/S18", f"taker buys $ ÷ nl, last {w} s")
F("sell_burst", "tape", "TK-935 S7 / TK-938", "taker sells last 10 s ÷ (sells over [−60, −10) s ÷ 5)")
F("buy_burst", "tape", "TK-935 S7 (buys)", "taker buys last 10 s ÷ (buys over [−60, −10) s ÷ 5)")
F("s7", "tape", "TK-935 S7", "flag: sells 10 s ≥ 3 × base and ≥ 2 × buys 10 s")
F("maxs1", "tape", "TK-935 (burst)", "largest 1-s taker-sell $ in the last 10 s ÷ nl")
F("maxb1", "tape", "TK-935 (burst)", "largest 1-s taker-buy $ in the last 10 s ÷ nl")
F("ntr_ratio", "tape", "TK-950", "trades in the last 10 s ÷ (trades over [−60, −10) s ÷ 5)")
F("absorb10", "absorb", "TK-935 S8", "share of the last 10 s taker sells in seconds whose best bid did not move down")
F("sell_vs_buy10", "tape", "TK-935 S7", "sells ÷ (sells + buys), last 10 s")
# combos
F("comboA", "combo", "TK-940 variant A", "flag: wall ≥ 5 × within 5 bps under the best bid (between L and the price) + blink_bids ≥ 0,0191 + sell_burst < 5")
F("combo938", "combo", "TK-938 S2 & ¬S7 & S9", "flag: wall ≥ 5 × within 15 bps + blink_bids ≥ 0,0357 + no S7")
F("comboA_s", "combo", "TK-940 score", "min(wb_r ÷ 5, blink_bids ÷ 0,0191) if the wall is within 5 bps, else 0")
F("park_wall_blink", "combo", "TK-938 S2 + S9 core", "wb15_r × blink_bids")
# liquidations (TK-931; received clock)
for sd, nm in (("L", "long (forced sells)"), ("S", "short (forced buys)")):
    for w in (10, 60, 900):
        F(f"liq{sd}{w}", "liq", "TK-931", f"the coin's {nm} liquidations $ ÷ nl, last {w} s")
    for w in (60, 900):
        F(f"mliq{sd}{w}", "liq", "TK-931 (market)", f"all coins' {nm} liquidations, log10(1 + $), last {w} s")
NAMES = [f[0] for f in FEATS]
IDX = {n: i for i, n in enumerate(NAMES)}
LIQ = None  # sym -> (recv_ms, notional, long?) ; "*" -> market
LIQ_HOURS = set()


def one(arg):
    try:
        return _one(*arg)
    except Exception as ex:  # noqa: BLE001
        return (arg[1], arg[2]["sym"], int(arg[2]["t_in"])), None, repr(ex)


def zone_of(bid, k, ibb, iba, iL, lo_near_b, hi_near_a, hi_above_a, lo_under):
    if bid:
        if abs(k - iL) <= 2:
            return 0 + 1  # bL
        if ibb is not None and lo_near_b <= k <= ibb:
            return 0  # bnear
        if lo_under <= k <= iL - 3:
            return 2  # bunder
        return -1
    if iba is None or k < iba:
        return -1
    if k <= hi_near_a:
        return 3
    if k <= hi_above_a:
        return 4
    return -1


# TK-968: the TK-935 unit variants for the 24 shape flags (S1 / S3 / S4 in the per-distance normal unit, S2m / S5m in the mean unit)
EXTRA = [("zb_n", "depth", "TK-935 S1", "bids between L + 3 ticks and the best bid ÷ Σ of the coin's per-distance normals over those ticks"),
         ("zu_n", "depth", "TK-935 S4", "bids from L − 3 ticks down to L − 60 bps ÷ Σ per-distance normals"),
         ("za_n", "depth", "TK-935 S3", "asks within 50 bps over the best ask ÷ Σ per-distance normals"),
         ("wbm_r", "walls", "TK-935 S2m", "biggest bid level between L + 3 ticks and the best bid ÷ the coin's mean $ per tick"),
         ("wbm_bps", "walls", "TK-935 S2m", "its distance under the best bid, bps"),
         ("amm_r", "walls", "TK-935 S5m", "biggest ask level within 1 % over the best ask ÷ the coin's mean $ per tick"),
         ("amm_bps", "walls", "TK-935 S5m", "its distance, bps")]
XN = [e[0] for e in EXTRA]


def _one(rundir, kind, meta):
    key = (kind, meta["sym"], int(meta["t_in"]))
    zf = np.load(f"{rundir}/w/{meta['sym']}-{meta['t']}.npz")
    z = {k: zf[k] for k in zf.files}
    t = int(meta["t"])
    return compute(z, meta, key, t - WIN, t + WIN)


def compute(z, meta, key, w0, w1, extra=False):
    """frames τ = w0 + k·250 ms (k ≥ 1, τ ≤ w1 − 500) of the window dict z (TK-930 format, its init book at w0); extra = + the EXTRA columns."""
    sym, L, tick = meta["sym"], float(meta["L"]), float(meta["tick"])
    if "norm1" not in z or "normsum" not in z:
        return key, None, "no normal"
    m = (z["tr_px"] > 0) & (z["tr_qty"] > 0)  # TK-937 zero-price filter
    trt, trp, trq, sell = z["tr_t"][m], z["tr_px"][m], z["tr_qty"][m], z["tr_bm"][m].astype(bool)
    D = int(meta["D"])
    n1 = z["norm1"].astype(np.float64)
    Dn = n1.shape[1] - 1
    nlb, nla = float(np.mean(n1[0, :20])), float(np.mean(n1[1, :20]))
    if nlb <= 0 or nla <= 0:
        return key, None, "no normal"
    mt_b, mt_a = float(z["normsum"][0]) / (D + 1), float(z["normsum"][1]) / (D + 1)
    iL = int(round(L / tick))
    k0 = int(round(L * (1 - SPAN) / tick))
    n = int(round(L * (1 + SPAN) / tick)) - k0 + 1
    bq, aq = np.zeros(n), np.zeros(n)
    px = (k0 + np.arange(n)) * tick
    with np.errstate(divide="ignore"):
        inv_b = np.where(n1[0] > 0, 1.0 / n1[0], 0.0)
        inv_a = np.where(n1[1] > 0, 1.0 / n1[1], 0.0)

    def put(arr, k, q):
        i = k - k0
        if 0 <= i < n:
            arr[i] = q

    for p, q in zip(z["init_b_px"].tolist(), z["init_b_q"].tolist()):
        put(bq, int(round(p / tick)), q)
    for p, q in zip(z["init_a_px"].tolist(), z["init_a_q"].tolist()):
        put(aq, int(round(p / tick)), q)

    def best_b():
        nz = np.flatnonzero(bq)
        return int(nz[-1]) if len(nz) else None

    def best_a():
        nz = np.flatnonzero(aq)
        return int(nz[0]) if len(nz) else None
    ibb, iba = best_b(), best_a()  # dense indices
    ut, us, uu, ub, up, uqq = (z[k].tolist() for k in ("u_t", "u_snap", "u_u", "u_bid", "u_px", "u_qty"))
    trt_l, trp_l, trq_l, sell_l = trt.tolist(), trp.tolist(), trq.tolist(), sell.tolist()
    nU, nT = len(ut), len(trt_l)
    ev = defaultdict(list)  # series -> [(ms, value)]
    traded = defaultdict(float)
    fills_t = defaultdict(list)
    pend = {}
    big_adds = {True: deque(), False: deque()}
    snap_u = None
    iLd = iL - k0
    lo_under_d = int(round(L * (1 - 0.006) / tick)) - k0
    taus = list(range(w0 + STEP, w1 - 500 + 1, STEP))
    NT = len(taus)
    X = np.full((NT, len(NAMES)), np.nan, np.float32)
    XE = np.full((NT, len(XN)), np.nan, np.float32) if extra else None
    bb_hist = np.full(NT, np.nan)
    za_h, zu_h, zb_h, imb_h = (np.full(NT, np.nan) for _ in range(4))
    i = j = 0
    ZN = ("bnear", "bL", "bunder", "anear", "aabove")

    def walls(arr, ib, side, nX):
        """max level ratio ÷ normal at its distance within nX ticks from the best (index ib) on side 0 bid / 1 ask; -> (ratio, dist ticks)."""
        inv = inv_b if side == 0 else inv_a
        if side == 0:
            lo = max(ib - nX, 0)
            seg = arr[lo:ib + 1][::-1]
            pp = px[lo:ib + 1][::-1]
        else:
            hi = min(ib + nX, n - 1)
            seg = arr[ib:hi + 1]
            pp = px[ib:hi + 1]
        if not len(seg):
            return np.nan, np.nan
        d = np.arange(len(seg))
        r = seg * pp * inv[np.minimum(d, Dn)] * (d <= Dn)
        a = int(np.argmax(r))
        return (float(r[a]), float(a)) if r[a] > 0 else (0.0, np.nan)

    for fi, tau in enumerate(taus):
        # ---- advance the replay to τ (rows and trades with time < τ) ----
        while True:
            take_tr = j < nT and trt_l[j] < tau and (i >= nU or trt_l[j] <= ut[i])
            if take_tr:
                kk = int(round(trp_l[j] / tick))
                traded[(sell_l[j], kk)] += trq_l[j]  # seller-taker prints hit the bid
                j += 1
                continue
            if i >= nU or ut[i] >= tau:
                break
            T, sn, u, bid, p, q = ut[i], us[i], uu[i], ub[i], up[i], uqq[i]
            i += 1
            kk = int(round(p / tick))
            d_ = kk - k0
            arr = bq if bid else aq
            if sn:
                if snap_u != u:
                    bq[:] = 0.0
                    aq[:] = 0.0
                    snap_u = u
                    traded.clear()
                    pend.clear()
                if 0 <= d_ < n:
                    arr[d_] = q
                ibb, iba = best_b(), best_a()
                continue
            snap_u = None
            if not 0 <= d_ < n:
                continue
            old = arr[d_]
            arr[d_] = q
            if bid:
                if q > 0 and (ibb is None or d_ > ibb):
                    ibb = d_
                elif q == 0.0 and d_ == ibb:
                    ibb = best_b()
            else:
                if q > 0 and (iba is None or d_ < iba):
                    iba = d_
                elif q == 0.0 and d_ == iba:
                    iba = best_a()
            ev["rows"].append((T, 1.0))
            lo_near_b = int(np.floor((ibb + k0) * (1 - 0.002))) - k0 if ibb is not None else 10**9
            hi_near_a = int(np.ceil((iba + k0) * 1.002)) - k0 if iba is not None else -1
            hi_above_a = int(np.ceil((iba + k0) * 1.005)) - k0 if iba is not None else -1
            zn = zone_of(bid, d_, ibb, iba, iLd, lo_near_b, hi_near_a, hi_above_a, lo_under_d)
            nl = nlb if bid else nla
            dq = q - old
            kq = (bool(bid), kk)
            tq = traded.pop(kq, 0.0)
            zs = ZN[zn] if zn >= 0 else None
            if dq < 0:
                fill = min(-dq, tq)
                canc = -dq - fill
                if fill > 0:
                    fills_t[kq].append((T, fill))
                    pend.pop(kq, None)
                if zs:
                    if fill > 0:
                        ev[f"fill_{zs}"].append((T, fill * p / nl))
                    if canc > 0:
                        ev[f"cancel_{zs}"].append((T, canc * p / nl))
                if canc > 0 and kq in pend:
                    t0, a_usd = pend[kq]
                    if T - t0 <= 3_000 and canc * p >= 0.5 * a_usd:
                        if zs:
                            ev[f"blink_{zs}"].append((T, a_usd / nl))
                            ev[f"blinkn_{'b' if bid else 'a'}"].append((T, 1.0))
                        pend.pop(kq, None)
                # spoof pull: a level ≥ 5 × its normal cancelled with no fill, within 1 % of the best
                if canc > 0 and fill == 0:
                    ib_ = ibb if bid else iba
                    if ib_ is not None:
                        dist = (ib_ - d_) if bid else (d_ - ib_)
                        if 0 <= dist <= Dn and old * p * (inv_b if bid else inv_a)[dist] >= 5 and p >= (ib_ + k0) * tick * 0.99 - EPS and p <= (ib_ + k0) * tick * 1.01 + EPS:
                            ev[f"pull_{'b' if bid else 'a'}"].append((T, canc * p / nl))
            elif dq > 0:
                a_usd = dq * p
                if zs:
                    ev[f"add_{zs}"].append((T, a_usd / nl))
                rec = [x for x in fills_t.get(kq, []) if T - x[0] <= 1_000]
                fills_t[kq] = rec
                if rec and zs:
                    ev[f"refill_{zs}"].append((T, min(dq, sum(x[1] for x in rec)) * p / nl))
                if a_usd >= nl:
                    pend[kq] = (T, a_usd)
                if a_usd >= 2 * nl:
                    dqd = big_adds[bool(bid)]
                    while dqd and T - dqd[0][0] > 5_000:
                        dqd.popleft()
                    dqd.append((T, kk, False))
                    near = [e for e in dqd if not e[2] and abs(e[1] - kk) <= 10]
                    if len({e[1] for e in near}) >= 3:
                        ev[f"ladder_{'b' if bid else 'a'}"].append((T, 1.0))
                        for e_i in range(len(dqd)):
                            e = dqd[e_i]
                            if not e[2] and abs(e[1] - kk) <= 10:
                                dqd[e_i] = (e[0], e[1], True)
        # ---- book state at τ ----
        if ibb is None or iba is None:
            continue
        x = X[fi]
        bbp, bap = px[ibb], px[iba]
        bb_hist[fi] = bbp
        for Xb in (5, 15, 50):
            nX_b = int(bbp * Xb * 1e-4 / tick)
            x[IDX[f"wb{Xb}_r"]] = walls(bq, ibb, 0, nX_b)[0]
            x[IDX[f"wa{Xb}_r"]] = walls(aq, iba, 1, int(bap * Xb * 1e-4 / tick))[0]
        # Wb: between L + 3 ticks and the best bid
        if ibb >= iLd + 3:
            r_, d_ = walls(bq, ibb, 0, ibb - (iLd + 3))
            x[IDX["wb_r"]] = r_
            x[IDX["wb_bps"]] = 1e4 * d_ * tick / bbp if np.isfinite(d_) else np.nan
        else:
            x[IDX["wb_r"]] = 0.0
        r_, d_ = walls(bq, ibb, 0, int(bbp * 0.01 / tick))
        x[IDX["bmax_r"]], x[IDX["bmax_bps"]] = r_, (1e4 * d_ * tick / bbp if np.isfinite(d_) else np.nan)
        r_, d_ = walls(aq, iba, 1, int(bap * 0.01 / tick))
        x[IDX["amax_r"]], x[IDX["amax_bps"]] = r_, (1e4 * d_ * tick / bap if np.isfinite(d_) else np.nan)
        if ibb >= iLd + 3:
            seg = slice(iLd + 3, ibb + 1)
            zb = float((bq[seg] * px[seg]).sum()) / max(mt_b * (ibb - iLd - 2), EPS)
        else:
            zb = 0.0
        seg = slice(max(lo_under_d, 0), max(iLd - 2, 0))
        zu = float((bq[seg] * px[seg]).sum()) / max(mt_b * max(iLd - 2 - lo_under_d, 1), EPS)
        nza = int(bap * 0.005 / tick)
        seg = slice(iba, min(iba + nza, n - 1) + 1)
        za = float((aq[seg] * px[seg]).sum()) / max(mt_a * (nza + 1), EPS)
        x[IDX["zb_m"]], x[IDX["zu_m"]], x[IDX["za_m"]] = zb, zu, za
        if extra:
            xe = XE[fi]
            dn = np.arange(n)

            def nsum(seg, ib, ask):
                d = np.minimum(np.abs(dn[seg] - ib), Dn)
                return float((n1[1 if ask else 0][d]).sum())
            if ibb >= iLd + 3:
                seg = slice(iLd + 3, ibb + 1)
                xe[0] = float((bq[seg] * px[seg]).sum()) / max(nsum(seg, ibb, False), EPS)
                v = bq[seg] * px[seg] / max(mt_b, EPS)
                a_ = int(np.argmax(v[::-1]))
                xe[3] = float(v[::-1][a_])
                xe[4] = 1e4 * a_ * tick / bbp if xe[3] > 0 else np.nan
            else:
                xe[0] = xe[3] = 0.0
            seg = slice(max(lo_under_d, 0), max(iLd - 2, 0))
            xe[1] = float((bq[seg] * px[seg]).sum()) / max(nsum(seg, ibb, False), EPS)
            seg = slice(iba, min(iba + nza, n - 1) + 1)
            xe[2] = float((aq[seg] * px[seg]).sum()) / max(nsum(seg, iba, True), EPS)
            seg = slice(iba, min(iba + int(bap * 0.01 / tick), n - 1) + 1)
            v = aq[seg] * px[seg] / max(mt_a, EPS)
            a_ = int(np.argmax(v)) if len(v) else 0
            xe[5] = float(v[a_]) if len(v) else np.nan
            xe[6] = 1e4 * a_ * tick / bap if len(v) and v[a_] > 0 else np.nan
        zb_h[fi], zu_h[fi], za_h[fi] = zb, zu, za
        for Xb in (10, 50):
            nb_ = int(bbp * Xb * 1e-4 / tick)
            na_ = int(bap * Xb * 1e-4 / tick)
            sb = slice(max(ibb - nb_, 0), ibb + 1)
            sa = slice(iba, min(iba + na_, n - 1) + 1)
            db = float((bq[sb] * px[sb]).sum())
            da = float((aq[sa] * px[sa]).sum())
            x[IDX[f"db{Xb}_m"]] = db / max(mt_b * (nb_ + 1), EPS)
            x[IDX[f"da{Xb}_m"]] = da / max(mt_a * (na_ + 1), EPS)
            x[IDX[f"imb{Xb}"]] = (db - da) / (db + da) if db + da > 0 else 0.0
        qb, qa = bq[ibb] * bbp, aq[iba] * bap
        x[IDX["bbq"]], x[IDX["baq"]] = qb / nlb, qa / nla
        x[IDX["imb1"]] = imb_h[fi] = (qb - qa) / (qb + qa) if qb + qa > 0 else 0.0

    # ---- flows over windows, vectorised ----
    tau_a = np.array(taus, np.int64)

    def roll(name, w_ms, lag=0):
        e = ev.get(name)
        if not e:
            return np.zeros(NT)
        tt = np.array([a for a, _ in e], np.int64)
        cs = np.concatenate([[0.0], np.cumsum([b for _, b in e])])
        hi = np.searchsorted(tt, tau_a - lag, "left")
        lo = np.searchsorted(tt, tau_a - lag - w_ms, "left")
        return cs[hi] - cs[lo]
    for zs in ZONES:
        for k in KINDS:
            for w in (10, 30):
                X[:, IDX[f"{k}_{zs}_{w}"]] = roll(f"{k}_{zs}", w * 1000)
    rows30, rows10 = roll("rows", 30_000), roll("rows", 10_000)
    with np.errstate(divide="ignore", invalid="ignore"):
        X[:, IDX["blink_bids"]] = np.where(rows30 > 0, roll("blinkn_b", 30_000) / rows30, np.nan)
        X[:, IDX["blink_asks"]] = np.where(rows30 > 0, roll("blinkn_a", 30_000) / rows30, np.nan)
        X[:, IDX["blink_bids10"]] = np.where(rows10 > 0, roll("blinkn_b", 10_000) / rows10, np.nan)
        X[:, IDX["blink_asks10"]] = np.where(rows10 > 0, roll("blinkn_a", 10_000) / rows10, np.nan)
        fb = roll("fill_bnear", 30_000) + roll("fill_bL", 30_000)
        rb = roll("refill_bnear", 30_000) + roll("refill_bL", 30_000)
        X[:, IDX["refill_bids"]] = np.where(fb > 0, rb / fb, 0.0)
        fa = roll("fill_anear", 30_000)
        X[:, IDX["refill_asks"]] = np.where(fa > 0, roll("refill_anear", 30_000) / fa, 0.0)
        for sd in ("b", "a"):
            for w in (10, 30):
                X[:, IDX[f"ladder_{sd}{w}"]] = roll(f"ladder_{sd}", w * 1000)
                X[:, IDX[f"pull_{sd}{w}"]] = roll(f"pull_{sd}", w * 1000)
                e = ev.get(f"pull_{sd}")
                if e:
                    tt = np.array([a for a, _ in e], np.int64)
                    X[:, IDX[f"pulln_{sd}{w}"]] = np.searchsorted(tt, tau_a, "left") - np.searchsorted(tt, tau_a - w * 1000, "left")
                else:
                    X[:, IDX[f"pulln_{sd}{w}"]] = 0.0
        base_rows = roll("rows", 50_000, 10_000) / 50.0
        X[:, IDX["rate_ratio"]] = np.where(base_rows > 0, rows10 / 10.0 / base_rows, np.nan)
        X[:, IDX["rate1_ratio"]] = np.where(base_rows > 0, roll("rows", 1000) / base_rows, np.nan)
        cb = roll("cancel_bnear", 30_000) + roll("cancel_bL", 30_000)
        ab = roll("add_bnear", 30_000) + roll("add_bL", 30_000)
        X[:, IDX["bid_cancel_add"]] = np.where(ab > 0, cb / np.maximum(ab, EPS), np.where(cb > 0, 10.0, 1.0))
        ca, aa = roll("cancel_anear", 30_000), roll("add_anear", 30_000)
        X[:, IDX["ask_cancel_add"]] = np.where(aa > 0, ca / np.maximum(aa, EPS), np.where(ca > 0, 10.0, 1.0))
        # tape
        usd = trp * trq
        cs_s = np.concatenate([[0.0], np.cumsum(np.where(sell, usd, 0.0))])
        cs_b = np.concatenate([[0.0], np.cumsum(np.where(~sell, usd, 0.0))])

        def fl(cs, w, lag=0):
            return cs[np.searchsorted(trt, tau_a - lag, "left")] - cs[np.searchsorted(trt, tau_a - lag - w, "left")]
        for w in (1, 10, 60):
            X[:, IDX[f"sell{w}"]] = fl(cs_s, w * 1000) / nlb
            X[:, IDX[f"buy{w}"]] = fl(cs_b, w * 1000) / nla
        s10, b10 = fl(cs_s, 10_000), fl(cs_b, 10_000)
        sbase, bbase = fl(cs_s, 50_000, 10_000) / 5, fl(cs_b, 50_000, 10_000) / 5
        X[:, IDX["sell_burst"]] = np.where(sbase > 0, s10 / np.maximum(sbase, EPS), np.where(s10 > 0, 10.0, 0.0))
        X[:, IDX["buy_burst"]] = np.where(bbase > 0, b10 / np.maximum(bbase, EPS), np.where(b10 > 0, 10.0, 0.0))
        X[:, IDX["s7"]] = ((s10 >= 3 * sbase) & (s10 >= 2 * b10) & (s10 > 0)).astype(np.float32)
        X[:, IDX["sell_vs_buy10"]] = np.where(s10 + b10 > 0, s10 / (s10 + b10), 0.5)
        cnt = np.arange(len(trt) + 1, dtype=np.float64)
        n10 = fl(cnt, 10_000)
        nb_ = fl(cnt, 50_000, 10_000) / 5
        X[:, IDX["ntr_ratio"]] = np.where(nb_ > 0, n10 / np.maximum(nb_, EPS), np.where(n10 > 0, 10.0, 0.0))
        # per-second (aligned to τ) sells / buys of the last 10 s, the best bid at the 1-s frame boundaries
        sec = np.stack([fl(cs_s, 1000, 1000 * k) for k in range(10)])  # k = 0 the last second
        secb = np.stack([fl(cs_b, 1000, 1000 * k) for k in range(10)])
        X[:, IDX["maxs1"]] = sec.max(0) / nlb
        X[:, IDX["maxb1"]] = secb.max(0) / nla
        ab_num = np.zeros(NT)
        for k in range(10):
            a_end = np.arange(NT) - 4 * k  # frame index of τ − k s
            a_beg = a_end - 4
            ok = a_beg >= 0
            e_ = np.where(ok, bb_hist[np.clip(a_end, 0, NT - 1)], np.nan)
            b_ = np.where(ok, bb_hist[np.clip(a_beg, 0, NT - 1)], np.nan)
            held = np.nan_to_num(e_, nan=-1) >= np.nan_to_num(b_, nan=np.inf)
            ab_num += np.where(held, sec[k], 0.0)
        tot = sec.sum(0)
        X[:, IDX["absorb10"]] = np.where(tot > 0, ab_num / np.maximum(tot, EPS), np.nan)

        def lagv(h, k):
            o = np.full(NT, np.nan)
            o[k:] = h[:-k] if k else h
            return o
        X[:, IDX["za_g30"]] = za_h / lagv(za_h, 120)
        X[:, IDX["zu_g30"]] = zu_h / lagv(zu_h, 120)
        X[:, IDX["zb_g10"]] = zb_h / lagv(zb_h, 40)
        X[:, IDX["bb_d10"]] = 1e4 * (bb_hist / lagv(bb_hist, 40) - 1)
        im = np.zeros(NT)
        cn = np.zeros(NT)
        for k in range(10):
            v = lagv(imb_h, 4 * k)
            im += np.nan_to_num(v)
            cn += np.isfinite(v)
        X[:, IDX["imb1_10"]] = np.where(cn > 0, im / np.maximum(cn, 1), np.nan)
        # combos (fixed cuts)
        wbr, wbb, blb, sbu = (X[:, IDX[k]].astype(float) for k in ("wb_r", "wb_bps", "blink_bids", "sell_burst"))
        nwall5 = (wbr >= 5) & (np.nan_to_num(wbb, nan=1e9) <= 5)
        X[:, IDX["comboA"]] = (nwall5 & (np.nan_to_num(blb) >= BLINK_P60) & (sbu < 5)).astype(np.float32)
        nwall15 = (wbr >= 5) & (np.nan_to_num(wbb, nan=1e9) <= 15)
        X[:, IDX["combo938"]] = (nwall15 & (np.nan_to_num(blb) >= BLINK_Q75) & (X[:, IDX["s7"]] < 0.5)).astype(np.float32)
        X[:, IDX["comboA_s"]] = np.where(np.nan_to_num(wbb, nan=1e9) <= 5, np.minimum(wbr / 5, np.nan_to_num(blb) / BLINK_P60), 0.0)
        X[:, IDX["park_wall_blink"]] = np.nan_to_num(X[:, IDX["wb15_r"]].astype(float)) * np.nan_to_num(blb)
        # liquidations (received clock); hours without a liquidation file -> NaN
        cov = np.array([all(h in LIQ_HOURS for h in {(tt - 900_000) // 3_600_000, (tt - 1) // 3_600_000}) for tt in taus])
        for who, nm, nrm, ws in ((sym, "liq", (nlb, nla), (10, 60, 900)), ("*", "mliq", None, (60, 900))):
            d = LIQ.get(who)
            for sd, lng in (("L", True), ("S", False)):
                for w in ws:
                    if d is None:
                        v = np.zeros(NT)
                    else:
                        rt, nt, lg = d
                        cs = np.concatenate([[0.0], np.cumsum(np.where(lg == lng, nt, 0.0))])
                        v = cs[np.searchsorted(rt, tau_a, "left")] - cs[np.searchsorted(rt, tau_a - w * 1000, "left")]
                    v = v / (nrm[0] if lng else nrm[1]) if nrm else np.log10(1 + v)
                    X[:, IDX[f"{nm}{sd}{w}"]] = np.where(cov, v, np.nan)
    if extra:
        return key, (tau_a, X, XE), None
    return key, (tau_a, X), None


def load_liq(ldir, syms):
    import pyarrow.parquet as pq
    per = defaultdict(list)
    mk = []
    files = sorted(glob.glob(f"{ldir}/all/*.parquet"))
    import datetime as dt
    for f in files:
        h = os.path.basename(f)[:-8]
        hh = int(dt.datetime.strptime(h, "%Y-%m-%d_%H").replace(tzinfo=dt.timezone.utc).timestamp() // 3600)
        LIQ_HOURS.add(hh)
        t = pq.read_table(f, columns=["sym", "side", "recv_ms", "notional"]).to_pydict()
        for s, sd, r, nt in zip(t["sym"], t["side"], t["recv_ms"], t["notional"]):
            lg = sd == "SELL"
            mk.append((r, nt, lg))
            if s in syms:
                per[s].append((r, nt, lg))
    out = {}
    for s, v in list(per.items()) + [("*", mk)]:
        v.sort()
        out[s] = (np.array([x[0] for x in v], np.int64), np.array([x[1] for x in v], float), np.array([x[2] for x in v], bool))
    return out


def main(spec, ldir, out, jobs=6):
    args = []
    for part in spec.split(","):
        rundir, kind = part.split(":")
        for l in open(f"{rundir}/meta.jsonl"):
            m = json.loads(l)
            if m.get("status") == "ok" and m["ev"] == kind:
                args.append((rundir, kind, m))
    if os.environ.get("TK954_LIMIT"):
        args = args[: int(os.environ["TK954_LIMIT"])]
    syms = {a[2]["sym"] for a in args}
    global LIQ
    LIQ = load_liq(ldir, syms)
    liq = LIQ
    print(f"windows {len(args)} · liq coins {len(liq) - 1} · market rows {len(liq['*'][0])} · hours {len(LIQ_HOURS)}", flush=True)
    keys, Xs, Ts, Ws, errs = [], [], [], [], []
    with Pool(jobs) as p:  # fork: LIQ / LIQ_HOURS inherited
        for key, res, err in p.imap_unordered(one, args, chunksize=2):
            if res is None:
                errs.append((key, err))
                continue
            w = len(keys)
            keys.append(key)
            Ts.append(res[0])
            Xs.append(res[1])
            Ws.append(np.full(len(res[0]), w, np.int32))
    np.savez_compressed(f"{out}.npz", X=np.concatenate(Xs), tau=np.concatenate(Ts), win=np.concatenate(Ws), feats=np.array(NAMES),
                        keys=np.array([f"{k}|{s}|{t}" for k, s, t in keys]))
    with open(f"{out}-features.tsv", "w") as fo:
        fo.write("name\tfamily\tsource\tdefinition\n")
        for f in FEATS:
            fo.write("\t".join(f) + "\n")
    with open(f"{out}-errors.txt", "w") as fo:
        for k, e in errs:
            fo.write(f"{k}\t{e}\n")
    print(f"ok {len(keys)} · errors {len(errs)} · frames {sum(len(t) for t in Ts)} · features {len(NAMES)}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 6)
