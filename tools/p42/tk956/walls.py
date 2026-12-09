#!/usr/bin/env python3
"""TK-956 pass 2: every big wall on both sides of the book (within ±1,5 % of mid), its eat label (the TK-950 rule) and frames on the
approach with causal features.

  python3 walls.py <store dir> <out dir> [workers=6] [--only SYM] [--limit N] [--follow <pass-1 unit>] [--mem-gb G]

Per coin-day (store from extract.py), the replay runs on dense integer-tick arrays over the day's band, on a 250-ms grid τ (rows with
t < τ applied):
  normal    per side, per distance d (ticks from the best, 0 … D = 1,5 % of mid): W5[d] = $ of the 5 levels centred at d; sampled every 2 s;
            Normal5[d] = the median over the samples in [τ − 60 min, τ − 60 s] (the TK-930 normal), refreshed every 5 min (causal).
  wall      every 1 s: a local maximum (±2 ticks) with W5[d] ≥ K × max(Normal5[d], Normal5[2] / 4) opens an episode at its tick c
            (none open within ±2 ticks on that side). ZL = $ of the 5 levels c ± 2, P = the running peak of ZL.
  eat       (TK-950) ZL ≤ x·P and the taker flow into the wall (sells for a bid wall, buys for an ask wall) at prices c ± 2 over the last
            10 s ≥ 0,5·(P − ZL): x = 0,10 → t_eat10, x = 0,01 → t_eat01. Cancel = ZL ≤ 0,1·P without that flow; through = the near best
            beyond c by > 3 ticks; out = |c − mid| > 1,5 %. An episode ends at cancel / through / out, or at t_eat01 / 60 s after t_eat10.
            Episodes are checked every 1 s, and every 250 ms while the near best is within 60 bps of c.
  approach  the near best within 30 bps of c (from 3 ticks beyond it): frames every 250 ms while within 5 bps or 3 ticks, every 2 s otherwise.
  engine    the replay / detection / episode loop is one numba kernel (`kernel`); the features are vectorised after it.
  clean     a step is skipped when the book is unverified (extract meta unv), crossed / empty, |mid − R| > 30 bps (the band guarantee), or a
            trade-id hole touches [τ − 30 s, τ + 3 s]; an episode with its eat / cancel moment in such a span is marked dirty.
Out: <out>/<sym>/<day>.npz (X float32 frames × FEATS, M = [episode id, τ, dist ticks]), <out>/episodes.jsonl (dk_end = distance at the
end), <out>/days.jsonl.
"""
import json
import os
import sys
import time
from multiprocessing import Pool

import numpy as np
from numba import njit

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pack  # noqa: E402
from extract import H, WARM, ms  # noqa: E402

K = 3.0
STEP = 250
NORM_WIN = 60 * 60_000
NORM_GAP = 60_000
NORM_EVERY = 5 * 60_000
SAMPLE_EVERY = 2000
BAND = 0.015
ZONE_BPS = 30.0
FINE_BPS = 5.0
FINE_TICKS = 3
WATCH_BPS = 60.0
EAT_FILL = 0.5
POST = 60_000
OFF5 = np.arange(-2, 3)
FAMILY = {}
FEATS = []


def fam(name, names):
    for f in names:
        FEATS.append(f)
        FAMILY[f] = name


# TK-950 family (side-normalised: «tow» = toward the wall — sells for a bid wall, buys for an ask wall; «aga» = the other side)
fam("tk950", ["dist_N", "dmid1_N", "dmid3_N", "dmid10_N", "dmid30_N", "spread_bps", "ZL_norm", "ZL_P", "P_norm", "dZL1_P", "dZL3_P",
              "beyond_norm", "opp10_norm", "tow1_P", "tow3_P", "tow10_P", "aga1_P", "aga3_P", "aga10_P", "tow3_ns", "aga3_ns", "towL3_P", "ntr3",
              "rows3_rel", "cancL3_P", "since_arr", "arrived", "N"])
fam("depth", ["near10_m", "opp10_m", "near50_m", "opp50_m", "imb10", "imb50", "between_m"])
fam("queue", ["nearq", "oppq", "imb1"])
fam("tape", ["tow60_nl", "aga60_nl", "tow_burst", "aga_burst", "maxtow1_nl", "ntr_ratio", "tow_share10"])
fam("wallflow", ["add10_P", "dec10_P", "canc10_P", "fill10_P", "add30_P", "canc30_P"])
fam("context", ["dist_ticks", "dist_bps", "age_s", "P_open_norm", "nwalls_same50", "oppwall50_r", "towL1_P", "side_ask"])
FI = {f: i for i, f in enumerate(FEATS)}
EPS = 1e-9
# per-frame raw state recorded in the loop (the features are built from it after the loop)
RAW = ["g", "ep", "ask", "distk", "dist_bps", "zl", "P", "nrm", "nl", "nl_opp", "ns", "spread_bps", "mid", "beyond", "w30", "opp10", "o10",
       "near10", "opp10s", "w10", "near50", "opp50", "w50", "between", "nearq", "oppq", "oppwall", "nwalls", "age_s", "P_open_norm", "c"]
RI = {f: i for i, f in enumerate(RAW)}
NRAW = len(RAW)


# episode table columns (float64; -1 = none)
E_ASK, E_C, E_T0, E_P, E_POPEN, E_NORM, E_T10, E_T01, E_WHY, E_TEND, E_ARR, E_FZ, E_NFR, E_DIRTY, E_DKEND = range(15)
NE = 15
WHY = {0: None, 1: "cancel", 2: "through", 3: "out", 4: "eaten", 5: "open_end"}
NST = 6  # stats: steps, skipped_bad, skipped_far, skipped_book, sec_checked, open_overflow


@njit(cache=True)
def _grow2(a, n):
    if n < a.shape[0]:
        return a
    b = np.empty((a.shape[0] * 2, a.shape[1]), a.dtype)
    b[: a.shape[0]] = a
    return b


@njit(cache=True)
def _grow1(a, n):
    if n < a.shape[0]:
        return a
    b = np.empty(a.shape[0] * 2, a.dtype)
    b[: a.shape[0]] = a
    return b


@njit(cache=True)
def _find_bb(Q, start):
    k = min(start, Q.shape[0] - 1)
    while k >= 0:
        if Q[k] != 0.0:
            return k
        k -= 1
    return -1


@njit(cache=True)
def _find_ba(Q, start):
    k = max(start, 0)
    while k < Q.shape[0]:
        if Q[k] != 0.0:
            return k
        k += 1
    return -1


@njit(cache=True)
def _profile(Q, px, best, D, ask, vbuf, out):
    """out[d] = $ of the 5 levels centred d ticks from the best (d = 0 … D)."""
    vbuf[:] = 0.0
    if ask:
        hi = min(best + D + 3, Q.shape[0])
        for x in range(hi - best):
            vbuf[2 + x] = Q[best + x] * px[best + x]
    else:
        lo = max(best - D - 2, 0)
        for x in range(best - lo + 1):
            vbuf[2 + x] = Q[best - x] * px[best - x]
    for d in range(D + 1):
        out[d] = vbuf[d] + vbuf[d + 1] + vbuf[d + 2] + vbuf[d + 3] + vbuf[d + 4]


@njit(cache=True)
def _flow(tr_t, tr_k, tr_usd, tr_sell, ask, ci, a, b):
    """$ of taker trades into the wall (buys for an ask wall, sells for a bid wall) at ci ± 2 ticks, times in [a, b)."""
    i0 = np.searchsorted(tr_t, a)
    i1 = np.searchsorted(tr_t, b)
    s = 0.0
    for q in range(i0, i1):
        if abs(tr_k[q] - ci) <= 2 and tr_sell[q] != ask:
            s += tr_usd[q]
    return s


@njit(cache=True)
def _sum_px(Q, px, a, b):
    a = max(a, 0)
    b = min(b, Q.shape[0])
    s = 0.0
    for k in range(a, b):
        s += Q[k] * px[k]
    return s


@njit(cache=True)
def kernel(taus, t_frames, bt, bk, bq, bbid, rs, at, alo, ahi, px, tick, k0, kmin, bad_g, tr_t, tr_k, tr_usd, tr_sell, detect,
           f_ask, f_c, f_t, Kp, fine_bps, fine_ticks, fw0, fw1):
    ng = taus.shape[0]
    nk = px.shape[0]
    QB = np.zeros(nk)
    QA = np.zeros(nk)
    mid_h = np.full(ng, np.nan)
    rows_h = np.zeros(ng, np.int64)
    stats = np.zeros(NST, np.int64)
    n = bt.shape[0]
    na = at.shape[0]
    i = 0
    j = 0
    best_b = -1
    best_a = -1
    D = -1
    RING = NORM_WIN // SAMPLE_EVERY + 40
    samp = np.zeros((2, 1, 1), np.float32)
    samp_t = np.full((2, RING), -1, np.int64)
    samp_n = np.zeros(2, np.int64)
    M5 = np.zeros((2, 1))
    has = np.zeros(2, np.bool_)
    nl_side = np.full(2, np.nan)
    ns_side = np.full(2, np.nan)
    norm_t = -1
    vbuf = np.zeros(8)
    wbuf = np.zeros((2, 1))
    tmpc = np.zeros(1)
    OC = 1
    oid = np.zeros((2, OC), np.int64)
    oc = np.zeros((2, OC), np.int64)
    no = np.zeros(2, np.int64)
    nw_c = np.zeros((2, 1), np.int64)
    nw_n = np.zeros(2, np.int64)
    oppwall = np.zeros(2)
    tw_dk = np.zeros(1, np.int64)
    tw_db = np.zeros(1)
    tw_w = np.zeros(1, np.bool_)
    keep = np.zeros(1, np.bool_)
    EP = np.full((1024, NE), -1.0)
    nep = 0
    FR = np.zeros((4096, NRAW))
    nfr = 0
    HE = np.zeros(8192, np.int64)
    HT = np.zeros(8192, np.int64)
    HZ = np.zeros(8192)
    nh = 0
    nf = f_t.shape[0]
    fi = 0
    for g in range(ng):
        tau = taus[g]
        fw = fw0 <= tau <= fw1  # step 2b: forced-frame window (−1, −1 = off)
        while True:
            if j < na and at[j] < tau and (i >= n or at[j] <= bt[i]):
                lo = alo[j]
                hi = ahi[j]
                if lo > 0:
                    QB[:lo] = 0.0
                    QA[:lo] = 0.0
                QB[hi + 1:] = 0.0
                QA[hi + 1:] = 0.0
                if best_b >= 0 and not (lo <= best_b <= hi):
                    best_b = _find_bb(QB, hi)
                if best_a >= 0 and not (lo <= best_a <= hi):
                    best_a = _find_ba(QA, lo)
                j += 1
                continue
            if i >= n or bt[i] >= tau:
                break
            if rs[i]:
                QB[:] = 0.0
                QA[:] = 0.0
                best_b = -1
                best_a = -1
            k = bk[i]
            q = bq[i]
            if bbid[i]:
                QB[k] = q
                if q > 0:
                    if best_b < 0 or k > best_b:
                        best_b = k
                elif k == best_b:
                    best_b = _find_bb(QB, k)
            else:
                QA[k] = q
                if q > 0:
                    if best_a < 0 or k < best_a:
                        best_a = k
                elif k == best_a:
                    best_a = _find_ba(QA, k)
            i += 1
        rows_h[g] = i
        stats[0] += 1
        if best_b < 0 or best_a < 0 or best_b >= best_a:
            stats[3] += 1
            continue
        bbp = px[best_b]
        bap = px[best_a]
        mid = (bbp + bap) / 2
        mid_h[g] = mid
        if j > 0:
            Rk = (alo[j - 1] + ahi[j - 1]) / 2
            if abs(Rk - (best_b + best_a) / 2) > 0.003 * (Rk + kmin + k0):
                stats[2] += 1
                continue
        if bad_g[g]:
            stats[1] += 1
            continue
        if D < 0:
            D = max(int(np.ceil(BAND * mid / tick)), 6)
            vbuf = np.zeros(D + 7)
            wbuf = np.zeros((2, D + 1))
            tmpc = np.zeros(RING)
            samp = np.zeros((2, RING, D + 1), np.float32)
            M5 = np.zeros((2, D + 1))
            OC = 4 * D + 256
            oid = np.zeros((2, OC), np.int64)
            oc = np.zeros((2, OC), np.int64)
            nw_c = np.zeros((2, D + 1), np.int64)
            tw_dk = np.zeros(OC, np.int64)
            tw_db = np.zeros(OC)
            tw_w = np.zeros(OC, np.bool_)
            keep = np.zeros(OC, np.bool_)
        sec = tau % 1000 == 0
        if tau % SAMPLE_EVERY == 0:
            for s in range(2):
                r = samp_n[s] % RING
                _profile(QA if s == 1 else QB, px, best_a if s == 1 else best_b, D, s == 1, vbuf, wbuf[s])
                for d in range(D + 1):
                    samp[s, r, d] = wbuf[s, d]
                samp_t[s, r] = tau
                samp_n[s] += 1
        if norm_t < 0 or tau - norm_t >= NORM_EVERY:
            for s in range(2):
                cnt = 0
                for r in range(RING):
                    if samp_t[s, r] >= tau - NORM_WIN and samp_t[s, r] <= tau - NORM_GAP:
                        cnt += 1
                if cnt >= 300:
                    for d in range(D + 1):
                        c_ = 0
                        for r in range(RING):
                            if samp_t[s, r] >= tau - NORM_WIN and samp_t[s, r] <= tau - NORM_GAP:
                                tmpc[c_] = samp[s, r, d]
                                c_ += 1
                        M5[s, d] = np.median(tmpc[:c_])
                    m20 = min(20, D + 1)
                    nl_side[s] = M5[s, :m20].mean() / 5 + EPS
                    ns_side[s] = M5[s, ::5].sum() + EPS
                    has[s] = True
                else:
                    has[s] = False
            norm_t = tau
        if not (has[0] and has[1]):
            continue
        if sec:
            stats[4] += 1
            w50s = int(np.ceil(50e-4 * mid / tick))
            lim = min(D + 1, w50s + 1)
            for s in range(2):
                ask = s == 1
                w5 = wbuf[s]
                _profile(QA if ask else QB, px, best_a if ask else best_b, D, ask, vbuf, w5)
                m2 = M5[s, min(2, D)] / 4 + EPS
                omax = -np.inf
                nw_n[s] = 0
                for d in range(D + 1):
                    thr = Kp * max(M5[s, d], m2)
                    if d < lim:
                        rr = Kp * w5[d] / thr
                        if rr > omax:
                            omax = rr
                    if w5[d] >= thr:
                        mx = w5[d]
                        for d2 in range(max(d - 2, 0), min(d + 3, D + 1)):
                            if w5[d2] > mx:
                                mx = w5[d2]
                        if w5[d] >= mx:
                            cabs = best_a + d if ask else best_b - d
                            nw_c[s, nw_n[s]] = cabs
                            nw_n[s] += 1
                            if detect:
                                near_open = False
                                for q in range(no[s]):
                                    if abs(oc[s, q] - cabs) <= 2:
                                        near_open = True
                                        break
                                if near_open:
                                    continue
                                if no[s] >= OC:
                                    stats[5] += 1
                                    continue
                                EP = _grow2(EP, nep)
                                EP[nep] = -1.0
                                EP[nep, E_ASK] = s
                                EP[nep, E_C] = cabs
                                EP[nep, E_T0] = tau
                                EP[nep, E_P] = w5[d]
                                EP[nep, E_POPEN] = w5[d]
                                EP[nep, E_NORM] = thr / Kp
                                EP[nep, E_WHY] = 0
                                EP[nep, E_NFR] = 0
                                EP[nep, E_DIRTY] = 0
                                EP[nep, E_DKEND] = np.nan
                                oid[s, no[s]] = nep
                                oc[s, no[s]] = cabs
                                no[s] += 1
                                nep += 1
                oppwall[s] = omax
        while not detect and fi < nf and f_t[fi] <= tau:
            s = 1 if f_ask[fi] else 0
            ci = f_c[fi] - k0 - kmin
            fi += 1
            if not (0 <= ci < nk) or no[s] >= OC:
                continue
            Qs = QA if s == 1 else QB
            z = _sum_px(Qs, px, ci - 2, ci + 3)
            d = (ci - best_a) if s == 1 else (best_b - ci)
            nm = max(M5[s, min(max(d, 0), D)], M5[s, min(2, D)] / 4 + EPS)
            EP = _grow2(EP, nep)
            EP[nep] = -1.0
            EP[nep, E_ASK] = s
            EP[nep, E_C] = ci
            EP[nep, E_T0] = tau
            EP[nep, E_P] = z
            EP[nep, E_POPEN] = z
            EP[nep, E_NORM] = nm
            EP[nep, E_WHY] = 0
            EP[nep, E_NFR] = 0
            EP[nep, E_DIRTY] = 0
            EP[nep, E_DKEND] = np.nan
            oid[s, no[s]] = nep
            oc[s, no[s]] = ci
            no[s] += 1
            nep += 1
        for s in range(2):
            if no[s] == 0:
                continue
            ask = s == 1
            Qs = QA if ask else QB
            near = best_a if ask else best_b
            anyw = False
            for q in range(no[s]):
                c = oc[s, q]
                dk = (c - near) if ask else (near - c)
                tw_dk[q] = dk
                tw_db[q] = dk * tick / px[c] * 1e4
                tw_w[q] = dk >= -3 and tw_db[q] <= WATCH_BPS
                anyw |= tw_w[q]
            if not sec and not anyw and not fw:
                continue
            ndrop = 0
            for q in range(no[s]):
                keep[q] = True
                upd = sec or tw_w[q]
                if not upd and not fw:
                    continue
                e = oid[s, q]
                cc = oc[s, q]
                z = 0.0
                for o in range(-2, 3):
                    kk = min(max(cc + o, 0), nk - 1)
                    z += Qs[kk] * px[kk]
                if upd and z > EP[e, E_P]:
                    EP[e, E_P] = z
                P = EP[e, E_P]
                dk = tw_dk[q]
                db = tw_db[q]
                if upd:  # step 2b (amendment 15): a frame-window-only step does not update the episode state
                    if tw_w[q]:
                        HE = _grow1(HE, nh)
                        HT = _grow1(HT, nh)
                        HZ = _grow1(HZ, nh)
                        HE[nh] = e
                        HT[nh] = tau
                        HZ[nh] = z
                        nh += 1
                    if EP[e, E_ARR] < 0 and dk <= 2:
                        EP[e, E_ARR] = tau
                    end = 0
                    if EP[e, E_T10] < 0 and z <= 0.10 * P:
                        f10 = _flow(tr_t, tr_k, tr_usd, tr_sell, ask, cc, tau - 10_000, tau)
                        g0 = np.searchsorted(taus, tau - 10_000)
                        if bad_g[g0: g + 1].any():
                            EP[e, E_DIRTY] = 1
                        if f10 >= EAT_FILL * (P - z):
                            EP[e, E_T10] = tau
                        else:
                            end = 1
                    if EP[e, E_T10] >= 0 and EP[e, E_T01] < 0 and z <= 0.01 * P:
                        if _flow(tr_t, tr_k, tr_usd, tr_sell, ask, cc, tau - 10_000, tau) >= EAT_FILL * (P - z):
                            EP[e, E_T01] = tau
                    if end == 0:
                        if dk < -3:
                            end = 2
                        elif abs(px[cc] / mid - 1) > BAND:
                            end = 3
                        elif EP[e, E_T10] >= 0 and (tau - EP[e, E_T10] >= POST or EP[e, E_T01] >= 0):
                            end = 4
                    if end != 0 and detect:  # a forced episode (step 2) is never ended: frames over the whole setup
                        EP[e, E_WHY] = end
                        EP[e, E_TEND] = tau
                        EP[e, E_DKEND] = dk
                        keep[q] = False
                        ndrop += 1
                        continue
                if not fw and (EP[e, E_DIRTY] > 0 or tau < t_frames or not (-3 <= dk and db <= ZONE_BPS)):
                    continue
                if not fw and db > fine_bps and dk > fine_ticks and tau % 2000 != 0:
                    continue
                if EP[e, E_FZ] < 0:
                    EP[e, E_FZ] = tau
                dd = min(max(dk, 0), D)
                nrm = max(M5[s, dd], M5[s, min(2, D)] / 4 + EPS)
                w30 = max(int(np.rint(30e-4 * px[cc] / tick)), 4)
                o10 = max(int(np.rint(10e-4 * mid / tick)), 1)
                w50 = max(int(np.rint(50e-4 * mid / tick)), 1)
                if ask:
                    beyond = _sum_px(QA, px, cc + 3, cc + 3 + w30)
                    opp10 = _sum_px(QB, px, best_b - o10, best_b + 1)
                    btw = _sum_px(QA, px, best_a, max(cc - 2, best_a))
                else:
                    beyond = _sum_px(QB, px, cc - 2 - w30, max(cc - 2, 0))
                    opp10 = _sum_px(QA, px, best_a, best_a + o10 + 1)
                    btw = _sum_px(QB, px, cc + 3, best_b + 1)
                sb10 = _sum_px(QB, px, best_b - o10, best_b + 1)
                sa10 = _sum_px(QA, px, best_a, best_a + o10 + 1)
                sb50 = _sum_px(QB, px, best_b - w50, best_b + 1)
                sa50 = _sum_px(QA, px, best_a, best_a + w50 + 1)
                qb_ = QB[best_b] * bbp
                qa_ = QA[best_a] * bap
                nwc = 0
                for q2 in range(nw_n[s]):
                    if abs(nw_c[s, q2] - near) <= w50:
                        nwc += 1
                FR = _grow2(FR, nfr)
                row = FR[nfr]
                row[0] = g
                row[1] = e
                row[2] = s
                row[3] = dk
                row[4] = db
                row[5] = z
                row[6] = P
                row[7] = nrm
                row[8] = nl_side[s]
                row[9] = nl_side[1 - s]
                row[10] = (ns_side[0] + ns_side[1]) / 2
                row[11] = 1e4 * (bap - bbp) / mid
                row[12] = mid
                row[13] = beyond
                row[14] = w30
                row[15] = opp10
                row[16] = o10
                row[17] = sa10 if ask else sb10
                row[18] = sb10 if ask else sa10
                row[19] = o10
                row[20] = sa50 if ask else sb50
                row[21] = sb50 if ask else sa50
                row[22] = w50
                row[23] = btw
                row[24] = qa_ if ask else qb_
                row[25] = qb_ if ask else qa_
                row[26] = oppwall[1 - s]
                row[27] = nwc - 1
                row[28] = (tau - EP[e, E_T0]) / 1000
                row[29] = EP[e, E_POPEN] / EP[e, E_NORM]
                row[30] = cc
                nfr += 1
                EP[e, E_NFR] += 1
            if ndrop:
                m = 0
                for q in range(no[s]):
                    if keep[q]:
                        oid[s, m] = oid[s, q]
                        oc[s, m] = oc[s, q]
                        m += 1
                no[s] = m
    for s in range(2):
        for q in range(no[s]):
            EP[oid[s, q], E_WHY] = 5
    return mid_h, rows_h, stats, EP[:nep], FR[:nfr], HE[:nh], HT[:nh], HZ[:nh]


def process(path, out_dir, forced=None, fine_bps=FINE_BPS, fine_ticks=FINE_TICKS, frame_window=None):
    """forced: [(ask, c_abs_tick, t_open)] — episodes opened at fixed ticks (step 2: our L); wall detection off then.
    frame_window (step 2b, amendment 15): (t0, t1) — inside it every processed step emits a frame of every open episode, with no zone /
    dirty / cadence gate (the episode state is updated as without it); None = off (step 1 / step 2a unchanged)."""
    fw = frame_window or (-1, -1)
    meta, c = pack.read(path)
    sym, day = meta["sym"], meta["day"]
    tick, qd, k0 = float(meta["tick"]), int(meta["qd"]), int(meta["k0"])
    d0 = ms(day) if "w0" not in meta else None
    sc = 10.0 ** (-qd)
    bt, bk, bq, bb_ = c["b_t"], c["b_k"], c["b_q"], c["b_bid"]
    at, alo, ahi = c["an_t"], c["an_lo"], c["an_hi"]
    rs = np.zeros(len(bt) + 1, bool)
    rs[c["rs_i"][c["rs_i"] <= len(bt)]] = True
    kmin = int(min(alo.min(), bk.min() if len(bk) else 0)) - 8
    kmax = int(max(ahi.max(), bk.max() if len(bk) else 0)) + 8
    px = (np.arange(kmin, kmax + 1) + k0) * tick
    tr_t = c.get("tr_t", np.zeros(0, np.int64)).astype(np.int64)
    tr_k = c.get("tr_k", np.zeros(0, np.int64)).astype(np.int64) - kmin
    tr_usd = c.get("tr_q", np.zeros(0, np.int64)) * sc * ((tr_k + kmin + k0) * tick)
    tr_sell = c.get("tr_bm", np.zeros(0, bool)).astype(bool)
    cs_s = np.concatenate([[0.0], np.cumsum(np.where(tr_sell, tr_usd, 0.0))])
    cs_b = np.concatenate([[0.0], np.cumsum(np.where(~tr_sell, tr_usd, 0.0))])
    if d0 is not None:
        t_lo, t_frames, t_hi = d0 - H + WARM, d0, d0 + 24 * H
    else:  # a step-2 window: frames from the window start
        t_lo, t_frames, t_hi = int(meta["w0"]) - int(meta.get("pre", 0)), int(meta["w0"]), int(meta["w1"])
    taus = np.arange(t_lo, t_hi, STEP, dtype=np.int64)
    tri = np.searchsorted(tr_t, taus, "left")  # trades before τ
    CS = cs_s[tri]
    CB = cs_b[tri]
    unv = [tuple(x) for x in meta["cov"]["unv"]]
    holes = [(a - 30_000, b + 3_000) for a, b, _ in meta.get("tr_holes", [])]
    if meta.get("tr_holes_n", 0) > len(meta.get("tr_holes", [])):
        holes.append((t_lo, t_hi))
    bad_g = np.zeros(len(taus), bool)
    for a, b in unv + holes:
        bad_g[np.searchsorted(taus, a, "left"): np.searchsorted(taus, b, "right")] = True
    natr_g = natr(tr_t, tr_k, kmin, k0, tick, t_lo, t_hi, taus)
    detect = forced is None
    forced = sorted(forced or [], key=lambda x: x[2])
    f_ask = np.array([bool(x[0]) for x in forced], np.bool_)
    f_c = np.array([int(x[1]) for x in forced], np.int64)
    f_t = np.array([int(x[2]) for x in forced], np.int64)
    mid_h, rows_h, st, EPa, FR, HE, HT, HZ = kernel(
        taus, t_frames, bt.astype(np.int64), (bk - kmin).astype(np.int64), bq * sc, bb_.astype(np.bool_), rs, at.astype(np.int64),
        (alo - kmin).astype(np.int64), (ahi - kmin).astype(np.int64), px, tick, k0, kmin, bad_g, tr_t, tr_k, tr_usd, tr_sell, detect,
        f_ask, f_c, f_t, K, float(fine_bps), int(fine_ticks), int(fw[0]), int(fw[1]))
    stats = dict(zip(("steps", "skipped_bad", "skipped_far", "skipped_book", "sec_checked", "open_overflow"), map(int, st)))
    opt = lambda v: None if v < 0 else int(v)  # noqa: E731
    rec = []
    for e in range(len(EPa)):
        r = EPa[e]
        if r[E_FZ] < 0 and detect:
            continue
        ce = int(r[E_C])
        rec.append(dict(sym=sym, day=day, id=e, ask=bool(r[E_ASK]), c=ce + kmin + k0, px=float(px[ce]), t0=int(r[E_T0]), P=float(r[E_P]),
                        P_open=float(r[E_POPEN]), norm_open=float(r[E_NORM]), t_eat10=opt(r[E_T10]), t_eat01=opt(r[E_T01]),
                        why=WHY[int(r[E_WHY])], t_end=opt(r[E_TEND]), arr=opt(r[E_ARR]), first_zone=opt(r[E_FZ]), nfr=int(r[E_NFR]),
                        dirty=bool(r[E_DIRTY]), dk_end=None if np.isnan(r[E_DKEND]) else int(r[E_DKEND])))
    summ = dict(sym=sym, day=day, episodes=len(EPa), approached=len(rec), frames=len(FR), **stats)
    if len(FR):
        X, Mx = features(FR, taus, mid_h, rows_h, CS, CB, tri, natr_g, EPa, HE, HT, HZ, tr_t, tr_k, tr_usd, tr_sell)
        if out_dir:
            os.makedirs(f"{out_dir}/{sym}", exist_ok=True)
            np.savez_compressed(f"{out_dir}/{sym}/{day}.npz", X=X, M=Mx)
        summ["_X"], summ["_M"] = X, Mx
    return summ, rec


def natr(tr_t, tr_k, kmin, k0, tick, t_lo, t_hi, taus):
    """1-min NATR (mean true range of the last 60 complete minutes, bps), per grid step; nan with < 10 traded minutes."""
    natr_g = np.full(len(taus), np.nan)
    if not len(tr_t):
        return natr_g
    m = tr_t // 60_000
    p_ = (tr_k + kmin + k0) * tick
    um, st = np.unique(m, return_index=True)
    en = np.append(st[1:], len(m))
    hi_ = np.maximum.reduceat(p_, st)
    lo_ = np.minimum.reduceat(p_, st)
    cl = p_[en - 1]
    prev = np.concatenate([[cl[0]], cl[:-1]])
    trr = (np.maximum(hi_, prev) - np.minimum(lo_, prev)) / cl * 1e4
    m0 = int(t_lo // 60_000) - 61
    nm = int(t_hi // 60_000) - m0 + 2
    s_ = np.zeros(nm)
    n_ = np.zeros(nm)
    ok = (um >= m0) & (um < m0 + nm)
    s_[um[ok] - m0] = trr[ok]
    n_[um[ok] - m0] = 1
    cs1, cn1 = np.concatenate([[0], np.cumsum(s_)]), np.concatenate([[0], np.cumsum(n_)])
    mm = taus // 60_000 - m0
    cnt = cn1[mm] - cn1[np.maximum(mm - 60, 0)]
    return np.where(cnt >= 10, (cs1[mm] - cs1[np.maximum(mm - 60, 0)]) / np.maximum(cnt, 1), np.nan)


def features(R, taus, mid_h, rows_h, CS, CB, tri, natr_g, EPa, HE, HT, HZ, tr_t, tr_k, tr_usd, tr_sell):
    """raw per-frame state -> FEATS (vectorised)."""
    nf = len(R)
    X = np.full((nf, len(FEATS)), np.nan, np.float32)
    r = lambda k: R[:, RI[k]]  # noqa: E731
    g = r("g").astype(np.int64)
    ask = r("ask").astype(bool)
    tau = taus[g]
    P = r("P")
    zl = r("zl")
    nrm = r("nrm")
    nl, nlo, ns = r("nl"), r("nl_opp"), r("ns")
    N = natr_g[g]
    Nn = np.where(N > 0, N, np.nan)
    mid = r("mid")
    sgn = np.where(ask, 1.0, -1.0)

    def back(arr, dt_):
        gg = np.maximum(g - dt_ // 250, 0)
        v = arr[gg]
        return v

    X[:, FI["dist_N"]] = r("dist_bps") / Nn
    for s in (1, 3, 10, 30):
        mb = back(mid_h, s * 1000)
        mb = np.where(np.isnan(mb), mid, mb)
        X[:, FI[f"dmid{s}_N"]] = sgn * 1e4 * (mid / mb - 1) / Nn
    X[:, FI["spread_bps"]] = r("spread_bps")
    X[:, FI["ZL_norm"]] = zl / nrm
    X[:, FI["ZL_P"]] = zl / P
    X[:, FI["P_norm"]] = P / nrm
    X[:, FI["beyond_norm"]] = r("beyond") / (nl * r("w30"))
    X[:, FI["opp10_norm"]] = r("opp10") / (nlo * (r("o10") + 1))

    def tow(s):
        gg = np.maximum(g - s // 250, 0)
        fs, fb = CS[g] - CS[gg], CB[g] - CB[gg]
        return np.where(ask, fb, fs), np.where(ask, fs, fb)
    for s in (1, 3, 10):
        tw, ag = tow(s * 1000)
        X[:, FI[f"tow{s}_P"]] = tw / P
        X[:, FI[f"aga{s}_P"]] = ag / P
    tw3, ag3 = tow(3000)
    X[:, FI["tow3_ns"]] = tw3 / ns
    X[:, FI["aga3_ns"]] = ag3 / ns
    X[:, FI["ntr3"]] = tri[g] - tri[np.maximum(g - 12, 0)]
    r3 = rows_h[g] - rows_h[np.maximum(g - 12, 0)]
    pre = (rows_h[np.maximum(g - 12, 0)] - rows_h[np.maximum(g - 240, 0)]) / 19
    X[:, FI["rows3_rel"]] = np.where(pre > 0, r3 / np.maximum(pre, EPS), np.nan)
    X[:, FI["N"]] = N
    for X_, nm_ in ((10, "w10"), (50, "w50")):
        w = r(nm_)
        nr_, op_ = r(f"near{X_}"), r(f"opp{X_}" if X_ == 50 else "opp10s")
        X[:, FI[f"near{X_}_m"]] = nr_ / (nl * (w + 1))
        X[:, FI[f"opp{X_}_m"]] = op_ / (nlo * (w + 1))
        X[:, FI[f"imb{X_}"]] = (nr_ - op_) / (nr_ + op_ + EPS)
    X[:, FI["between_m"]] = r("between") / (nl * np.maximum(r("distk"), 1))
    nq, oq = r("nearq"), r("oppq")
    X[:, FI["nearq"]] = nq / nl
    X[:, FI["oppq"]] = oq / nlo
    X[:, FI["imb1"]] = (nq - oq) / (nq + oq + EPS)
    t60, a60 = tow(60_000)
    t10, a10 = tow(10_000)
    X[:, FI["tow60_nl"]] = t60 / nl
    X[:, FI["aga60_nl"]] = a60 / nl
    X[:, FI["tow_burst"]] = t10 / ((t60 - t10) / 5 + EPS)
    X[:, FI["aga_burst"]] = a10 / ((a60 - a10) / 5 + EPS)
    mx = np.zeros(nf)
    for s in range(10):
        g1, g0 = np.maximum(g - s * 4, 0), np.maximum(g - (s + 1) * 4, 0)
        fs, fb = CS[g1] - CS[g0], CB[g1] - CB[g0]
        mx = np.maximum(mx, np.where(ask, fb, fs))
    X[:, FI["maxtow1_nl"]] = mx / nl
    n10 = tri[g] - tri[np.maximum(g - 40, 0)]
    n60 = tri[g] - tri[np.maximum(g - 240, 0)]
    X[:, FI["ntr_ratio"]] = n10 / ((n60 - n10) / 5 + EPS)
    X[:, FI["tow_share10"]] = t10 / (t10 + a10 + EPS)
    X[:, FI["dist_ticks"]] = r("distk")
    X[:, FI["dist_bps"]] = r("dist_bps")
    X[:, FI["age_s"]] = r("age_s")
    X[:, FI["P_open_norm"]] = r("P_open_norm")
    X[:, FI["nwalls_same50"]] = r("nwalls")
    X[:, FI["oppwall50_r"]] = r("oppwall")
    X[:, FI["side_ask"]] = ask.astype(np.float32)
    # per episode: the wall's own path (ZL history, trades into the wall)
    ep = r("ep").astype(np.int64)
    cc = r("c").astype(np.int64)
    o = np.argsort(HE, kind="stable")
    HEs, HTs, HZs = HE[o], HT[o], HZ[o]
    fo = np.argsort(ep, kind="stable")  # frames grouped by episode, original order inside
    eu, est = np.unique(ep[fo], return_index=True)
    een = np.append(est[1:], len(fo))
    ko = np.argsort(tr_k, kind="stable")  # trades by tick
    ks = tr_k[ko]
    for e_id, a0, a1 in zip(eu.tolist(), est.tolist(), een.tolist()):
        e_ask, e_arr = bool(EPa[e_id, E_ASK]), EPa[e_id, E_ARR]
        rows = fo[a0:a1]
        tt = tau[rows]
        h0, h1 = np.searchsorted(HEs, e_id, "left"), np.searchsorted(HEs, e_id, "right")
        ht, hz = HTs[h0:h1], HZs[h0:h1]
        Pe = P[rows]

        def zb(dt_):
            if not len(hz):  # amendment 16: an episode with no watch-history row (only frame_window frames, wall > 60 bps / dk < −3 the whole time) → ΔZL = 0
                return zl[rows]
            k_ = np.searchsorted(ht, tt - dt_, "right") - 1
            return np.where(k_ >= 0, hz[np.maximum(k_, 0)], hz[0])
        X[rows, FI["dZL1_P"]] = (zl[rows] - zb(1000)) / Pe
        X[rows, FI["dZL3_P"]] = (zl[rows] - zb(3000)) / Pe
        dz = np.diff(hz, prepend=hz[0]) if len(hz) else hz  # empty history → the ZL up / down windows below are 0
        cpos = np.concatenate([[0.0], np.cumsum(np.maximum(dz, 0))])
        cneg = np.concatenate([[0.0], np.cumsum(np.maximum(-dz, 0))])

        def win(cum, dt_):
            k1 = np.searchsorted(ht, tt, "right")
            k0_ = np.searchsorted(ht, tt - dt_, "right")
            return cum[k1] - cum[k0_]
        ci = cc[rows[0]]
        ti = np.sort(ko[np.searchsorted(ks, ci - 2, "left"): np.searchsorted(ks, ci + 2, "right")])  # trades at ci ± 2, time order
        ti = ti[(~tr_sell[ti]) if e_ask else tr_sell[ti]]
        tt_ = tr_t[ti]
        cu = np.concatenate([[0.0], np.cumsum(tr_usd[ti])])

        def fl(dt_):
            return cu[np.searchsorted(tt_, tt, "left")] - cu[np.searchsorted(tt_, tt - dt_, "left")]
        f1, f3, f10, f30 = fl(1000), fl(3000), fl(10_000), fl(30_000)
        X[rows, FI["towL1_P"]] = f1 / Pe
        X[rows, FI["towL3_P"]] = f3 / Pe
        X[rows, FI["cancL3_P"]] = np.maximum(zb(3000) - zl[rows] - f3, 0) / Pe
        arr = int(e_arr) if e_arr >= 0 else 1 << 62
        X[rows, FI["arrived"]] = (tt >= arr).astype(np.float32)
        X[rows, FI["since_arr"]] = np.where(tt >= arr, (tt - arr) / 1000, 0.0)
        d10, d30 = win(cneg, 10_000), win(cneg, 30_000)
        X[rows, FI["add10_P"]] = win(cpos, 10_000) / Pe
        X[rows, FI["dec10_P"]] = d10 / Pe
        X[rows, FI["canc10_P"]] = np.maximum(d10 - f10, 0) / Pe
        X[rows, FI["fill10_P"]] = f10 / Pe
        X[rows, FI["add30_P"]] = win(cpos, 30_000) / Pe
        X[rows, FI["canc30_P"]] = np.maximum(d30 - f30, 0) / Pe
    M = np.stack([ep, tau, r("distk").astype(np.int64)], axis=1)
    return X, M


def one(args):
    path, out_dir = args
    t0 = time.time()
    try:
        s, rec = process(path, out_dir)
        s.pop("_X", None)
        s.pop("_M", None)
        s["sec"] = round(time.time() - t0, 1)
        return s, rec
    except Exception as e:  # noqa: BLE001
        import traceback
        return dict(path=path, err=repr(e), tb=traceback.format_exc()[-1500:]), []


def _mem_cap(gb):
    """per-worker address-space cap: a heavy coin-day raises MemoryError (an «err» line, retried by a later run) instead of an OOM kill of the unit."""
    if gb:
        import resource
        resource.setrlimit(resource.RLIMIT_AS, (int(gb * 2**30), int(gb * 2**30)))


def main(store, out, workers=6, only=None, limit=None, follow=None, mem_gb=None):
    """follow: a systemd unit (pass 1); while it is active, new store days are picked up every 60 s.
    mem_gb: address-space cap per worker (GiB); days that hit it are written as err and picked up again by the next run."""
    import subprocess
    os.makedirs(out, exist_ok=True)
    done = set()
    if os.path.exists(f"{out}/days.jsonl"):
        done = {(d["sym"], d["day"]) for d in map(json.loads, open(f"{out}/days.jsonl")) if "err" not in d}
    t0 = time.time()
    tot = 0
    with Pool(workers, initializer=_mem_cap, initargs=(mem_gb,), maxtasksperchild=20) as p, open(f"{out}/days.jsonl", "a") as fd, open(f"{out}/episodes.jsonl", "a") as fe:
        while True:
            live = bool(follow) and subprocess.run(["systemctl", "is-active", "--quiet", follow]).returncode == 0
            jobs = []
            for m in map(json.loads, open(f"{store}/meta.jsonl")):
                if m.get("status") != "ok" or (m["sym"], m["day"]) in done or (only and m["sym"] not in only):
                    continue
                jobs.append((f"{store}/{m['sym']}/{m['day']}.t956", out))
                done.add((m["sym"], m["day"]))
            if limit:
                jobs = jobs[: max(limit - tot, 0)]
            for s, rec in p.imap_unordered(one, jobs):
                fd.write(json.dumps(s, default=str) + "\n")
                for r in rec:
                    fe.write(json.dumps(r, default=str) + "\n")
                fd.flush()
                fe.flush()
                tot += 1
                if tot % 50 == 0:
                    print(f"{tot} {time.time() - t0:.0f}s", flush=True)
            if not live or (limit and tot >= limit):
                break
            if not jobs:
                time.sleep(60)
    print(f"done {tot} in {time.time() - t0:.0f}s", flush=True)


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = lambda k: a[a.index(k) + 1] if k in a else None  # noqa: E731
    pos = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or a[i - 1] not in ("--only", "--limit", "--follow", "--mem-gb"))]
    main(pos[0], pos[1], int(pos[2]) if len(pos) > 2 else 6, set(opt("--only").split(",")) if opt("--only") else None,
         int(opt("--limit")) if opt("--limit") else None, opt("--follow"),
         float(opt("--mem-gb")) if opt("--mem-gb") else None)
