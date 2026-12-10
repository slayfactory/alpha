#!/usr/bin/env python3
"""TK-978 (H-369, prereg `kb/task/TK-978/prereg.md`): per-level flow accounting on the TK-956 store replay and the 16 G1–G3 features at
the restricted wall frames (wall left ≥ 12 500 $ at τ).

  python3 flow.py run   <store dir> <walls dir> <eps dir> <out dir> [workers=3] [--only SYM:DAY,…] [--mem-gb G] [--mb LO:HI]
  python3 flow.py ident <store dir> <out.jsonl> SYM:DAY …      gate 1: kernel counters vs tools/p42/h369/store_probe.py
  python3 flow.py counts <out dir> <eps dir> <out.json>        pre-fit counts per year (no label)
  python3 flow.py trunc <store dir> <walls dir> <eps dir> <out.json> N SYM:DAY …   gate 2: features unchanged on a store cut at τ

The accounting = store_probe.py (TK-935 pressure rules), in row order: anchors with t ≤ row time drop the levels outside the band;
prints with t ≤ row time add to the traded quantity of their level; a reset clears everything; the first hour and enter rows (b_f = 2)
set the level and are not flow. Δ < 0 → fill = min(−Δ, traded), cancel = rest; Δ > 0 → add, refill = min(Δ, fills at the level
≤ 1 s ago); blink = cancel ≥ 2 500 $ without a fill, ≥ ½ of a pending add ≥ 2 500 $ at the price ≤ 3 s old; laddered add = the 3rd+
add ≥ 2 500 $ on a side within 10 ticks and 5 s. Book state at a query time q = rows with t < q and anchors with t < q applied (the
TK-956 rule); every event used for a frame has its row time < τ.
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
sys.path.insert(0, os.path.join(HERE, "..", "tk956"))
import pack  # noqa: E402

MIN_USD = 2500.0
WALL_MIN = 12_500.0
PULL_USD = 12_500.0
BLINK_MS = 3000
REFILL_MS = 1000
LAD_MS = 5000
LAD_K = 10
LAD_N = 3
WARM_MS = 3_600_000
BIG = np.iinfo(np.int64).max
ADD, CANC, FILL, REFILL, BLINK, LADD = range(6)
G1 = ["refill10_P", "refill30_P", "refill_fill30", "absorb30_P", "still30"]
G2 = ["canc10_lvl_P", "cwf30", "blink30_P", "blink30_rel", "pull30_P", "repost30_P"]
G3 = ["ladder30_P", "odepth_r30", "oblink30_d", "ocanc30_d", "btw_r10"]
GFEATS = G1 + G2 + G3
GI = {f: i for i, f in enumerate(GFEATS)}
CNT = ["add", "cancel", "fill", "refill", "blink", "first_seen"]


@njit(cache=True)
def _g1(a, n):
    if n < a.shape[0]:
        return a
    b = np.empty(a.shape[0] * 2, a.dtype)
    b[: a.shape[0]] = a
    return b


@njit(cache=True)
def _fbb(Q, start):
    k = min(start, Q.shape[0] - 1)
    while k >= 0 and Q[k] <= 0:
        k -= 1
    return k


@njit(cache=True)
def _fba(Q, start):
    k = max(start, 0)
    n = Q.shape[0]
    while k < n and Q[k] <= 0:
        k += 1
    return k if k < n else -1


@njit(cache=True)
def kernel(bt, bk, bq, bbid, bf, rs, at, alo, ahi, tr_t, tr_k, tr_q, tr_bm, pxu, acct, warm_end, q_t, q_s, q_c, nk):
    """one replay. acct: run the flow accounting (events + counters + best logs). Queries (time-sorted) → per query: ZL of c ± 2 on side
    q_s, best bid, best ask, depth of the other side within 20 bps of its best, depth of side q_s between the near best and c (c ± 2
    excluded)."""
    QB = np.zeros(nk, np.int64)
    QA = np.zeros(nk, np.int64)
    TRB = np.zeros(nk, np.int64)
    TRA = np.zeros(nk, np.int64)
    PAt = np.full((2, nk), -1, np.int64)
    PAq = np.zeros((2, nk), np.int64)
    LH = np.full((2, nk), -1, np.int64)
    SEEN = np.zeros((2, nk), np.bool_)
    lf_t = np.zeros(1024, np.int64)
    lf_q = np.zeros(1024, np.int64)
    lf_n = np.zeros(1024, np.int64)
    nlf = 0
    ev_t = np.zeros(4096, np.int64)
    ev_s = np.zeros(4096, np.int8)
    ev_k = np.zeros(4096, np.int64)
    ev_y = np.zeros(4096, np.int8)
    ev_u = np.zeros(4096)
    nev = 0
    ra_t = np.zeros((2, 1024), np.int64)
    ra_k = np.zeros((2, 1024), np.int64)
    ra_n = np.zeros(2, np.int64)
    ra_lo = np.zeros(2, np.int64)
    bl_t = np.zeros((2, 4096), np.int64)
    bl_k = np.zeros((2, 4096), np.int64)
    bl_n = np.zeros(2, np.int64)
    cnt_n = np.zeros(6, np.int64)
    cnt_u = np.zeros(6)
    nq = q_t.shape[0]
    o_zl = np.full(nq, np.nan)
    o_bb = np.full(nq, -1, np.int64)
    o_ba = np.full(nq, -1, np.int64)
    o_dep = np.full(nq, np.nan)
    o_btw = np.full(nq, np.nan)
    n = bt.shape[0]
    na = at.shape[0]
    ntr = tr_t.shape[0]
    i = 0
    j = 0
    it = 0
    qi = 0
    best_b = -1
    best_a = -1
    while True:
        ta = at[j] if j < na else BIG
        tb = bt[i] if i < n else BIG
        nxt = min(ta, tb)
        while qi < nq and q_t[qi] <= nxt:
            s = q_s[qi]
            c = q_c[qi]
            o_bb[qi] = best_b
            o_ba[qi] = best_a
            if 2 <= c < nk - 2:
                z = 0.0
                for kk in range(c - 2, c + 3):
                    z += (QA[kk] if s == 1 else QB[kk]) * pxu[kk]
                o_zl[qi] = z
            if best_b >= 0 and best_a >= 0 and best_b < best_a:
                d = 0.0
                if s == 0:  # bid wall: the other side = asks
                    lim = pxu[best_a] * 1.002
                    kk = best_a
                    while kk < nk and pxu[kk] <= lim:
                        d += QA[kk] * pxu[kk]
                        kk += 1
                    w = 0.0
                    for kk in range(max(c + 3, 0), best_b + 1):
                        w += QB[kk] * pxu[kk]
                else:
                    lim = pxu[best_b] * 0.998
                    kk = best_b
                    while kk >= 0 and pxu[kk] >= lim:
                        d += QB[kk] * pxu[kk]
                        kk -= 1
                    w = 0.0
                    for kk in range(best_a, min(c - 2, nk)):
                        w += QA[kk] * pxu[kk]
                o_dep[qi] = d
                o_btw[qi] = w
            qi += 1
        if nxt == BIG:
            break
        if ta <= tb:
            lo = alo[j]
            hi = ahi[j]
            for kk in range(0, min(lo, nk)):
                QB[kk] = 0
                QA[kk] = 0
                if acct:
                    TRB[kk] = 0
                    TRA[kk] = 0
                    PAt[0, kk] = -1
                    PAt[1, kk] = -1
                    LH[0, kk] = -1
                    LH[1, kk] = -1
            for kk in range(max(hi + 1, 0), nk):
                QB[kk] = 0
                QA[kk] = 0
                if acct:
                    TRB[kk] = 0
                    TRA[kk] = 0
                    PAt[0, kk] = -1
                    PAt[1, kk] = -1
                    LH[0, kk] = -1
                    LH[1, kk] = -1
            if best_b >= 0 and not (lo <= best_b <= hi):
                best_b = _fbb(QB, hi)
            if best_a >= 0 and not (lo <= best_a <= hi):
                best_a = _fba(QA, lo)
            if acct:
                for s in range(2):
                    bv = best_a if s == 1 else best_b
                    if bl_n[s] == 0 or bl_k[s, bl_n[s] - 1] != bv:
                        if bl_n[s] >= bl_t.shape[1]:
                            nb = np.zeros((2, bl_t.shape[1] * 2), np.int64)
                            nb[:, : bl_t.shape[1]] = bl_t
                            bl_t = nb
                            nb2 = np.zeros((2, bl_k.shape[1] * 2), np.int64)
                            nb2[:, : bl_k.shape[1]] = bl_k
                            bl_k = nb2
                        bl_t[s, bl_n[s]] = ta
                        bl_k[s, bl_n[s]] = bv
                        bl_n[s] += 1
            j += 1
            continue
        t = tb
        if acct:
            while it < ntr and tr_t[it] <= t:
                kk = tr_k[it]
                if 0 <= kk < nk:
                    if tr_bm[it]:
                        TRB[kk] += tr_q[it]
                    else:
                        TRA[kk] += tr_q[it]
                it += 1
        if rs[i]:
            QB[:] = 0
            QA[:] = 0
            best_b = -1
            best_a = -1
            if acct:
                TRB[:] = 0
                TRA[:] = 0
                PAt[:, :] = -1
                LH[:, :] = -1
                SEEN[:, :] = False
                ra_lo[:] = ra_n
        k = bk[i]
        q = bq[i]
        s = 1 if bbid[i] else 0
        Qs = QB if s == 1 else QA
        old = Qs[k]
        Qs[k] = q
        if s == 1:
            if q > 0:
                if best_b < 0 or k > best_b:
                    best_b = k
            elif k == best_b:
                best_b = _fbb(QB, k)
        else:
            if q > 0:
                if best_a < 0 or k < best_a:
                    best_a = k
            elif k == best_a:
                best_a = _fba(QA, k)
        i += 1
        if not acct:
            continue
        for s2 in range(2):
            bv = best_b if s2 == 1 else best_a  # log index: 0 = bid, 1 = ask
            sl = 1 - s2
            if bl_n[sl] == 0 or bl_k[sl, bl_n[sl] - 1] != bv:
                if bl_n[sl] >= bl_t.shape[1]:
                    nb = np.zeros((2, bl_t.shape[1] * 2), np.int64)
                    nb[:, : bl_t.shape[1]] = bl_t
                    bl_t = nb
                    nb2 = np.zeros((2, bl_k.shape[1] * 2), np.int64)
                    nb2[:, : bl_k.shape[1]] = bl_k
                    bl_k = nb2
                bl_t[sl, bl_n[sl]] = t
                bl_k[sl, bl_n[sl]] = bv
                bl_n[sl] += 1
        # accounting side index: probe convention 0 = ask, 1 = bid
        TR = TRB if s == 1 else TRA
        if bf[i - 1] == 2 or t < warm_end:
            SEEN[s, k] = True
            TR[k] = 0
            continue
        px = pxu[k]
        d = q - old
        tr = TR[k]
        TR[k] = 0
        if d < 0:
            fill = min(-d, tr)
            canc = -d - fill
            if fill:
                cnt_n[2] += 1
                cnt_u[2] += fill * px
                lf_t = _g1(lf_t, nlf)
                lf_q = _g1(lf_q, nlf)
                lf_n = _g1(lf_n, nlf)
                lf_t[nlf] = t
                lf_q[nlf] = fill
                lf_n[nlf] = LH[s, k]
                LH[s, k] = nlf
                nlf += 1
                PAt[s, k] = -1
                ev_t = _g1(ev_t, nev)
                ev_s = _g1(ev_s, nev)
                ev_k = _g1(ev_k, nev)
                ev_y = _g1(ev_y, nev)
                ev_u = _g1(ev_u, nev)
                ev_t[nev] = t
                ev_s[nev] = s
                ev_k[nev] = k
                ev_y[nev] = FILL
                ev_u[nev] = fill * px
                nev += 1
            if canc > 0:
                ev_t = _g1(ev_t, nev)
                ev_s = _g1(ev_s, nev)
                ev_k = _g1(ev_k, nev)
                ev_y = _g1(ev_y, nev)
                ev_u = _g1(ev_u, nev)
                ev_t[nev] = t
                ev_s[nev] = s
                ev_k[nev] = k
                ev_y[nev] = CANC
                ev_u[nev] = canc * px
                nev += 1
            if canc * px >= MIN_USD:
                cnt_n[1] += 1
                cnt_u[1] += canc * px
                pt = PAt[s, k]
                pq = PAq[s, k]
                PAt[s, k] = -1
                if pt >= 0 and t - pt <= BLINK_MS and canc >= 0.5 * pq and not fill:
                    cnt_n[4] += 1
                    cnt_u[4] += pq * px
                    ev_t = _g1(ev_t, nev)
                    ev_s = _g1(ev_s, nev)
                    ev_k = _g1(ev_k, nev)
                    ev_y = _g1(ev_y, nev)
                    ev_u = _g1(ev_u, nev)
                    ev_t[nev] = t
                    ev_s[nev] = s
                    ev_k[nev] = k
                    ev_y[nev] = BLINK
                    ev_u[nev] = pq * px
                    nev += 1
        elif d > 0:
            if not SEEN[s, k]:
                cnt_n[5] += 1
                cnt_u[5] += d * px
            ev_t = _g1(ev_t, nev)
            ev_s = _g1(ev_s, nev)
            ev_k = _g1(ev_k, nev)
            ev_y = _g1(ev_y, nev)
            ev_u = _g1(ev_u, nev)
            ev_t[nev] = t
            ev_s[nev] = s
            ev_k[nev] = k
            ev_y[nev] = ADD
            ev_u[nev] = d * px
            nev += 1
            if d * px >= MIN_USD:
                cnt_n[0] += 1
                cnt_u[0] += d * px
                PAt[s, k] = t
                PAq[s, k] = d
                # ladder: adds ≥ MIN on this side in [t − 5 s, t] within 10 ticks (this one included)
                if ra_n[s] >= ra_t.shape[1]:
                    nb = np.zeros((2, ra_t.shape[1] * 2), np.int64)
                    nb[:, : ra_t.shape[1]] = ra_t
                    ra_t = nb
                    nb2 = np.zeros((2, ra_k.shape[1] * 2), np.int64)
                    nb2[:, : ra_k.shape[1]] = ra_k
                    ra_k = nb2
                ra_t[s, ra_n[s]] = t
                ra_k[s, ra_n[s]] = k
                ra_n[s] += 1
                while ra_lo[s] < ra_n[s] and ra_t[s, ra_lo[s]] < t - LAD_MS:
                    ra_lo[s] += 1
                m = 0
                for x in range(ra_lo[s], ra_n[s]):
                    if abs(ra_k[s, x] - k) <= LAD_K:
                        m += 1
                if m >= LAD_N:
                    ev_t = _g1(ev_t, nev)
                    ev_s = _g1(ev_s, nev)
                    ev_k = _g1(ev_k, nev)
                    ev_y = _g1(ev_y, nev)
                    ev_u = _g1(ev_u, nev)
                    ev_t[nev] = t
                    ev_s[nev] = s
                    ev_k[nev] = k
                    ev_y[nev] = LADD
                    ev_u[nev] = d * px
                    nev += 1
            h = LH[s, k]
            sm = 0
            anyr = False
            while h >= 0:
                if t - lf_t[h] <= REFILL_MS:
                    sm += lf_q[h]
                    anyr = True
                h = lf_n[h]
            if anyr:
                r = min(d, sm)
                cnt_n[3] += 1
                cnt_u[3] += r * px
                ev_t = _g1(ev_t, nev)
                ev_s = _g1(ev_s, nev)
                ev_k = _g1(ev_k, nev)
                ev_y = _g1(ev_y, nev)
                ev_u = _g1(ev_u, nev)
                ev_t[nev] = t
                ev_s[nev] = s
                ev_k[nev] = k
                ev_y[nev] = REFILL
                ev_u[nev] = r * px
                nev += 1
            LH[s, k] = -1
        SEEN[s, k] = True
    return (o_zl, o_bb, o_ba, o_dep, o_btw, ev_t[:nev], ev_s[:nev], ev_k[:nev], ev_y[:nev], ev_u[:nev], cnt_n, cnt_u,
            bl_t, bl_k, bl_n)


@njit(cache=True)
def _best_at(bl_t, bl_k, bl_n, sl, x):
    """the best of log side sl (0 bid, 1 ask) after the last change with time < x; -2 = none yet."""
    lo = 0
    hi = bl_n[sl]
    while lo < hi:
        m = (lo + hi) // 2
        if bl_t[sl, m] < x:
            lo = m + 1
        else:
            hi = m
    return bl_k[sl, lo - 1] if lo > 0 else -2


@njit(cache=True)
def features(f_t, f_s, f_c, f_P, f_zl, f_mid, dep0, dep30, btw0, btw10, ev_t, ev_s, ev_k, ev_y, ev_u, bl_t, bl_k, bl_n, blink_t, fstart,
             pxu, koff, nfeat):
    """f_s: wall side 0 bid / 1 ask (walls convention). Event side: probe convention 1 = bid, 0 = ask."""
    nf = f_t.shape[0]
    X = np.full((nf, nfeat), np.nan, np.float32)
    nb_all = blink_t.shape[0]
    for f in range(nf):
        tau = f_t[f]
        P = f_P[f]
        if not (P > 0):
            continue
        ws = f_s[f]
        es = 1 if ws == 0 else 0  # event side of the wall
        eo = 1 - es  # event side of the other (pushing) side
        sl = 0 if ws == 0 else 1  # best-log side of the wall
        c = f_c[f]
        mid = f_mid[f]
        n1 = int(0.01 * (c + koff))
        hi = np.searchsorted(ev_t, tau, "left")
        lo30 = np.searchsorted(ev_t, tau - 30_000, "left")
        lo33 = np.searchsorted(ev_t, tau - 33_000, "left")
        rf10 = 0.0
        rf30 = 0.0
        fl30 = 0.0
        fls = 0.0
        cz10 = 0.0
        cz30 = 0.0
        bz = 0.0
        nbz = 0
        pull = 0.0
        rep = 0.0
        lad = 0.0
        ob = 0.0
        oc = 0.0
        # cancels ≥ MIN at Z in [τ − 33 s, τ): times for the repost rule
        last_cz = -BIG
        for e in range(lo33, hi):
            t = ev_t[e]
            y = ev_y[e]
            k = ev_k[e]
            u = ev_u[e]
            if ev_s[e] == es:
                inz = abs(k - c) <= 2
                if y == CANC and inz and u >= MIN_USD:
                    last_cz = t
                if t < tau - 30_000:
                    continue
                if inz:
                    if y == REFILL:
                        rf30 += u
                        if t >= tau - 10_000:
                            rf10 += u
                    elif y == FILL:
                        fl30 += u
                        b0 = _best_at(bl_t, bl_k, bl_n, sl, t)
                        b1 = _best_at(bl_t, bl_k, bl_n, sl, t - 1000)
                        if b0 == b1 and b0 != -2:
                            fls += u
                    elif y == CANC:
                        cz30 += u
                        if t >= tau - 10_000:
                            cz10 += u
                    elif y == BLINK:
                        bz += u
                        nbz += 1
                else:
                    dk = abs(k - c)
                    if y == CANC and dk <= n1 and u >= PULL_USD:
                        pull += u
                    elif y == ADD and u >= MIN_USD and 3 <= dk <= n1 and ((ws == 0 and k < c) or (ws == 1 and k > c)):
                        if last_cz >= t - 3000:
                            rep += u
            else:
                if t < tau - 30_000:
                    continue
                r = abs(pxu[k] / mid - 1.0)
                if y == LADD and r <= 0.005:
                    lad += u
                elif y == BLINK and r <= 0.002:
                    ob += u
                elif y == CANC and r <= 0.002:
                    oc += u
        js = np.searchsorted(fstart, tau, "right") - 1  # the start of flow: end of warm-up or the last reset ≤ τ
        st = max(tau - 3_600_000, fstart[js]) if js >= 0 else BIG
        el = tau - st
        X[f, 0] = rf10 / P
        X[f, 1] = rf30 / P
        X[f, 2] = rf30 / fl30 if fl30 > 0 else np.nan
        X[f, 3] = fl30 / P if f_zl[f] >= 0.8 * P else 0.0
        X[f, 4] = fls / fl30 if fl30 > 0 else np.nan
        X[f, 5] = cz10 / P
        X[f, 6] = cz30 / (cz30 + fl30) if cz30 + fl30 > 0 else np.nan
        X[f, 7] = bz / P
        if el >= 300_000:
            nbw = np.searchsorted(blink_t, tau, "left") - np.searchsorted(blink_t, st, "left")
            X[f, 8] = nbz / (1.0 + nbw * 30_000.0 / el)
        X[f, 9] = pull / P
        X[f, 10] = rep / P
        X[f, 11] = lad / P
        X[f, 12] = dep0[f] / dep30[f] if dep30[f] > 0 else np.nan
        X[f, 13] = ob / dep0[f] if dep0[f] > 0 else np.nan
        X[f, 14] = oc / dep0[f] if dep0[f] > 0 else np.nan
        X[f, 15] = btw0[f] / btw10[f] if btw10[f] > 0 else np.nan
    return X


# ---------------------------------------------------------------- store / frames
def load_store(path, cut_t=None):
    """cut_t: keep only rows / prints / anchors with t < cut_t (gate 2)."""
    meta, c = pack.read(path)
    tick, qd, k0 = float(meta["tick"]), int(meta["qd"]), int(meta["k0"])
    bt, bk = c["b_t"], c["b_k"]
    at, alo, ahi = c["an_t"], c["an_lo"], c["an_hi"]
    kmin = int(min(alo.min(), bk.min() if len(bk) else 0)) - 8
    kmax = int(max(ahi.max(), bk.max() if len(bk) else 0)) + 8
    rs = np.zeros(len(bt) + 1, bool)
    rs[c["rs_i"][c["rs_i"] <= len(bt)]] = True
    usd1 = tick * 10.0 ** -qd
    A = dict(bt=bt.astype(np.int64), bk=(bk - kmin).astype(np.int64), bq=c["b_q"].astype(np.int64), bbid=c["b_bid"].astype(np.bool_),
             bf=c["b_f"].astype(np.int8), rs=rs, at=at.astype(np.int64), alo=(alo - kmin).astype(np.int64), ahi=(ahi - kmin).astype(np.int64),
             tr_t=c["tr_t"].astype(np.int64), tr_k=(c["tr_k"] - kmin).astype(np.int64), tr_q=c["tr_q"].astype(np.int64),
             tr_bm=c["tr_bm"].astype(np.bool_), pxu=(np.arange(kmin, kmax + 1) + k0) * usd1, nk=kmax - kmin + 1)
    A["warm_end"] = int(bt[0]) + WARM_MS if len(bt) else 0
    if cut_t is not None:
        A = cut_store(A, cut_t)
    return meta, A, dict(tick=tick, k0=k0, kmin=kmin, koff=float(kmin + k0))


def cut_store(A, cut_t):
    """rows / anchors / prints with t < cut_t only (gate 2); warm_end, pxu, nk unchanged."""
    A = dict(A)
    nb = int(np.searchsorted(A["bt"], cut_t, "left"))
    for x in ("bt", "bk", "bq", "bbid", "bf"):
        A[x] = A[x][:nb]
    A["rs"] = A["rs"][: nb + 1]
    na = int(np.searchsorted(A["at"], cut_t, "left"))
    for x in ("at", "alo", "ahi"):
        A[x] = A[x][:na]
    ntr = int(np.searchsorted(A["tr_t"], cut_t, "left"))
    for x in ("tr_t", "tr_k", "tr_q", "tr_bm"):
        A[x] = A[x][:ntr]
    return A


def run_kernel(A, acct, q_t, q_s, q_c):
    o = np.argsort(q_t, kind="stable")
    r = kernel(A["bt"], A["bk"], A["bq"], A["bbid"], A["bf"], A["rs"], A["at"], A["alo"], A["ahi"], A["tr_t"], A["tr_k"], A["tr_q"],
               A["tr_bm"], A["pxu"], acct, A["warm_end"], q_t[o].astype(np.int64), q_s[o].astype(np.int64), q_c[o].astype(np.int64), A["nk"])
    inv = np.empty_like(o)
    inv[o] = np.arange(len(o))
    return [x[inv] for x in r[:5]], r[5:]


def gap_cut(meta):
    """the TK-977 gap-clean cut: τ before the first unverified span (≥ WARM) that starts at a provider gap, + WARM."""
    from extract import WARM
    gs = set(meta["cov"]["gaps"])
    un = sorted(a for a, b in meta["cov"]["unv"] if a in gs and b - a >= WARM)
    return un[0] + WARM if un else BIG


def frames_of(walls, eps, sym, day):
    from walls import FI
    z = np.load(f"{walls}/{sym}/{day}.npz")
    X, M = z["X"], z["M"]
    e = np.load(f"{eps}/{sym}/{day}.npz")
    o = np.argsort(e["id"])
    ids = e["id"][o]
    k = np.minimum(np.searchsorted(ids, M[:, 0]), len(ids) - 1)
    assert (ids[k] == M[:, 0]).all(), "frame without an episode row"
    pi = o[k]
    return X, M, dict(c=e["c"][pi], t10=e["t10"][pi], dirty=e["dirty"][pi], ask=e["ask"][pi]), FI


def process(store, walls, eps, sym, day, cut_t=None, sel=None, pre=None):
    """→ dict of per-frame arrays for the restricted frames (τ < t_eat10, ZL(τ) ≥ 12 500 $) + counters + timings.
    pre: (meta, A, S, X, M, E, FI) already loaded (gate 2 reuses one load)."""
    tm = {}
    t0 = time.time()
    if pre is None:
        meta, A, S = load_store(f"{store}/{sym}/{day}.t956")
        X, M, E, FI = frames_of(walls, eps, sym, day)
    else:
        meta, A, S, X, M, E, FI = pre
    if cut_t is not None:
        A = cut_store(A, cut_t)
    tm["load"] = time.time() - t0
    ep, tau, dk = M[:, 0], M[:, 1], M[:, 2]
    side = E["ask"].astype(np.int64)
    cidx = (E["c"] - S["k0"] - S["kmin"]).astype(np.int64)
    live = tau < E["t10"]
    cand = np.flatnonzero(live) if sel is None else np.asarray(sel, np.int64)
    t1 = time.time()
    (zl, bb, ba, _, _), _ = run_kernel(A, False, tau[cand], side[cand], cidx[cand])
    tm["pass1"] = time.time() - t1
    near = np.where(side[cand] == 1, ba, bb)
    dk_rep = np.where(near >= 0, np.where(side[cand] == 1, cidx[cand] - near, near - cidx[cand]), -10 ** 9)
    keep = zl >= WALL_MIN if sel is None else np.ones(len(cand), bool)
    ri = cand[keep]
    zl_r = zl[keep]
    nr = len(ri)
    t2 = time.time()
    qt = np.concatenate([tau[ri], tau[ri] - 10_000, tau[ri] - 30_000])
    qs = np.tile(side[ri], 3)
    qc = np.tile(cidx[ri], 3)
    (zq, bbq, baq, dep, btw), (ev_t, ev_s, ev_k, ev_y, ev_u, cnt_n, cnt_u, bl_t, bl_k, bl_n) = run_kernel(A, True, qt, qs, qc)
    tm["pass2"] = time.time() - t2
    t3 = time.time()
    zlP = X[ri, FI["ZL_P"]].astype(np.float64)
    P = np.where(zlP > 0, zq[:nr] / np.where(zlP > 0, zlP, 1.0), np.nan)
    bbp, bap = A["pxu"][np.maximum(bbq[:nr], 0)], A["pxu"][np.maximum(baq[:nr], 0)]
    mid = np.where((bbq[:nr] >= 0) & (baq[:nr] >= 0), (bbp + bap) / 2, np.nan)
    blink_t = ev_t[ev_y == BLINK]
    rst = A["bt"][np.flatnonzero(A["rs"][: len(A["bt"])])]
    fstart = np.unique(np.concatenate([[A["warm_end"]], rst[rst > A["warm_end"]]])).astype(np.int64)
    G = features(tau[ri], side[ri], cidx[ri], P, zq[:nr], mid, dep[:nr], dep[2 * nr:], btw[:nr], btw[nr: 2 * nr], ev_t, ev_s, ev_k, ev_y,
                 ev_u, bl_t, bl_k, bl_n, blink_t, fstart, A["pxu"], S["koff"], len(GFEATS))
    tm["feat"] = time.time() - t3
    out = dict(idx=ri.astype(np.int64), ep=ep[ri], tau=tau[ri], zl=zl_r.astype(np.float64), P=P, G=G, side=side[ri].astype(np.int8),
               clean=(tau[ri] < gap_cut(meta)), age=X[ri, FI["age_s"]])
    info = dict(sym=sym, day=day, frames=int(len(M)), live=int(live.sum()), restricted=int(nr), rows=int(len(A["bt"])), events=int(len(ev_t)),
                dk_mismatch=int(np.sum(dk_rep != dk[cand])), P_nan=int(np.sum(~np.isfinite(P))), zl_pass_diff=int(np.sum(np.abs(zq[:nr] - zl_r) > 1e-6)),
                stratum=int(np.sum((zl_r >= 28_000) & (X[ri, FI["age_s"]] >= 84))), cnt_n=cnt_n.tolist(), cnt_u=cnt_u.tolist(),
                sec={k: round(v, 2) for k, v in tm.items()})
    return out, info


def zlcheck(out, fdir, days):
    """gate 1b: ZL(τ) of this replay vs TK-977 `zl_dec` (book_q, independent code) on every TK-977 entry frame; the restriction
    (ZL ≥ 12 500 $) must select exactly the same entry frames."""
    tot = bad = sel_bad = 0
    for a in days:
        sym, day = a.split(":")
        g = np.load(f"{out}/feat/{sym}/{day}.npz")
        z = np.load(f"{fdir}/{sym}/{day}.npz")
        key_g = g["ep"].astype(np.int64) * (1 << 40) + g["tau"]
        key_f = z["ep"].astype(np.int64) * (1 << 40) + z["tau"]
        o = np.argsort(key_g)
        k = np.minimum(np.searchsorted(key_g[o], key_f), len(o) - 1)
        hit = key_g[o][k] == key_f
        zf = z["zl_dec"]
        big = zf >= WALL_MIN
        sel_bad += int(np.sum(hit != big))
        h = np.flatnonzero(hit)
        d = np.abs(g["zl"][o][k[h]] - zf[h])
        bad += int(np.sum(d > 1e-6 * np.maximum(zf[h], 1)))
        tot += len(h)
        print(sym, day, "entries", len(zf), "restricted", int(hit.sum()), "zl diff max", float(d.max()) if len(d) else 0, flush=True)
    print(f"ZL entries {tot} mismatches {bad} selection mismatches {sel_bad}", "ZL PASS" if bad == 0 and sel_bad == 0 else "ZL FAIL", flush=True)


def one(a):
    store, walls, eps, out, sym, day = a
    t0 = time.time()
    try:
        o, info = process(store, walls, eps, sym, day)
        os.makedirs(f"{out}/feat/{sym}", exist_ok=True)
        np.savez_compressed(f"{out}/feat/{sym}/{day}.npz", **o)
        info["bytes"] = os.path.getsize(f"{out}/feat/{sym}/{day}.npz")
    except MemoryError:
        info = dict(sym=sym, day=day, err="MemoryError")
    except Exception as e:  # noqa: BLE001
        import traceback
        info = dict(sym=sym, day=day, err=repr(e), tb=traceback.format_exc()[-1200:])
    info["sec_total"] = round(time.time() - t0, 2)
    return info


def _cap(gb):
    if gb:
        import resource
        b = int(float(gb) * 2 ** 30)
        resource.setrlimit(resource.RLIMIT_AS, (b, b))


def run(store, walls, eps, out, workers=3, only=None, mem_gb=None, mb=None):
    """mb = (lo, hi): only coin-days whose store file is in [lo, hi) MB (big days run apart with 1 worker and no cap)."""
    import glob
    os.makedirs(out, exist_ok=True)
    done = set()
    if os.path.exists(f"{out}/days.jsonl"):
        done = {(d["sym"], d["day"]) for d in map(json.loads, open(f"{out}/days.jsonl")) if "err" not in d}
    todo = []
    for p in sorted(glob.glob(f"{eps}/*/*.npz")):
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        if (sym, day) in done or (only and f"{sym}:{day}" not in only) or not os.path.exists(f"{walls}/{sym}/{day}.npz"):
            continue
        if mb and not mb[0] * 1e6 <= os.path.getsize(f"{store}/{sym}/{day}.t956") < mb[1] * 1e6:
            continue
        todo.append((store, walls, eps, out, sym, day))
    todo.sort(key=lambda a: -os.path.getsize(f"{a[1]}/{a[4]}/{a[5]}.npz"))
    t0 = time.time()
    with Pool(workers, initializer=_cap, initargs=(mem_gb,), maxtasksperchild=20) as p, open(f"{out}/days.jsonl", "a") as fd:
        for k, info in enumerate(p.imap_unordered(one, todo, chunksize=1)):
            fd.write(json.dumps(info) + "\n")
            fd.flush()
            if (k + 1) % 50 == 0:
                print(f"flow {k + 1}/{len(todo)} {time.time() - t0:.0f}s", flush=True)
    print(f"flow done {len(todo)} in {time.time() - t0:.0f}s", flush=True)


# ---------------------------------------------------------------- gates
def ident(store, outp, days):
    """gate 1: the kernel counters vs store_probe.probe (pure python) on whole coin-days."""
    sys.path.insert(0, os.path.join(HERE, "..", "h369"))
    import store_probe
    bad = 0
    with open(outp, "a") as fo:
        for a in days:
            sym, day = a.split(":")
            t0 = time.time()
            meta, A, S = load_store(f"{store}/{sym}/{day}.t956")
            z = np.zeros(0, np.int64)
            _, (ev_t, _, _, _, _, cnt_n, cnt_u, _, _, _) = run_kernel(A, True, z, z, z)
            tk = time.time() - t0
            r = store_probe.probe(store, sym, day)
            kn = dict(zip(CNT, map(int, cnt_n)))
            ku = dict(zip(CNT, (round(x) for x in cnt_u)))
            ok = kn == r["n"] and ku == r["usd"]
            exact_u = dict(zip(CNT, cnt_u.tolist()))
            bad += not ok
            rec = dict(sym=sym, day=day, rows=r["book_rows"], kernel_n=kn, probe_n=r["n"], kernel_usd=ku, probe_usd=r["usd"], equal=ok,
                       kernel_s=round(tk, 2), probe_s=r["account_s"], kernel_usd_exact=exact_u)
            fo.write(json.dumps(rec) + "\n")
            print(json.dumps(rec)[:900], flush=True)
    print("IDENT PASS" if not bad else f"IDENT FAIL {bad}", flush=True)


def trunc(store, walls, eps, outp, nsel, days, seed=978):
    """gate 2: features at random restricted frames equal the features computed on the store cut at each frame's τ."""
    rng = np.random.default_rng(seed)
    per = int(np.ceil(int(nsel) / len(days)))
    tot = bad = 0
    worst = []
    for a in days:
        sym, day = a.split(":")
        meta, A, S = load_store(f"{store}/{sym}/{day}.t956")
        X, M, E, FI = frames_of(walls, eps, sym, day)
        pre = (meta, A, S, X, M, E, FI)
        full, info = process(store, walls, eps, sym, day, pre=pre)
        pick = rng.choice(len(full["idx"]), min(per, len(full["idx"])), replace=False)
        for p in pick:
            fi = int(full["idx"][p])
            cut_o, _ = process(store, walls, eps, sym, day, cut_t=int(full["tau"][p]), sel=[fi], pre=pre)
            g0, g1_ = full["G"][p], cut_o["G"][0]
            same = np.array_equal(np.isnan(g0), np.isnan(g1_)) and np.array_equal(g0[~np.isnan(g0)], g1_[~np.isnan(g1_)])
            same &= bool(full["zl"][p] == cut_o["zl"][0])
            tot += 1
            if not same:
                bad += 1
                worst.append(dict(sym=sym, day=day, idx=fi, full=g0.tolist(), cut=g1_.tolist()))
    res = dict(frames=tot, mismatches=bad, examples=worst[:5])
    json.dump(res, open(outp, "w"), default=float)
    print(json.dumps(res, default=float)[:1500])
    print("TRUNC PASS" if not bad else "TRUNC FAIL", flush=True)


def counts(out, eps, outp):
    """pre-fit counts (critic A3 / C4), no label: per year, restricted live not-dirty frames and episodes, stratum (ZL ≥ 28 000 $,
    age ≥ 84 s) frames and episodes, full and gap-clean; coins, coin-days, the top-3-coins share."""
    import glob
    acc = {}
    GG = {}
    for p in sorted(glob.glob(f"{out}/feat/*/*.npz")):
        sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
        g = np.load(p)
        e = np.load(f"{eps}/{sym}/{day}.npz")
        o = np.argsort(e["id"])
        k = o[np.searchsorted(e["id"][o], g["ep"])]
        ok = ~e["dirty"][k]
        st = ok & (g["zl"] >= 28_000) & (g["age"] >= 84)
        y = day[:4]
        for line, cl in (("full", np.ones(len(ok), bool)), ("clean", g["clean"].astype(bool))):
            GG.setdefault((y, line), []).append((sym, g["G"][ok & cl].astype(np.float32)))
            for pop, m in (("restricted", ok & cl), ("stratum", st & cl)):
                a = acc.setdefault((y, line, pop), dict(frames={}, eps={}, days=set()))
                nf, ne = int(m.sum()), len(np.unique(g["ep"][m]))
                if nf:
                    a["frames"][sym] = a["frames"].get(sym, 0) + nf
                    a["eps"][sym] = a["eps"].get(sym, 0) + ne
                    a["days"].add((sym, day))
    res = {}
    for (y, line, pop), a in sorted(acc.items()):
        fr, ep = sum(a["frames"].values()), sum(a["eps"].values())
        t3f = sum(sorted(a["frames"].values())[::-1][:3])
        t3e = sum(sorted(a["eps"].values())[::-1][:3])
        res[f"{y} {line} {pop}"] = dict(frames=fr, episodes=ep, coins=len(a["frames"]), coin_days=len(a["days"]),
                                        top3_coins_share_frames=round(t3f / fr, 3) if fr else None, top3_coins_share_eps=round(t3e / ep, 3) if ep else None)
    feat = {}
    items = []
    for (y, line), L in sorted(GG.items()):
        items.append((f"{y} {line}", np.concatenate([x[1] for x in L])))
        if y == "2025":  # critic review 5: the 2025 column also without the top 3 coins (by restricted frames) — coin mix vs book format
            n = {}
            for sym, x in L:
                n[sym] = n.get(sym, 0) + len(x)
            top = sorted(n, key=n.get, reverse=True)[:3]
            items.append((f"{y} {line} no top-3 coins ({', '.join(top)})", np.concatenate([x[1] for x in L if x[0] not in top])))
    for key, G in items:
        for i, f in enumerate(GFEATS):
            x = G[:, i]
            fin = x[np.isfinite(x)]
            q = np.percentile(fin, [1, 50, 99]) if len(fin) else [np.nan] * 3
            feat.setdefault(f, {})[key] = [round(float(100 * np.mean(~np.isfinite(x))), 1), round(float(100 * np.mean(fin == 0)), 1)
                                                    if len(fin) else None] + [float(f"{v:.3g}") for v in q]
    res["feature_table (nan %, zero %, p1, p50, p99)"] = feat
    json.dump(res, open(outp, "w"), indent=1)
    print(json.dumps(res, indent=1))


if __name__ == "__main__":
    cmd, a = sys.argv[1], sys.argv[2:]
    opt = lambda k: a[a.index(k) + 1] if k in a else None  # noqa: E731
    pos = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or a[i - 1] not in ("--only", "--mem-gb", "--mb"))]
    if cmd == "run":
        run(pos[0], pos[1], pos[2], pos[3], int(pos[4]) if len(pos) > 4 else 3, set(opt("--only").split(",")) if opt("--only") else None,
            float(opt("--mem-gb")) if opt("--mem-gb") else None, tuple(map(float, opt("--mb").split(":"))) if opt("--mb") else None)
    elif cmd == "ident":
        ident(pos[0], pos[1], pos[2:])
    elif cmd == "counts":
        counts(pos[0], pos[1], pos[2])
    elif cmd == "zlcheck":
        zlcheck(pos[0], pos[1], pos[2:])
    elif cmd == "trunc":
        trunc(pos[0], pos[1], pos[2], pos[3], pos[4], pos[5:])
    else:
        sys.exit(__doc__)
