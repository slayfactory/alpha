#!/usr/bin/env python3
"""TK-988 simulator (prereg `kb/task/TK-988/prereg.md`): the three entries of the owner («до либо в нее») and the exits on the TK-956 order-book store.

Everything is q-space: d = +1 long (ask wall under the 60-min high), d = −1 short. Ticks are store-frame indices (`px[k]`); a store day is the dict `A`
of `tk977.run.store_arrays` plus its meta `S`; the same functions run the synthetic plant (`plant.py`).

Entries    M market before the wall · L resting limit before the wall · I marketable limit into the wall (+ the no-wall base: M, L)
Exits      W wall-tied (x1 pulled, x2 refilled, x3 back under) · P plain; both: target (maker, a print ≥ 1 tick through), hard stop 1 N, cap 60 min.
Tie order inside one 100-ms step: stop, x1, x2, x3, cap. A target print earlier than another exit's arrival (t + 4 ms) wins.
"""
import numpy as np
from numba import njit

from bk import queries2

STEP = 100            # grid, ms
LAT = 4               # order arrival after the decision, ms (В-162)
T_MS = 10_000         # the wall must have stood (T)
D_BPS = 10.0          # «within D under the wall» (D) — or 3 ticks, whichever is wider
D_TICKS = 3
WALL_MIN = 12_500.0   # $ of the 5 levels c ± 2
ZONE = (-100.0, 5.0)  # bps from L
POS = 2_500.0
F10_SHARE = 0.5
REFILL = 1.5
STOP_N = 1.0          # × N
CAP_MS = 3_600_000
LIFE_MS = 60_000
SPAN = CAP_MS + 60_000
FEE_T, FEE_M = 3.5, 1.4
INF = np.iinfo(np.int64).max
EXIT_NAMES = {0: "none", 1: "x1 pulled", 2: "x2 refilled", 3: "x3 back under", 4: "stop", 5: "cap", 6: "target"}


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


def tick_of(price, d, S):
    """store-frame tick of a target price: long → the first tick ≥ price, short → the last tick ≤ price."""
    off = S["k0"] + S["kmin"]
    x = price / S["tick"]
    return (np.ceil(x - 1e-9) if d == 1 else np.floor(x + 1e-9)).astype(np.int64) - off


# ---------------------------------------------------------------- stage 1: the wall grid and the triggers
def wall_grid(A, S, E, lv, theta):
    """E: dict of arrays (one row per candidate episode of this coin-day; c in the store frame, t0, tend, why, dirty, first_zone, ask).
    Returns per episode a dict with the grid and the trigger indices for each theta; plus the funnel counters."""
    q = Qb()
    meta = []
    n = len(E["t0"])
    for i in range(n):
        d = 1 if E["ask"][i] else -1
        t_lo = max(E["t0"][i], E["first_zone"][i] - 5_000) if E["first_zone"][i] > 0 else E["t0"][i]
        t_lo = max(t_lo, E["t0"][i] + T_MS)
        t_hi = min(E["tend"][i], S["t_hi"] - SPAN, t_lo + 3 * 3_600_000)
        g = np.arange(t_lo, t_hi, STEP, dtype=np.int64) if t_hi > t_lo else np.zeros(0, np.int64)
        pre = np.arange(E["t0"][i], t_lo, 1_000, dtype=np.int64)  # coarse part before the grid: P_run / S0
        meta.append(dict(i=i, d=d, g=g, pre=pre, bg=-1, bp=-1))
        side = 1 if E["ask"][i] else 0
        if len(g):
            meta[-1]["bg"] = q.add(g, 0, 0, None, E["c"][i], side)
        if len(pre):
            meta[-1]["bp"] = q.add(pre, 0, 0, None, E["c"][i], side)
    res = q.run(A)
    for m in meta:
        m["st"] = res[m["bg"]] if m["bg"] >= 0 else None
        m["pre_max"] = float(np.nanmax(res[m["bp"]]["zl"])) if m["bp"] >= 0 and len(res[m["bp"]]["zl"]) and np.isfinite(res[m["bp"]]["zl"]).any() else 0.0
    return meta


def f10_series(A, c, d, g):
    """$ of aggressor prints that hit the wall (buys into an ask wall) at the levels c ± 2 in (g − 10 s, g] (rows with t < g)."""
    hit = (~A["tr_sell"]) if d == 1 else A["tr_sell"]
    sel = hit & (np.abs(A["tr_k"] - c) <= 2)
    t = A["tr_t"][sel]
    usd = A["tr_q"][sel] * A["tr_p"][sel]
    cs = np.r_[0.0, np.cumsum(usd)]
    return cs[np.searchsorted(t, g, "left")] - cs[np.searchsorted(t, g - 10_000, "left")]


def triggers(A, S, E, m, lv, theta, funnel):
    """The prereg's M / L trigger (index into the grid, −1 none) and the I trigger for one episode at one theta; funnel counts conditions cumulatively."""
    i, d, g, st = m["i"], m["d"], m["g"], m["st"]
    out = dict(ml=-1, into=-1)
    if st is None or not len(g):
        funnel["no grid"] += 1
        return out
    c = int(E["c"][i])
    px = A["px"]
    L = lv.at(g)
    Lp = L["hi"] if d == 1 else L["lo"]
    age = L["agehi"] if d == 1 else L["agelo"]
    pw = px[c] if 0 <= c < len(px) else np.nan
    xw = d * (pw - Lp) / Lp * 1e4
    bb, ba = st["bb"], st["ba"]
    near = ba if d == 1 else bb
    okb = (bb >= 0) & (ba >= 0) & (bb < ba)
    edge = c - 2 * d
    gap = d * (edge - near)
    pn = px[np.clip(near, 0, len(px) - 1)]
    dist_bps = np.abs(px[np.clip(edge, 0, len(px) - 1)] - pn) / pn * 1e4
    zl = st["zl"]
    zone = L["valid"] & (age >= 5) & (xw >= ZONE[0]) & (xw <= ZONE[1]) & (L["natr"] >= theta)
    cov = covered2(g, S)
    alive = (g < E["tend"][i]) & (not E["dirty"][i])
    base = okb & zone & cov & alive & (g - E["t0"][i] >= T_MS)
    ml = base & (zl >= WALL_MIN) & (gap >= 1) & ((dist_bps <= D_BPS) | (gap <= D_TICKS))
    # funnel (cumulative, per episode: does ANY grid point pass up to the condition)
    funnel["episodes"] += 1
    for name, mk in (("book ok", okb), ("+ zone / NATR / level", okb & zone), ("+ covered, alive, aged", base), ("+ wall ≥ 12 500 $", base & (zl >= WALL_MIN)),
                     ("+ near edge ≤ D", ml)):
        if mk.any():
            funnel[name] += 1
    if ml.any():
        out["ml"] = int(np.argmax(ml))
    # I trigger: the wall lost half of P_run to prints within 10 s, still stands (≥ 2 500 $), price not beyond the far edge
    prun = np.maximum(np.maximum.accumulate(np.nan_to_num(zl)), m["pre_max"])
    f10 = f10_series(A, c, d, g)
    far_edge = c + 2 * d
    inn = base & (prun >= WALL_MIN) & (f10 >= F10_SHARE * prun) & (zl >= POS) & (d * (near - far_edge) < 0)
    if inn.any():
        out["into"] = int(np.argmax(inn))
        funnel["into trigger"] += 1
    out["prun"] = prun
    return out


# ---------------------------------------------------------------- stage 2–4: entries, paths, exits
def next_batch(A, t):
    """first book-row time ≥ t, + 1 ms (rows with t ≤ that batch applied); none → t (TK-977 `next_batch`)."""
    k = np.searchsorted(A["bt"], t, "left")
    return np.where(k < len(A["bt"]), A["bt"][np.minimum(k, len(A["bt"]) - 1)] + 1, t)


def band_of(x):
    return np.where(x < -50, 0, np.where(x < -10, 1, 2))


def base_moments(A, S, lv, theta=0.45):
    """The no-wall base (prereg § Base): per side and band the first 1-s grid time of a 15-min cluster where the near best enters the band
    with no 5-level window ≥ 12 500 $ on the break side between the near best and L + 5 bps. Returns a list of dicts."""
    m_lo = S["d0"] // 60000
    mins = np.arange(m_lo, m_lo + 1440)
    t0s = mins * 60000
    ok = covered2(t0s, S) & (t0s < S["cut"])
    ok &= lv.at(t0s)["valid"] & (lv.at(t0s)["natr"] >= theta)
    mins = mins[ok]
    if not len(mins):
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
        x = d * (pn - Lp) / Lp * 1e4
        inb = okb & (age >= 5) & (x >= -100) & (x <= 5)
        band = band_of(x)
        mi = tg // 60000
        for bd in range(3):
            sel = np.flatnonzero(inb & (band == bd))
            if not len(sel):
                continue
            # first in-band grid point of each minute
            fm = sel[np.r_[True, mi[sel][1:] != mi[sel][:-1]]]
            for i in fm:
                cand.append((d, bd, int(tg[i]), float(Lp[i]), float(L["natr"][i]), int(near[i]), float(x[i])))
    if not cand:
        return [], 0
    q = Qb()
    n = len(cand)
    tt = np.array([c[2] for c in cand], np.int64)
    dd = np.array([c[0] for c in cand], np.int64)
    nr = np.array([c[5] for c in cand], np.int64)
    kL5 = np.array([tick_of(c[3] * (1 + d_ * 5e-4), c[0], S) for c, d_ in zip(cand, dd)], np.int64)
    lo = np.where(dd == 1, nr + 2, kL5 - 0)
    hi = np.where(dd == 1, kL5, nr - 2)
    lo = np.where(dd == 1, nr + 2, np.minimum(kL5, nr - 2))
    hi = np.where(dd == 1, np.maximum(kL5, nr + 2), nr - 2)
    side = np.where(dd == 1, 1, 0)
    b = q.add(tt, 0, 0, None, None, side, None, np.maximum(lo, 2), hi)
    r = q.run(A)[b]
    free = ~(np.nan_to_num(r["mw5"]) >= WALL_MIN)
    out, seen = [], set()
    order = np.argsort(tt, kind="stable")
    for i in order:
        if not free[i]:
            continue
        d, bd, t, Lp, natr, near, x = cand[i]
        key = (d, bd, t // 900_000)
        if key in seen:
            continue
        seen.add(key)
        out.append(dict(d=d, band=bd, t=t, L=Lp, natr=natr, x=x))
    return out, len(cand)


def price_entries(A, S, jobs):
    """jobs: dicts with d, t_g, c (or −1), kind 'M' / 'L' / 'I'. Fills the entry quotes at the arrival (A) and at the first book row at / after it (B)."""
    q = Qb()
    ref = []
    for j in jobs:
        ta = np.array([j["t_g"] + LAT], np.int64)
        tb = next_batch(A, ta)
        for tag, tq in (("a", ta), ("b", tb)):
            if j["kind"] == "L":
                ref.append((j, tag, q.add(tq, j["d"], 0, 0.0, None, None, -2), None))
                if tag == "b":
                    ref.append((j, "bm", q.add(tq, j["d"], 0, POS), None))
            elif j["kind"] == "I":
                ref.append((j, tag, q.add(tq, j["d"], 0, POS, None, None, j["c"]), None))
            else:
                ref.append((j, tag, q.add(tq, j["d"], 0, POS), None))
        j["t_arr"] = {"a": int(ta[0]), "b": int(tb[0])}
    res = q.run(A)
    for j, tag, b, _ in ref:
        j.setdefault("q", {})[tag] = {k: (v[0] if len(v) else np.nan) for k, v in res[b].items()}


def entry_fill(A, S, j, tag):
    """-> dict(px, qty, taker, t_fill, status) for pricing `tag` of job j; status 'ok' or the reason it is no trade."""
    d, kind = j["d"], j["kind"]
    qd = j["q"][tag]
    if kind in ("M", "I"):
        ok = np.isfinite(qd["avg"]) and not qd["far"] and qd["flag"] == 0
        if kind == "I":
            ok = ok and np.isfinite(qd["dep"]) and qd["dep"] >= POS
        if not ok:
            return dict(status="no depth" if not qd["far"] else "far")
        return dict(status="ok", px=float(qd["avg"]), qty=POS / float(qd["avg"]), taker=True, t_fill=j["t_arr"][tag])
    # L
    if not np.isfinite(qd["qsz"]) or qd["qk"] < 0 or qd["far"]:
        return dict(status="no order")
    kq = int(qd["qk"])
    pxq = float(A["px"][kq])
    qty = POS / pxq
    if tag == "b":
        mq = j["q"]["bm"]
        near = mq["ba"] if d == 1 else mq["bb"]
        if near >= 0 and d * (kq - near) >= 0 and np.isfinite(mq["avg"]):   # the book row at arrival already crosses our price: a taker fill there
            return dict(status="ok", px=float(mq["avg"]), qty=POS / float(mq["avg"]), taker=True, t_fill=j["t_arr"]["b"], crossed=True)
    t_arr = j["t_arr"][tag]
    t_cancel = min(t_arr + LIFE_MS, j["t_end_ep"], j["t_reach"])
    tf, cum = limit_fill(A["tr_t"], A["tr_k"], A["tr_q"], A["tr_sell"], t_arr, t_cancel, kq, d, float(qd["qsz"]), qty)
    if tf < 0:
        return dict(status="unfilled", partial=bool(cum > float(qd["qsz"])), kq=kq, t_cancel=int(t_cancel))
    return dict(status="ok", px=pxq, qty=qty, taker=False, t_fill=int(tf), kq=kq)


def run_trades(A, S, lv, trades):
    """trades: dicts with d, c, kind, entry px / qty / t_fill / taker, L (level), natr, S0, t_cancel_ep (x1 time), wall (bool), c_side.
    Adds path exits for both exit sets: res[set] = dict(kind, t_x, px_x, net, gross)."""
    q = Qb()
    ref = []
    for tr in trades:
        n = CAP_MS // STEP
        g = tr["t_fill"] + STEP * np.arange(1, n + 1, dtype=np.int64)
        tr["g"] = g
        side = 1 if tr["d"] == 1 else 0
        ref.append(q.add(g, 0, 0, None, tr["c"] if tr["wall"] else -1, side))
    res = q.run(A)
    xq = Qb()
    xref = []
    for tr, st in zip(trades, res):
        d = tr["d"]
        N = tr["natr"] / 100.0 * tr["L"]
        tgt = tr["L"] + d * N
        stop = tr["px"] - d * STOP_N * N
        tr["N"], tr["tgt"], tr["stop"] = N, tgt, stop
        tr["x"] = {}
        if not d * (tgt - tr["px"]) > 0:
            tr["skip"] = "entry beyond target"
            continue
        kT = int(tick_of(tgt, d, S))
        t_cap = tr["t_fill"] + CAP_MS
        t_tgt = target_scan(A["tr_t"], A["tr_k"], A["tr_sell"], tr["t_fill"], t_cap, kT, d)
        pxT = float((kT + S["k0"] + S["kmin"]) * S["tick"])
        for name, wall in (("P", False), ("W", bool(tr["wall"]))):
            ix, kind = exit_scan(tr["g"], st["bb"], st["ba"], st["zl"] if tr["wall"] else np.zeros(len(tr["g"])), d, tr["c"], tr["S0"], stop, t_cap,
                                 tr["t_cancel_ep"], wall, A["px"], REFILL)
            t_x = int(tr["g"][ix]) if ix >= 0 else None
            rec = dict(kind=0, t_x=None, px_x=np.nan)
            if t_tgt >= 0 and (t_x is None or t_tgt < t_x + LAT):
                rec = dict(kind=6, t_x=int(t_tgt), px_x=pxT)
            elif t_x is not None:
                rec = dict(kind=int(kind), t_x=t_x, px_x=np.nan)
                xref.append((tr, name, xq.add(np.array([t_x + LAT], np.int64), -d, 1, tr["qty"])))
            else:                         # the path ended inside the store without an exit (cannot happen: the cap is the last grid point)
                rec = dict(kind=0, t_x=None, px_x=np.nan)
            tr["x"][name] = rec
        # F4 weak-point count: ZL fell under 0,5 S0 while in position (the W path), with no x1
        if tr["wall"] and len(st["zl"]):
            t_end_w = tr["x"]["W"]["t_x"] if tr["x"]["W"]["t_x"] is not None else t_cap
            nh = int(max(1, min(len(st["zl"]), (t_end_w - tr["t_fill"]) // STEP)))
            z = st["zl"][:nh]
            tr["zl_cut"] = bool(np.isfinite(z).any() and np.nanmin(z) < 0.5 * tr["S0"] and tr["x"]["W"]["kind"] != 1)
    xres = xq.run(A)
    for tr, name, b in xref:
        r = xres[b]
        rec = tr["x"][name]
        rec["px_x"] = float(r["avg"][0]) if len(r["avg"]) and np.isfinite(r["avg"][0]) else np.nan
        rec["flag"] = int(r["flag"][0]) if len(r["flag"]) else -1
    for tr in trades:
        for name, rec in tr.get("x", {}).items():
            if rec["kind"] == 0 or not np.isfinite(rec["px_x"]):
                rec["net"] = np.nan
                continue
            d = tr["d"]
            gross = d * (rec["px_x"] / tr["px"] - 1) * 1e4
            fin = FEE_T if tr["taker"] else FEE_M
            fout = FEE_M if rec["kind"] == 6 else FEE_T
            rec["gross"] = gross
            rec["net"] = gross - fin - fout
    return trades
