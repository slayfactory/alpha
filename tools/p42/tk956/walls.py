#!/usr/bin/env python3
"""TK-956 pass 2: every big wall on both sides of the book (within ±1,5 % of mid), its eat label (the TK-950 rule) and frames on the
approach with causal features.

  python3 walls.py <store dir> <out dir> [workers=6] [--only SYM] [--limit N]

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
  approach  the near best within 30 bps of c (from 3 ticks beyond it): frames every 250 ms while within 10 bps, every 2 s at 10–30 bps.
  clean     a step is skipped when the book is unverified (extract meta unv), crossed / empty, |mid − R| > 30 bps (the band guarantee), or a
            trade-id hole touches [τ − 30 s, τ + 3 s]; an episode with its eat / cancel moment in such a span is marked dirty.
Out: <out>/<sym>/<day>.npz (X float32 frames × FEATS, M = [episode id, τ, dist ticks]), <out>/episodes.jsonl, <out>/days.jsonl.
"""
import json
import os
import sys
import time
from multiprocessing import Pool

import numpy as np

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
FINE_BPS = 10.0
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


class Ep:
    __slots__ = ("id", "ask", "c", "t0", "P", "P_open", "norm_open", "t_eat10", "t_eat01", "why", "arr", "ht", "hz", "first_zone", "nfr", "dirty",
                 "t_end")

    def __init__(self, i, ask, c, t0, z, norm):
        self.id, self.ask, self.c, self.t0 = i, ask, c, t0
        self.P = self.P_open = z
        self.norm_open = norm
        self.t_eat10 = self.t_eat01 = None
        self.why = None
        self.arr = None
        self.ht, self.hz = [], []
        self.first_zone = None
        self.nfr = 0
        self.dirty = False
        self.t_end = None


def process(path, out_dir, forced=None):
    """forced: [(ask, c_abs_tick, t_open)] — episodes opened at fixed ticks (step 2: our L); wall detection off then."""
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
    nk = kmax - kmin + 1
    px = (np.arange(kmin, kmax + 1) + k0) * tick
    QB = np.zeros(nk, np.float64)
    QA = np.zeros(nk, np.float64)
    tr_t = c.get("tr_t", np.zeros(0, np.int64))
    tr_k = c.get("tr_k", np.zeros(0, np.int64)) - kmin
    tr_usd = c.get("tr_q", np.zeros(0, np.int64)) * sc * ((tr_k + kmin + k0) * tick)
    tr_sell = c.get("tr_bm", np.zeros(0, bool)).astype(bool)
    cs_s = np.concatenate([[0.0], np.cumsum(np.where(tr_sell, tr_usd, 0.0))])
    cs_b = np.concatenate([[0.0], np.cumsum(np.where(~tr_sell, tr_usd, 0.0))])
    if d0 is not None:
        t_lo, t_frames, t_hi = d0 - H + WARM, d0, d0 + 24 * H
    else:  # a step-2 window: frames from the window start
        t_lo, t_frames, t_hi = int(meta["w0"]) - int(meta.get("pre", 0)), int(meta["w0"]), int(meta["w1"])
    taus = np.arange(t_lo, t_hi, STEP, dtype=np.int64)
    ng = len(taus)
    tri = np.searchsorted(tr_t, taus, "left")  # trades before τ
    CS = cs_s[tri]
    CB = cs_b[tri]
    unv = [tuple(x) for x in meta["cov"]["unv"]]
    holes = [(a - 30_000, b + 3_000) for a, b, _ in meta.get("tr_holes", [])]
    if meta.get("tr_holes_n", 0) > len(meta.get("tr_holes", [])):
        holes.append((t_lo, t_hi))
    bad_g = np.zeros(ng, bool)
    for a, b in unv + holes:
        bad_g[np.searchsorted(taus, a, "left"): np.searchsorted(taus, b, "right")] = True

    def is_bad(t0, t1):
        g0, g1 = np.searchsorted(taus, t0, "left"), np.searchsorted(taus, t1, "right")
        return bool(bad_g[g0:g1].any())

    # 1-min NATR (mean true range of the last 60 complete minutes, bps), per grid step
    natr_g = np.full(ng, np.nan)
    if len(tr_t):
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
        natr_g = np.where(cnt >= 10, (cs1[mm] - cs1[np.maximum(mm - 60, 0)]) / np.maximum(cnt, 1), np.nan)

    def flow_at(ask, ci, a, b):
        i0, i1 = np.searchsorted(tr_t, a, "left"), np.searchsorted(tr_t, b, "left")
        if i1 <= i0:
            return 0.0
        sel = (np.abs(tr_k[i0:i1] - ci) <= 2) & ((~tr_sell[i0:i1]) if ask else tr_sell[i0:i1])
        return float(tr_usd[i0:i1][sel].sum())

    n = len(bt)
    bt_l, bk_l, bq_l, bb_l = bt.tolist(), (bk - kmin).tolist(), (bq * sc).tolist(), bb_.tolist()
    at_l, alo_l, ahi_l = at.tolist(), (alo - kmin).tolist(), (ahi - kmin).tolist()
    na = len(at_l)
    i = j = 0
    best_b = best_a = None

    def find_bb(start):
        start = min(start, nk - 1)
        lo = max(start - 2048, 0)
        nz = np.flatnonzero(QB[lo: start + 1])
        if len(nz):
            return lo + int(nz[-1])
        nz = np.flatnonzero(QB[: start + 1])
        return int(nz[-1]) if len(nz) else None

    def find_ba(start):
        start = max(start, 0)
        hi = min(start + 2048, nk - 1)
        nz = np.flatnonzero(QA[start: hi + 1])
        if len(nz):
            return start + int(nz[0])
        nz = np.flatnonzero(QA[start:])
        return start + int(nz[0]) if len(nz) else None

    mid_h = np.full(ng, np.nan)
    rows_h = np.zeros(ng, np.int64)
    D = None
    samp = {False: None, True: None}  # ring buffers of W5 profiles
    samp_t = {False: None, True: None}
    samp_n = {False: 0, True: 0}
    RING = NORM_WIN // SAMPLE_EVERY + 40
    normal = {False: None, True: None}
    nl_side = {False: np.nan, True: np.nan}
    ns_side = {False: np.nan, True: np.nan}
    norm_t = None
    E = {False: [], True: []}  # open episodes per side
    EC = {False: np.zeros(0, np.int64), True: np.zeros(0, np.int64)}
    all_eps = []
    raw = []
    epid = 0
    detect = forced is None
    forced = sorted(forced or [], key=lambda x: x[2])
    fi = 0
    oppwall = {False: 0.0, True: 0.0}
    nwalls = {False: np.zeros(0, np.int64), True: np.zeros(0, np.int64)}
    vbuf = None
    stats = dict(steps=0, skipped_bad=0, skipped_far=0, skipped_book=0, sec_checked=0)

    def profile(ask):
        vbuf[:] = 0.0
        if ask:
            seg = QA[best_a: best_a + D + 3] * px[best_a: best_a + D + 3]
        else:
            lo_ = max(best_b - D - 2, 0)
            seg = (QB[lo_: best_b + 1] * px[lo_: best_b + 1])[::-1]
        vbuf[2: 2 + len(seg)] = seg
        cs = np.cumsum(vbuf)
        return cs[4: 5 + D] - np.concatenate([[0.0], cs[: D]])

    for g in range(ng):
        tau = int(taus[g])
        while True:
            nt = bt_l[i] if i < n else None
            ta = at_l[j] if j < na else None
            if ta is not None and ta < tau and (nt is None or ta <= nt):
                lo, hi = alo_l[j], ahi_l[j]
                if lo > 0:
                    QB[:lo] = 0.0
                    QA[:lo] = 0.0
                QB[hi + 1:] = 0.0
                QA[hi + 1:] = 0.0
                if best_b is not None and not (lo <= best_b <= hi):
                    best_b = find_bb(hi)
                if best_a is not None and not (lo <= best_a <= hi):
                    best_a = find_ba(lo)
                j += 1
                continue
            if nt is None or nt >= tau:
                break
            if rs[i]:
                QB[:] = 0.0
                QA[:] = 0.0
                best_b = best_a = None
            k, q = bk_l[i], bq_l[i]
            if bb_l[i]:
                QB[k] = q
                if q > 0:
                    if best_b is None or k > best_b:
                        best_b = k
                elif k == best_b:
                    best_b = find_bb(k)
            else:
                QA[k] = q
                if q > 0:
                    if best_a is None or k < best_a:
                        best_a = k
                elif k == best_a:
                    best_a = find_ba(k)
            i += 1
        rows_h[g] = i
        stats["steps"] += 1
        if best_b is None or best_a is None or best_b >= best_a:
            stats["skipped_book"] += 1
            continue
        bbp, bap = px[best_b], px[best_a]
        mid = (bbp + bap) / 2
        mid_h[g] = mid
        if j > 0:
            Rk = (alo_l[j - 1] + ahi_l[j - 1]) / 2
            if abs(Rk - (best_b + best_a) / 2) > 0.003 * (Rk + kmin + k0):
                stats["skipped_far"] += 1
                continue
        if bad_g[g]:
            stats["skipped_bad"] += 1
            continue
        if D is None:
            D = max(int(np.ceil(BAND * mid / tick)), 6)
            vbuf = np.zeros(D + 7)
            for s in (False, True):
                samp[s] = np.zeros((RING, D + 1), np.float32)
                samp_t[s] = np.full(RING, -1, np.int64)
        sec = tau % 1000 == 0
        if tau % SAMPLE_EVERY == 0:
            for ask in (False, True):
                r = samp_n[ask] % RING
                samp[ask][r] = profile(ask)
                samp_t[ask][r] = tau
                samp_n[ask] += 1
        if norm_t is None or tau - norm_t >= NORM_EVERY:
            for ask in (False, True):
                sel = (samp_t[ask] >= tau - NORM_WIN) & (samp_t[ask] <= tau - NORM_GAP)
                if sel.sum() >= 300:
                    M5 = np.median(samp[ask][sel], axis=0)
                    normal[ask] = M5
                    nl_side[ask] = float(np.mean(M5[: min(20, len(M5))])) / 5 + EPS
                    ns_side[ask] = float(M5[::5].sum()) + EPS
                else:
                    normal[ask] = None
            norm_t = tau
        if normal[False] is None or normal[True] is None:
            continue
        if sec:
            stats["sec_checked"] += 1
            for ask in (False, True):
                M5 = normal[ask]
                w5 = profile(ask)
                thr = K * np.maximum(M5, M5[min(2, D)] / 4 + EPS)
                ratio = K * w5 / thr
                w50 = int(np.ceil(50e-4 * mid / tick))
                oppwall[ask] = float(ratio[: min(D + 1, w50 + 1)].max())
                big = np.flatnonzero(w5 >= thr)
                if len(big):
                    lm = np.array([w5[d] >= w5[max(d - 2, 0): d + 3].max() for d in big.tolist()], bool)
                    cand = big[lm]
                else:
                    cand = big
                cabs_all = (best_a + cand) if ask else (best_b - cand)
                nwalls[ask] = cabs_all
                if detect and len(cand):
                    for d, cabs in zip(cand.tolist(), cabs_all.tolist()):
                        if len(EC[ask]) and np.abs(EC[ask] - cabs).min() <= 2:
                            continue
                        e = Ep(epid, ask, cabs, tau, float(w5[d]), float(thr[d] / K))
                        epid += 1
                        E[ask].append(e)
                        EC[ask] = np.append(EC[ask], cabs)
                        all_eps.append(e)
        while not detect and fi < len(forced) and forced[fi][2] <= tau:
            ask, cabs_abs, _t = forced[fi]
            ci = int(cabs_abs - k0 - kmin)
            fi += 1
            if not (0 <= ci < nk):
                continue
            Qs = QA if ask else QB
            z = float((Qs[ci - 2: ci + 3] * px[ci - 2: ci + 3]).sum())
            d = (ci - best_a) if ask else (best_b - ci)
            M5 = normal[ask]
            nm = float(max(M5[min(max(d, 0), D)], M5[min(2, D)] / 4 + EPS))
            e = Ep(epid, ask, ci, tau, z, nm)
            epid += 1
            E[ask].append(e)
            EC[ask] = np.append(EC[ask], ci)
            all_eps.append(e)
        for ask in (False, True):
            if not E[ask]:
                continue
            Qs = QA if ask else QB
            cs_ = EC[ask]
            near = best_a if ask else best_b
            distk = (cs_ - near) if ask else (near - cs_)
            dbps = distk * tick / px[cs_] * 1e4
            watch = (distk >= -3) & (dbps <= WATCH_BPS)
            if not sec and not watch.any():
                continue
            idx = np.flatnonzero(watch) if not sec else np.arange(len(cs_))
            ii = np.clip(cs_[idx][:, None] + OFF5, 0, nk - 1)
            zl = (Qs[ii] * px[ii]).sum(axis=1)
            drop = []
            for jj, e_i in enumerate(idx.tolist()):
                e = E[ask][e_i]
                z = float(zl[jj])
                if z > e.P:
                    e.P = z
                dk = int(distk[e_i])
                db = float(dbps[e_i])
                if watch[e_i]:
                    e.ht.append(tau)
                    e.hz.append(z)
                if e.arr is None and dk <= 2:
                    e.arr = tau
                end = None
                if e.t_eat10 is None and z <= 0.10 * e.P:
                    f10 = flow_at(ask, e.c, tau - 10_000, tau)
                    e.dirty |= is_bad(tau - 10_000, tau)
                    if f10 >= EAT_FILL * (e.P - z):
                        e.t_eat10 = tau
                    else:
                        end = "cancel"
                if e.t_eat10 is not None and e.t_eat01 is None and z <= 0.01 * e.P:
                    if flow_at(ask, e.c, tau - 10_000, tau) >= EAT_FILL * (e.P - z):
                        e.t_eat01 = tau
                if end is None:
                    if dk < -3:
                        end = "through"
                    elif abs(px[e.c] / mid - 1) > BAND:
                        end = "out"
                    elif e.t_eat10 is not None and (tau - e.t_eat10 >= POST or e.t_eat01 is not None):
                        end = "eaten"
                if end is not None:
                    e.why, e.t_end = end, tau
                    drop.append(e_i)
                    continue
                if e.dirty or tau < t_frames or not (-3 <= dk and db <= ZONE_BPS):
                    continue
                if db > FINE_BPS and tau % 2000 != 0:
                    continue
                if e.first_zone is None:
                    e.first_zone = tau
                M5 = normal[ask]
                dd = min(max(dk, 0), D)
                nrm = float(max(M5[dd], M5[min(2, D)] / 4 + EPS))
                cc = e.c
                w30 = max(int(round(30e-4 * px[cc] / tick)), 4)
                o10 = max(int(round(10e-4 * mid / tick)), 1)
                w50 = max(int(round(50e-4 * mid / tick)), 1)
                if ask:
                    beyond = float((QA[cc + 3: cc + 3 + w30] * px[cc + 3: cc + 3 + w30]).sum())
                    opp10 = float((QB[max(best_b - o10, 0): best_b + 1] * px[max(best_b - o10, 0): best_b + 1]).sum())
                    btw = float((QA[best_a: max(cc - 2, best_a)] * px[best_a: max(cc - 2, best_a)]).sum())
                else:
                    a0 = max(cc - 2 - w30, 0)
                    beyond = float((QB[a0: max(cc - 2, 0)] * px[a0: max(cc - 2, 0)]).sum())
                    opp10 = float((QA[best_a: best_a + o10 + 1] * px[best_a: best_a + o10 + 1]).sum())
                    btw = float((QB[cc + 3: best_b + 1] * px[cc + 3: best_b + 1]).sum())
                sums = []
                for w in (o10, w50):
                    sb = float((QB[max(best_b - w, 0): best_b + 1] * px[max(best_b - w, 0): best_b + 1]).sum())
                    sa = float((QA[best_a: best_a + w + 1] * px[best_a: best_a + w + 1]).sum())
                    sums.append((sa, sb) if ask else (sb, sa))
                qb_, qa_ = QB[best_b] * bbp, QA[best_a] * bap
                nq, oq = (qa_, qb_) if ask else (qb_, qa_)
                nw = int((np.abs(nwalls[ask] - near) <= w50).sum()) - 1
                raw.append((g, e.id, int(ask), dk, db, z, e.P, nrm, nl_side[ask], nl_side[not ask], (ns_side[False] + ns_side[True]) / 2,
                            1e4 * (bap - bbp) / mid, mid, beyond, w30, opp10, o10, sums[0][0], sums[0][1], o10, sums[1][0], sums[1][1], w50,
                            btw, nq, oq, oppwall[not ask], nw, (tau - e.t0) / 1000, e.P_open / e.norm_open, cc))
                e.nfr += 1
            if drop:
                keep = np.ones(len(E[ask]), bool)
                keep[drop] = False
                E[ask] = [x for x, kk in zip(E[ask], keep) if kk]
                EC[ask] = EC[ask][keep]
    for ask in (False, True):
        for e in E[ask]:
            e.why = "open_end"
    epi = {e.id: e for e in all_eps}
    rec = []
    for e in all_eps:
        if e.first_zone is None and detect:
            continue
        rec.append(dict(sym=sym, day=day, id=e.id, ask=e.ask, c=int(e.c + kmin + k0), px=float(px[e.c]), t0=e.t0, P=e.P, P_open=e.P_open,
                        norm_open=e.norm_open, t_eat10=e.t_eat10, t_eat01=e.t_eat01, why=e.why, t_end=e.t_end, arr=e.arr,
                        first_zone=e.first_zone, nfr=e.nfr, dirty=e.dirty))
    summ = dict(sym=sym, day=day, episodes=len(all_eps), approached=len(rec), frames=len(raw), **stats)
    if raw:
        X, Mx = features(np.array(raw, np.float64), taus, mid_h, rows_h, CS, CB, tri, natr_g, epi, tr_t, tr_k, tr_usd, tr_sell, cs_s, cs_b)
        if out_dir:
            os.makedirs(f"{out_dir}/{sym}", exist_ok=True)
            np.savez_compressed(f"{out_dir}/{sym}/{day}.npz", X=X, M=Mx)
        summ["_X"], summ["_M"] = X, Mx
    return summ, rec


def features(R, taus, mid_h, rows_h, CS, CB, tri, natr_g, epi, tr_t, tr_k, tr_usd, tr_sell, cs_s, cs_b):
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
    for e_id in np.unique(ep):
        e = epi[int(e_id)]
        rows = np.flatnonzero(ep == e_id)
        tt = tau[rows]
        ht = np.array(e.ht, np.int64)
        hz = np.array(e.hz, np.float64)
        Pe = P[rows]

        def zb(dt_):
            k_ = np.searchsorted(ht, tt - dt_, "right") - 1
            return np.where(k_ >= 0, hz[np.maximum(k_, 0)], hz[0])
        X[rows, FI["dZL1_P"]] = (zl[rows] - zb(1000)) / Pe
        X[rows, FI["dZL3_P"]] = (zl[rows] - zb(3000)) / Pe
        dz = np.diff(hz, prepend=hz[0])
        cpos = np.concatenate([[0.0], np.cumsum(np.maximum(dz, 0))])
        cneg = np.concatenate([[0.0], np.cumsum(np.maximum(-dz, 0))])

        def win(cum, dt_):
            k1 = np.searchsorted(ht, tt, "right")
            k0_ = np.searchsorted(ht, tt - dt_, "right")
            return cum[k1] - cum[k0_]
        ci = cc[rows[0]]
        m = np.abs(tr_k - ci) <= 2
        m &= (~tr_sell) if e.ask else tr_sell
        tt_ = tr_t[m]
        cu = np.concatenate([[0.0], np.cumsum(tr_usd[m])])

        def fl(dt_):
            return cu[np.searchsorted(tt_, tt, "left")] - cu[np.searchsorted(tt_, tt - dt_, "left")]
        f1, f3, f10, f30 = fl(1000), fl(3000), fl(10_000), fl(30_000)
        X[rows, FI["towL1_P"]] = f1 / Pe
        X[rows, FI["towL3_P"]] = f3 / Pe
        X[rows, FI["cancL3_P"]] = np.maximum(zb(3000) - zl[rows] - f3, 0) / Pe
        arr = e.arr if e.arr is not None else 1 << 62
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


def main(store, out, workers=6, only=None, limit=None):
    os.makedirs(out, exist_ok=True)
    done = set()
    if os.path.exists(f"{out}/days.jsonl"):
        done = {(d["sym"], d["day"]) for d in map(json.loads, open(f"{out}/days.jsonl")) if "err" not in d}
    jobs = []
    for m in map(json.loads, open(f"{store}/meta.jsonl")):
        if m.get("status") != "ok" or (m["sym"], m["day"]) in done or (only and m["sym"] not in only):
            continue
        jobs.append((f"{store}/{m['sym']}/{m['day']}.t956", out))
    if limit:
        jobs = jobs[:limit]
    t0 = time.time()
    with Pool(workers) as p, open(f"{out}/days.jsonl", "a") as fd, open(f"{out}/episodes.jsonl", "a") as fe:
        for k, (s, rec) in enumerate(p.imap_unordered(one, jobs)):
            fd.write(json.dumps(s, default=str) + "\n")
            for r in rec:
                fe.write(json.dumps(r, default=str) + "\n")
            fd.flush()
            fe.flush()
            if (k + 1) % 50 == 0:
                print(f"{k + 1}/{len(jobs)} {time.time() - t0:.0f}s", flush=True)
    print(f"done {len(jobs)} in {time.time() - t0:.0f}s", flush=True)


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = lambda k: a[a.index(k) + 1] if k in a else None  # noqa: E731
    pos = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or a[i - 1] not in ("--only", "--limit"))]
    main(pos[0], pos[1], int(pos[2]) if len(pos) > 2 else 6, set(opt("--only").split(",")) if opt("--only") else None,
         int(opt("--limit")) if opt("--limit") else None)
