#!/usr/bin/env python3
"""TK-988 simulator (prereg `kb/task/TK-988/prereg.md`): the three entries of the owner («до либо в нее») and the exits on the TK-956 order-book store.

Everything is q-space: d = +1 long (ask wall under the 60-min high), d = −1 short. Ticks are store-frame indices (`px[k]`); a store day is the dict `A`
of `tk977.run.store_arrays` plus its meta `S`; the same functions run the synthetic plant (`plant.py`).

Stage 1 (triggers) and the path / exit rounds are in `drv.py`.
Entries    M market before the wall · L resting limit before the wall · I marketable limit into the wall (+ the no-wall base: M, L)
Exits      W wall-tied (x1 pulled, x2 refilled, x3 back under) · P plain; both: target (maker, a print ≥ 1 tick through), hard stop 1 N, cap 60 min.
Tie order inside one 100-ms step: stop, x1, x2, x3, cap. A target print earlier than another exit's arrival (t + 4 ms) wins.
"""
import os

import numpy as np
from numba import njit

from bk import queries2

STEP = 100            # grid, ms
LAT = 4               # order arrival after the decision, ms (В-162)
T_MS = int(os.environ.get("TK988_T_MS", 10_000))   # the wall must have stood (T); env override only for an amendment
D_BPS = 10.0          # «within D under the wall» (D) — or 3 ticks, whichever is wider
D_TICKS = 3
WALL_MIN = 12_500.0   # $ of the 5 levels c ± 2
ZONE = (-100.0, 5.0)  # bps from L
POS = 2_500.0
F10_SHARE = 0.5
REFILL = 1.5
STOP_N = 1.0          # × N
CAP_MS = int(os.environ.get("TK988_CAP_MS", 3_600_000))   # time cap; env override only for an amendment
LIFE_MS = 60_000
SPAN = CAP_MS + 60_000
FEE_T, FEE_M = 3.5, 1.4
INF = np.iinfo(np.int64).max
EXIT_NAMES = {0: "none", 1: "x1 pulled", 2: "x2 refilled", 3: "x3 back under", 4: "stop", 5: "cap", 6: "target", 7: "hole"}
PRE_MS = 10_000       # Amendment 2 (7a): the moment needs the book clean from t_g − 10 s (the F10 window) …
POST_MS = 65_000      # … to t_g + 65 s (arrival + the 60-s life of the limit)


# ---------------------------------------------------------------- query builder (TK-977 `Q` with the three extras)
class Qb:
    def __init__(self):
        self.b = []

    def add(self, t, d=0, mode=0, amt=None, c=None, side=None, qk=None, qlo=None, qhi=None):
        t = np.asarray(t, np.int64)
        n = len(t)

        def full(x, dt, v):
            return np.full(n, v, dt) if x is None else np.broadcast_to(np.asarray(x, dt), (n,))

        self.b.append((t, full(d, np.int64, 0), full(mode, np.int64, 0), full(amt, np.float64, 1.0), full(c, np.int64, -1),
                       full(side, np.int64, 0), full(qk, np.int64, -1), full(qlo, np.int64, -1), full(qhi, np.int64, -1)))
        return len(self.b) - 1

    def run(self, A):
        keys = ("bb", "ba", "far", "avg", "flag", "zl", "alt", "qsz", "qk", "dep", "mw5")
        if not self.b:
            return []
        cat = [np.concatenate([x[k] for x in self.b]) for k in range(9)]
        o = np.argsort(cat[0], kind="stable")
        r = queries2(A["bt"], A["bk"], A["bq"], A["bbid"], A["rs"], A["at"], A["alo"], A["ahi"], A["px"], A["koff"], A["tr_t"], A["tr_k"],
                     A["tr_q"], A["tr_sell"], A["tr_p"], cat[0][o], cat[1][o], cat[2][o], np.ascontiguousarray(cat[3][o].reshape(-1, 1), np.float64),
                     cat[4][o], cat[5][o], cat[6][o], cat[7][o], cat[8][o])
        inv = np.empty_like(o)
        inv[o] = np.arange(len(o))
        r = [x[inv] for x in r]
        out, p = [], 0
        for x in self.b:
            n = len(x[0])
            out.append({k: (v[p:p + n, 0] if v.ndim == 2 else v[p:p + n]) for k, v in zip(keys, r)})
            p += n
        return out


# ---------------------------------------------------------------- numba pieces
@njit(cache=True)
def limit_fill(tr_t, tr_k, tr_q, tr_sell, t_arr, t_cancel, kq, d, qahead, qty):
    """A resting order at tick kq (bid for d = +1) arrived at t_arr. Adverse aggressor prints (sells for d = +1) at kq add to the cumulative
    quantity; filled when it reaches qahead + qty, or when one prints strictly through. Returns (fill time or −1, cumulative at the end)."""
    n = tr_t.shape[0]
    i = np.searchsorted(tr_t, t_arr, side="right")
    cum = 0.0
    while i < n and tr_t[i] <= t_cancel:
        adverse = tr_sell[i] if d == 1 else (not tr_sell[i])
        if adverse:
            k = tr_k[i]
            if (d == 1 and k < kq) or (d == -1 and k > kq):
                return tr_t[i], cum
            if k == kq:
                cum += tr_q[i]
                if cum >= qahead + qty:
                    return tr_t[i], cum
        i += 1
    return -1, cum


@njit(cache=True)
def target_scan(tr_t, tr_k, tr_sell, t_from, t_to, kT, d):
    """First print after t_from (≤ t_to) that lifts a resting sell at tick kT (long: a buy aggressor at ≥ kT + 1; short mirrored)."""
    n = tr_t.shape[0]
    i = np.searchsorted(tr_t, t_from, side="right")
    while i < n and tr_t[i] <= t_to:
        if d == 1:
            if (not tr_sell[i]) and tr_k[i] >= kT + 1:
                return tr_t[i]
        else:
            if tr_sell[i] and tr_k[i] <= kT - 1:
                return tr_t[i]
        i += 1
    return -1


@njit(cache=True)
def exit_scan(gt, bb, ba, zl, d, c, S0, stop_px, t_cap, t_cancel, wall, px, refill):
    """First exit decision on the 100-ms path: (index, kind) kind 1 pulled · 2 refilled · 3 back under · 4 stop · 5 cap; (−1, 0) none."""
    consumed = False
    n = gt.shape[0]
    for i in range(n):
        t = gt[i]
        b_ = bb[i]
        a_ = ba[i]
        if b_ < 0 or a_ < 0 or b_ >= a_:
            if t >= t_cap:
                return i, 5
            continue
        ex = b_ if d == 1 else a_
        nr = a_ if d == 1 else b_
        if d * (px[ex] - stop_px) <= 0:
            return i, 4
        if wall:
            if t >= t_cancel:
                return i, 1
            if zl[i] >= refill * S0:
                return i, 2
            if d * (nr - (c + 2 * d)) >= 0:
                consumed = True
            if consumed and d * (ex - c) < 0:
                return i, 3
        if t >= t_cap:
            return i, 5
    return -1, 0


def covered2(t, S, span=SPAN):
    ok = (t >= S["d0"]) & (t + span <= S["t_hi"])
    for a, b in S["bad"]:
        ok &= ~((t <= b) & (t + span >= a))
    return ok


def covered_win(t, S):
    """Amendment 2 rule (7a): [t − 10 s, t + 65 s] inside the store day and clear of unverified spans / trade-id holes."""
    return covered2(t - PRE_MS, S, PRE_MS + POST_MS)


def t_hole_after(S, t):
    """start of the first unverified span / hole after t, else the end of the store day (Amendment 2 rule 7b: the trade is censored there)."""
    a = [int(x) for x, y in S["bad"] if x > t]
    return min(a + [int(S["t_hi"])])


def tick_of(price, d, S):
    """store-frame tick of a target price: long → the first tick ≥ price, short → the last tick ≤ price."""
    off = S["k0"] + S["kmin"]
    x = price / S["tick"]
    return (np.ceil(x - 1e-9) if d == 1 else np.floor(x + 1e-9)).astype(np.int64) - off


# ---------------------------------------------------------------- stage 2–4: entries, paths, exits
def next_batch(A, t):
    """first book-row time ≥ t, + 1 ms (rows with t ≤ that batch applied); none → t (TK-977 `next_batch`)."""
    k = np.searchsorted(A["bt"], t, "left")
    return np.where(k < len(A["bt"]), A["bt"][np.minimum(k, len(A["bt"]) - 1)] + 1, t)


def band_of(x):
    return np.where(x < -50, 0, np.where(x < -10, 1, 2))


def base_moments(A, S, lv, theta=0.45):
    """The no-wall base (prereg § Base), built per θ (critic C3): per side and band the first 1-s grid time of a 15-min cluster where the near best is in the
    band (L valid, age ≥ 5, NATR(30) ≥ θ) with no 5-level window ≥ 12 500 $ on the break side between the near best and L + 5 bps. Flags: `clean` (t < cut),
    `entered` (the previous second was out of this band), `b045` / `b1` (the moment belongs to the θ = 0.45 / θ = 1 build). Returns (moments, n candidates)."""
    m_lo = S["d0"] // 60000
    mins = np.arange(m_lo, m_lo + 1440)
    t0s = mins * 60000
    Lm = lv.at(t0s)
    ok = Lm["valid"] & (Lm["natr"] >= theta)
    mins = mins[ok]
    if not len(mins):
        base_moments.dropped = {0.45: 0, 1.0: 0}
        return [], 0
    tg = (mins[:, None] * 60000 + 1000 * np.arange(60)[None, :]).ravel()
    q = Qb()
    b = q.add(tg)
    st = q.run(A)[b]
    L = lv.at(tg)
    px = A["px"]
    okb = (st["bb"] >= 0) & (st["ba"] >= 0) & (st["bb"] < st["ba"])
    cand = []
    for d in (1, -1):
        near = st["ba"] if d == 1 else st["bb"]
        Lp = L["hi"] if d == 1 else L["lo"]
        age = L["agehi"] if d == 1 else L["agelo"]
        pn = px[np.clip(near, 0, len(px) - 1)]
        with np.errstate(all="ignore"):
            x = d * (pn - Lp) / Lp * 1e4
        inb = okb & (age >= 5) & (x >= -100) & (x <= 5)
        band = np.where(inb, band_of(x), -1)
        prev = np.r_[-2, band[:-1]]
        prev = np.where(np.r_[False, tg[1:] == tg[:-1] + 1000], prev, -2)
        mi = tg // 60000
        for bd in range(3):
            sel = np.flatnonzero(band == bd)
            if not len(sel):
                continue
            fm = sel[np.r_[True, mi[sel][1:] != mi[sel][:-1]]]      # first in-band second of each minute (natr is constant within a minute)
            for i in fm:
                cand.append((d, bd, int(tg[i]), float(Lp[i]), float(L["natr"][i]), int(near[i]), float(x[i]), bool(prev[i] != bd)))
    if not cand:
        base_moments.dropped = {0.45: 0, 1.0: 0}
        return [], 0
    n = len(cand)
    tt = np.array([c[2] for c in cand], np.int64)
    dd = np.array([c[0] for c in cand], np.int64)
    nr = np.array([c[5] for c in cand], np.int64)
    kL5 = np.array([tick_of(c[3] * (1 + c[0] * 5e-4), c[0], S) for c in cand], np.int64)
    lo = np.where(dd == 1, nr + 2, np.minimum(kL5, nr - 2))
    hi = np.where(dd == 1, np.maximum(kL5, nr + 2), nr - 2)
    q = Qb()
    b = q.add(tt, 0, 0, None, None, np.where(dd == 1, 1, 0), None, np.maximum(lo, 2), hi)
    r = q.run(A)[b]
    free = ~(np.nan_to_num(r["mw5"]) >= WALL_MIN)
    cw = covered_win(tt, S)
    order = np.argsort(tt, kind="stable")
    out = {}
    seen = {0.45: set(), 1.0: set()}
    ndrop = {0.45: 0, 1.0: 0}
    for i in order:
        if not free[i]:
            continue
        d, bd, t, Lp, natr, near, x, ent = cand[i]
        key = (d, bd, t // 900_000)
        for th in (0.45, 1.0):
            if natr >= th and key not in seen[th]:
                seen[th].add(key)
                if not cw[i]:       # Amendment 2 (7a): the first moment of the cluster fails the window → the cluster is dropped and counted, not replaced
                    ndrop[th] += 1
                    continue
                m = out.setdefault((d, bd, t), dict(d=d, band=bd, t=t, L=Lp, natr=natr, x=x, clean=bool(t < S["cut"]), entered=ent, b045=False, b1=False))
                m["b045" if th == 0.45 else "b1"] = True
    base_moments.dropped = ndrop
    return list(out.values()), n


def price_entries(A, S, jobs):
    """jobs: dicts with d, t_g, c (or −1), kind 'M' / 'L' / 'I'. Fills the entry quotes at the arrival (a) and at the first book row at / after it (b).
    L pricing b keeps the price (tick) of pricing a and reads the queue / the crossing on the b row (critic C1)."""
    q = Qb()
    ref = []
    for j in jobs:
        ta = np.array([j["t_g"] + LAT], np.int64)
        tb = next_batch(A, ta)
        j["t_arr"] = {"a": int(ta[0]), "b": int(tb[0])}
        for tag, tq in (("a", ta), ("b", tb)):
            if j["kind"] == "L":
                if tag == "a":
                    ref.append((j, "a", q.add(tq, j["d"], 0, 0.0, None, None, -2)))
            elif j["kind"] == "I":
                ref.append((j, tag, q.add(tq, j["d"], 0, POS, None, None, j["c"])))
                if tag == "b":
                    ref.append((j, "zb", q.add(tq, 0, 0, None, j["c"], 1 if j["d"] == 1 else 0)))
            else:
                ref.append((j, tag, q.add(tq, j["d"], 0, POS)))
    res = q.run(A)
    for j, tag, b in ref:
        j.setdefault("q", {})[tag] = {k: (v[0] if len(v) else np.nan) for k, v in res[b].items()}
    q2 = Qb()
    ref2 = []
    for j in jobs:
        if j["kind"] == "L":
            qa = j["q"]["a"]
            if np.isfinite(qa["qsz"]) and qa["qk"] >= 0:
                ref2.append((j, q2.add(np.array([j["t_arr"]["b"]], np.int64), j["d"], 0, POS, None, None, int(qa["qk"]))))
    res2 = q2.run(A)
    for j, b in ref2:
        j["q"]["b"] = {k: (v[0] if len(v) else np.nan) for k, v in res2[b].items()}


def entry_fill(A, S, j, tag):
    """-> dict(px, qty, taker, t_fill, status) for pricing `tag` of job j; status 'ok' or the reason it is no trade."""
    d, kind = j["d"], j["kind"]
    qd = j["q"].get(tag)
    if kind in ("M", "I"):
        ok = np.isfinite(qd["avg"]) and not qd["far"] and qd["flag"] == 0
        if kind == "I":
            ok = ok and np.isfinite(qd["dep"]) and qd["dep"] >= POS
        if not ok:
            return dict(status="no depth" if not qd["far"] else "far")
        return dict(status="ok", px=float(qd["avg"]), qty=POS / float(qd["avg"]), taker=True, t_fill=j["t_arr"][tag])
    # L: the price is the best own-side level of pricing a (tick kq)
    qa = j["q"]["a"]
    if not np.isfinite(qa["qsz"]) or qa["qk"] < 0 or qa["far"]:
        return dict(status="no order")
    kq = int(qa["qk"])
    pxq = float(A["px"][kq])
    qty = POS / pxq
    qahead = float(qa["qsz"])
    if tag == "b":
        qb = j["q"].get("b")
        if qb is None or qb["far"] or not np.isfinite(qb["qsz"]):
            return dict(status="no order")
        near = qb["ba"] if d == 1 else qb["bb"]
        if near >= 0 and d * (kq - near) >= 0:      # the row at arrival already crosses our price: a taker fill, walk capped at our limit
            if np.isfinite(qb["dep"]) and qb["dep"] >= POS and np.isfinite(qb["avg"]) and qb["flag"] == 0:
                return dict(status="ok", px=float(qb["avg"]), qty=POS / float(qb["avg"]), taker=True, t_fill=j["t_arr"]["b"], crossed=True)
            return dict(status="crossed thin", crossed=True)
        qahead = float(qb["qsz"])
    t_arr = j["t_arr"][tag]
    t_cancel = min(t_arr + LIFE_MS, j["t_end_ep"], j["t_reach"])
    tf, cum = limit_fill(A["tr_t"], A["tr_k"], A["tr_q"], A["tr_sell"], t_arr, t_cancel, kq, d, qahead, qty)
    if tf < 0:
        return dict(status="unfilled", partial=bool(cum > qahead), kq=kq, t_cancel=int(t_cancel))
    return dict(status="ok", px=pxq, qty=qty, taker=False, t_fill=int(tf), kq=kq)
