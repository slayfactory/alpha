#!/usr/bin/env python3
"""TK-1107 Wave 2 · 2A: the stop rules ST-C1 · ST-A5 · ST-C2 · ST-C3 · ST-C6 and the O20 age rule as pure functions of one trade's stored path (`path/<id>.npz` of P-PATH) — no I/O, numpy only.

Every function takes `tr` (the trade dict of `w2a_read.load_trades`: id, e8, L8, ent, ext, sig, pnl, lot2, t2, p2, pxe, lo24, ...) and `z` (a dict of the npz arrays). Decision moments are bar ends of the 1-s grid
of the entry-aligned path (bin k = age (k s, (k+1) s]) or clock-bar / BTC-minute closes; the order arrives +4 ms (`w2a_lib.cover_at`). Only what is known at the decision is read: pre-entry columns come from the bars
that end at the start of the entry minute (index 0..14 of the 1-min bars, checked to end at or before `sig`) and from `pre24_lo` (checked against the prints between `sig` and the fill).
"""
from __future__ import annotations

import numpy as np

from w2a_lib import LAT_MS, STOP_FRAC, act_money, bin_of, cover_at, first_true, life_bins, tighten_at

BARS = ((5, 300), (30, 1800), (60, 3600))
AGES_S = (30, 60, 300, 1800)

# ───────────────────────────── setting lists (the trial counter reads these) ─────────────────────────────
A5_ABS = [(a, tk, tv, Z, act) for a in (2, 3, 5) for (tk, tv) in (("bp", 1), ("atr", 0.1), ("atr", 0.25)) for Z in (None, 0, 50, 100) for act in ("cover", "hwin")]
A5_DIE = [(W, r, Z, act, "U15") for W in (30, 60) for r in (3, 5, 10) for Z in (None, 0, 50, 100) for act in ("cover", "tight1")] + [(30, 3, None, act, "U1") for act in ("cover", "tight1")]
A5_TW = [(kmin, X) for kmin in (30, 60) for X in (10, 15, 20, 30, 40, 50, 60, 80, 100, 125, 150, 200, 250, 300)]
A5_FV = [(kmin, Y) for kmin in (30, 60) for Y in (10, 25, 50, 75, 100, 150, 200)]
C2_B = [(D, X, act) for D in (0, 30, 60) for X in (5, 10, 20, 30) for act in ("cover", "t0.5", "t1", "t1.5")]
C2_Y = [(Y, act) for Y in (10, 20, 30, 60, 100, 150) for act in ("cover", "t0.5", "t1", "t1.5")]
C6_S = [(c, W, m) for c in (0, 5, 8, 10, 12) for W in (5, 10, 15) for m in (2, 3, 4)]
C6_N = [(c, T, m) for c in (0, 10) for T in (5, 15) for m in (2, 3)]
C6_P = [(X, W) for X in (50, 100, 150, 200) for W in (5, 10, 15)]


def tolkey(tk, tv):
    return "t1bp" if tk == "bp" else f"t{tv}atr"


def k_a5a(a, tk, tv, Z, act):
    return f"A5a|a{a}|{tolkey(tk, tv)}|Z{Z}|{act}"


def k_a5d(W, r, Z, act, ref):
    return f"A5d|W{W}|r{r}|Z{Z}|{act}|{ref}"


def k_a5t(kmin, X):
    return f"A5t|A{kmin}|X{X}"


def k_a5f(kmin, Y):
    return f"A5f|A{kmin}|Y{Y}"


def k_c2b(D, X, act):
    return f"C2b|D{D}|X{X}|{act}"


def k_c2y(Y, act):
    return f"C2y|Y{Y}|{act}"


def k_c6s(c, W, m):
    return f"C6s|c{c}|W{W}|m{m}"


def k_c6n(c, T, m):
    return f"C6n|c{c}|T{T}|m{m}"


def k_c6p(X, W):
    return f"C6p|X{X}|W{W}"


# ───────────────────────────── ST-C1: the first closed bar after the entry ─────────────────────────────

def c1_bars(tr: dict, z) -> dict:
    """{minutes: record or None} for the 5 / 30 / 60-min clock bars: touched = the position is still open at the bar close (exit ms after the close). The act = a cover at the first print of the next bar
    (the bar open; an empty next bar falls back to the last print of the first non-empty second after the close, flagged src = 1). Record: close, ATR(14) of that bar size at the close, the close against L and the fill,
    the cover price and the change of money."""
    out = {}
    for mn, tf in BARS:
        k = int(z[f"b{tf}_k_ent"])
        t0 = int(z[f"b{tf}_t0"])
        tc = t0 + (k + 1) * tf * 1000
        if tr["ext"] <= tc:
            out[mn] = None
            continue
        ok = z[f"b{tf}_ok"]
        c = int(z[f"b{tf}_c"][k])
        atr = float(z[f"b{tf}_atr"][k])
        src = 0
        if int(z[f"b{tf}_cnt"][k + 1]) > 0:
            pc = int(z[f"b{tf}_o"][k + 1])
        else:
            kk = bin_of(tr, tc + LAT_MS)
            idx = np.flatnonzero(z["s_cnt"][kk:] > 0)
            if idx.size == 0:
                out[mn] = dict(bad=1)
                continue
            pc = int(z["s_last"][kk + int(idx[0])])
            src = 1
        dpp, dpd = act_money(tr, tc + LAT_MS, pc)
        e8, L8 = tr["e8"], tr["L8"]
        out[mn] = dict(bad=0 if (ok[k] and ok[k + 1] and atr == atr and atr > 0) else 1, age=tc - tr["ent"], c=c, atr=atr, pc=pc, src=src,
                       adv=1e4 * (c - e8) / e8, advatr=(c - e8) / atr if atr > 0 else float("nan"), dL=(L8 - c) / atr if atr > 0 else float("nan"),
                       abL=1e4 * (c - L8) / L8, dpp=dpp, dpd=dpd)
    return out


# ───────────────────────────── 1-s path reader (tape, price speed) ─────────────────────────────

class Path:
    """the 1-s path of one trade over its life: prices, per-second taker-sell notional, windows; the pre-entry references of the coin's own units (sums over the 15 whole minutes before the entry minute)."""

    def __init__(self, tr: dict, z):
        self.tr, self.z = tr, z
        n = min(life_bins(tr), len(z["s_last"]))
        self.n = n
        self.last = z["s_last"][:n].astype(np.float64)
        self.hi = z["s_hi"][:n].astype(np.float64)
        self.lo = z["s_lo"][:n].astype(np.float64)
        sv = z["s_sv"][:n].astype(np.float64)
        self.c0 = np.concatenate(([0.0], np.cumsum(sv)))
        self.U = float(np.sum(z["b60_sv"][:15]))                 # taker-sell notional of the 15 minutes before the entry minute (a sum)
        self.U1 = float(z["b60_sv"][14])                          # the last whole minute before the entry minute
        self.atr1 = float(z["b60_atr"][14])                       # ATR(14) of the 1-min bars up to that minute, e8
        # a decision at the end of bin k is made while open: (k + 1) * 1000 + 4 < ext - ent
        self.kmax = -(-(int(tr["ext"] - tr["ent"]) - LAT_MS) // 1000) - 2
        self._w = {}

    def win(self, W: int):
        if W in self._w:
            return self._w[W]
        n = self.n
        if n < W:
            r = None
        else:
            S = self.c0[W:] - self.c0[:-W]
            sw = np.lib.stride_tricks.sliding_window_view
            rmin = sw(self.lo, W).min(axis=1)
            hmax = sw(self.hi, W).max(axis=1)
            flo = self.lo[: n - W + 1]
            kk = np.arange(n - W + 1) + W - 1
            r = (S, rmin, hmax, flo, kk)
        self._w[W] = r
        return r

    def zmask(self, kk, Z):
        if Z is None:
            return np.ones(len(kk), bool)
        return self.last[kk] >= self.tr["e8"] * (1.0 + Z / 1e4)


def _first(P: Path, m, kk):
    m = m & (kk <= P.kmax)
    i = first_true(m)
    return None if i is None else i


def a5_absorb(P: Path, a, tk, tv, Z, W=30):
    """E1 narrowed: the taker-sell notional of the last W s ≥ a × the coin's own pre-entry sell rate over W s (sum of the 15 pre-entry minutes × W / 900), and no lower low than the window's first second by more than the
    tolerance (1 bp as written, or a share of the coin's 1-min ATR), optionally only while the price is ≥ Z bps above the fill. Returns (k, window high) or None."""
    w = P.win(W)
    if w is None or P.U <= 0:
        return None
    S, rmin, hmax, flo, kk = w
    R = P.U * W / 900.0
    tol = flo * tv / 1e4 if tk == "bp" else tv * P.atr1
    m = (S >= a * R) & ((flo - rmin) <= tol) & P.zmask(kk, Z)
    i = _first(P, m, kk)
    return None if i is None else (int(kk[i]), float(hmax[i]))


def a5_dies(P: Path, W, r, Z, ref):
    """E2 narrowed: the taker-sell notional of the last W s < 1/r × the coin's own pre-entry sell rate over W s (ref U15: the 15 pre-entry minutes × W / 900; ref U1: the last whole minute × W / 60), window fully after the entry."""
    w = P.win(W)
    if w is None:
        return None
    S, _rmin, _hmax, _flo, kk = w
    R = (P.U * W / 900.0) if ref == "U15" else (P.U1 * W / 60.0)
    if R <= 0:
        return None
    m = (S * r < R) & P.zmask(kk, Z)
    i = _first(P, m, kk)
    return None if i is None else int(kk[i])


def dec_ms(tr, k):
    return int(tr["ent"] + (k + 1) * 1000)


def act_rec(tr, z, t_dec, how, S=None):
    """the record [age of the decision ms, fill px or -1, dpp, dpd, hit] of a cover (`how` = 'cover') or a stop moved to S (`how` = 'tight'; hit 0 = not reached before the base exit: no change)."""
    age = int(t_dec - tr["ent"])
    if how == "cover":
        r = cover_at(tr, z, t_dec)
        if r is None:
            return None
        return [age, r[1], r[2], r[3], 1]
    if S is not None and S >= tr["e8"] * (1.0 + STOP_FRAC):          # not tighter than the base stop: no change
        return [age, -1, 0.0, 0.0, 0]
    r = tighten_at(tr, z, t_dec, S)
    if r is None:
        return [age, -1, 0.0, 0.0, 0]
    return [age, r[1], r[2], r[3], 1]


def a5_fires(P: Path):
    tr, z = P.tr, P.z
    out = {}
    e8 = tr["e8"]
    for (a, tk, tv, Z, act) in A5_ABS:
        f = a5_absorb(P, a, tk, tv, Z)
        if f is None:
            continue
        k, hw = f
        rec = act_rec(tr, z, dec_ms(tr, k), "cover") if act == "cover" else act_rec(tr, z, dec_ms(tr, k), "tight", hw * (1.0 + 1e-4))
        if rec is not None:
            out[k_a5a(a, tk, tv, Z, act)] = rec + [1e4 * (P.last[k] - e8) / e8]
    for (W, r, Z, act, ref) in A5_DIE:
        k = a5_dies(P, W, r, Z, ref)
        if k is None:
            continue
        rec = act_rec(tr, z, dec_ms(tr, k), "cover") if act == "cover" else act_rec(tr, z, dec_ms(tr, k), "tight", e8 * 1.01)
        if rec is not None:
            out[k_a5d(W, r, Z, act, ref)] = rec + [1e4 * (P.last[k] - e8) / e8]
    return out


def twin_price(P: Path, X, kmin):
    """price-alone twin: the first 1-s bin (decision at its end, bin index ≥ kmin − 1, i.e. age ≥ kmin s) whose high reaches X bps above the fill; returns k or None."""
    thr = P.tr["e8"] * (1.0 + X / 1e4)
    k0 = max(kmin - 1, 0)
    if P.n <= k0:
        return None
    m = P.hi[k0:] >= thr
    i = first_true(m)
    if i is None:
        return None
    k = k0 + i
    return k if k <= P.kmax else None


def twin_price_fav(P: Path, Y, kmin):
    """price-alone twin in the favourable direction (take profit by price): the first 1-s bin (age ≥ kmin s) whose low reaches Y bps below the fill; returns k or None."""
    thr = P.tr["e8"] * (1.0 - Y / 1e4)
    k0 = max(kmin - 1, 0)
    if P.n <= k0:
        return None
    i = first_true(P.lo[k0:] <= thr)
    if i is None:
        return None
    k = k0 + i
    return k if k <= P.kmax else None


def a5_twins(P: Path):
    out = {}
    tr, z = P.tr, P.z
    for (kmin, Y) in A5_FV:
        k = twin_price_fav(P, Y, kmin)
        if k is None:
            continue
        rec = act_rec(tr, z, dec_ms(tr, k), "cover")
        if rec is not None:
            out[k_a5f(kmin, Y)] = rec + [1e4 * (P.last[k] - tr["e8"]) / tr["e8"]]
    for (kmin, X) in A5_TW:
        k = twin_price(P, X, kmin)
        if k is None:
            continue
        rec = act_rec(tr, z, dec_ms(tr, k), "cover")
        if rec is not None:
            out[k_a5t(kmin, X)] = rec + [1e4 * (P.last[k] - tr["e8"]) / tr["e8"]]
    return out


# ───────────────────────────── ST-C2: BTC bounce → tighten ─────────────────────────────

def bounce_fire_ms(c, ref_min: int, ext: int, D: float, X: float):
    """decision ms of the first fire while open, else None. c = minute closes from the reference minute `ref_min` (the last whole minute before the entry minute); State: L running low of the closes, Hb the running
    high at the moment L was set; fire at the first close ≥ L × (1 + X bp) with (Hb − L)/Hb ≥ D bp (TK-1045 `ceiling.py`, same rule, same data type: minute closes)."""
    n = len(c)
    if n < 2 or c[0] <= 0:
        return None
    M = Lw = Hb = int(c[0])
    for i in range(1, n):
        close_ms = (ref_min + i + 1) * 60_000
        if close_ms + LAT_MS >= ext:
            return None
        ci = int(c[i])
        if ci <= 0:
            continue
        M = max(M, ci)
        if ci < Lw:
            Lw, Hb = ci, M
            continue
        if ci * 10_000 >= Lw * (10_000 + X) and (Hb - Lw) * 10_000 >= Hb * D:
            return close_ms
    return None


def btc_down_state(c, ref_min: int, ext: int, D: float, near_bps: float = 5.0):
    """opposite direction (TK-1045): at the last minute close before the engine exit, BTC is ≥ D bp below its high since the reference and within `near_bps` of its low since then (still printing lows)."""
    if len(c) < 2 or c[0] <= 0:
        return None
    M = Lw = Hb = int(c[0])
    last = None
    for i in range(1, len(c)):
        if (ref_min + i + 1) * 60_000 > ext:
            break
        ci = int(c[i])
        if ci <= 0:
            continue
        M = max(M, ci)
        if ci < Lw:
            Lw, Hb = ci, M
        last = (ci, Lw, Hb)
    if last is None:
        return None
    ci, Lw, Hb = last
    return bool((Hb - Lw) * 10_000 >= Hb * D and (ci - Lw) * 10_000 <= Lw * near_bps)


def _act_c2(tr, z, t_dec, act):
    if act == "cover":
        return act_rec(tr, z, t_dec, "cover")
    tau = float(act[1:]) / 100.0
    return act_rec(tr, z, t_dec, "tight", tr["e8"] * (1.0 + tau))


def c2_fires(tr: dict, z):
    out = {}
    cb = z["btc_c"][59:]
    rb = int(z["btc_m0"]) + 59
    for (D, X, act) in C2_B:
        ms = bounce_fire_ms(cb, rb, tr["ext"], D, X)
        if ms is None:
            continue
        rec = _act_c2(tr, z, ms, act)
        if rec is not None:
            out[k_c2b(D, X, act)] = rec + [0.0]
    cy = z["b60_c"][14:]
    ry = int(z["b60_t0"]) // 60_000 + 14
    for (Y, act) in C2_Y:
        ms = bounce_fire_ms(cy, ry, tr["ext"], 0, Y)
        if ms is None:
            continue
        rec = _act_c2(tr, z, ms, act)
        if rec is not None:
            out[k_c2y(Y, act)] = rec + [0.0]
    return out


def c2_opposite(tr: dict, z):
    cb = z["btc_c"][59:]
    rb = int(z["btc_m0"]) + 59
    return {f"D{D}": btc_down_state(cb, rb, tr["ext"], D) for D in (30, 60)}


# ───────────────────────────── ST-C3: the wick (price part) ─────────────────────────────

def c3_record(tr: dict, z):
    """for a stop exit: the trigger (first print at or above the stop level in the exit window), then per T in 3 / 10 / 30 s after it: did the price print back below the stop level, how far, where is it at +T,
    what a delay-exit at +T pays against the engine stop (absolute model), and for the trades the delay would have kept (price below the level at +T) the second touch of the level and the hindsight reach."""
    e8 = tr["e8"]
    S = max(e8, tr["p2"] if (tr["lot2"] and tr["p2"]) else e8) * (1.0 + STOP_FRAC)
    tt, tp = z["tx_t"], z["tx_p"]
    rec = dict(S=S, nofind=0)
    m = (tp >= S) & (tt <= tr["ext"])
    i = first_true(m)
    if i is None:
        trig = tr["ext"]
        rec["nofind"] = 1
    else:
        trig = int(tt[i])
    rec["trig"], rec["lag"] = trig, int(tr["ext"] - trig)
    j0 = int(np.searchsorted(tt, trig, "right")) - 1
    p_trig = int(tp[max(j0, 0)])
    rec["p_trig_bps"] = 1e4 * (p_trig - S) / e8
    n_s = int(z["n_s"])
    for T in (3, 10, 30):
        t1 = trig + T * 1000
        w = (tt > trig) & (tt <= t1)
        if w.any():
            minp, maxp, pT = int(tp[w].min()), int(tp[w].max()), int(tp[w][-1])
        else:
            minp = maxp = pT = p_trig
        jn = int(np.searchsorted(tt, t1 + LAT_MS, "left"))
        pdel = int(tp[min(jn, len(tp) - 1)])
        dpp, dpd = act_money(tr, t1 + LAT_MS, pdel)
        r = dict(ret=int(minp < S), ret_bps=1e4 * (S - minp) / e8, up_bps=1e4 * (maxp - S) / e8, pT_bps=1e4 * (pT - S) / e8, kept=int(pT < S), dpp=dpp, dpd=dpd, pdel_bps=1e4 * (pdel - S) / e8)
        if pT < S:
            k0 = bin_of(tr, t1 + LAT_MS)
            hi_after = z["s_hi"][k0 + 1:n_s]
            idx = np.flatnonzero(hi_after >= S)
            if idx.size:
                jj = k0 + 1 + int(idx[0])
                r["touch2_s"] = int(jj + 1 - (trig - tr["ent"]) / 1000.0)
                r["reach_bps"] = 1e4 * (S - float(z["s_lo"][k0 + 1:jj + 1].min())) / e8 if jj >= k0 + 1 else 0.0
            else:
                r["touch2_s"] = -1
                r["reach_bps"] = 1e4 * (S - float(z["s_lo"][k0 + 1:n_s].min())) / e8
            r["pend_bps"] = 1e4 * (S - float(z["s_last"][n_s - 1])) / e8
        rec[f"T{T}"] = r
    return rec


# ───────────────────────────── ST-C6: the situational stop ─────────────────────────────

def c6_ctx(tr: dict) -> float:
    return 100.0 * (tr["e8"] - tr["lo24"]) / tr["lo24"]


def c6_speed(P: Path, c, W, m):
    """context (entry ≥ c % above the 24-h low; c = 0: none) × speed (a 1-s close ≥ m NATR above the fill within W min, NATR = ATR(14) of the 1-min bars before the entry minute / fill): decision at that second's end."""
    tr = P.tr
    if c > 0 and c6_ctx(tr) < c:
        return None
    thr = tr["e8"] + m * P.atr1
    nb = min(W * 60, P.n)
    i = first_true(P.last[:nb] >= thr)
    if i is None or i > P.kmax:
        return None
    return i


def c6_notouch(P: Path, c, T, m):
    """context × «no touch of the level L for T min and ≥ m NATR above the fill at that age»: decision at age T min."""
    tr = P.tr
    if c > 0 and c6_ctx(tr) < c:
        return None
    k = T * 60 - 1
    if k > P.kmax or P.n <= k:
        return None
    if float(np.min(P.lo[: k + 1])) <= tr["L8"]:
        return None
    if P.last[k] < tr["e8"] + m * P.atr1:
        return None
    return k


def c6_fires(P: Path):
    tr, z = P.tr, P.z
    out = {}
    e8 = tr["e8"]
    for (c, W, m) in C6_S:
        k = c6_speed(P, c, W, m)
        if k is not None:
            rec = act_rec(tr, z, dec_ms(tr, k), "cover")
            if rec is not None:
                out[k_c6s(c, W, m)] = rec + [1e4 * (P.last[k] - e8) / e8]
    for (c, T, m) in C6_N:
        k = c6_notouch(P, c, T, m)
        if k is not None:
            rec = act_rec(tr, z, dec_ms(tr, k), "cover")
            if rec is not None:
                out[k_c6n(c, T, m)] = rec + [1e4 * (P.last[k] - e8) / e8]
    for (X, W) in C6_P:
        thr = e8 * (1.0 + X / 1e4)
        nb = min(W * 60, P.n)
        i = first_true(P.hi[:nb] >= thr)
        if i is not None and i <= P.kmax:
            rec = act_rec(tr, z, dec_ms(tr, i), "cover")
            if rec is not None:
                out[k_c6p(X, W)] = rec + [1e4 * (P.last[i] - e8) / e8]
    return out


# ───────────────────────────── O20: the age rule against its price-alone twin ─────────────────────────────

def age_records(tr: dict, z) -> dict:
    """per age T in 30 s / 60 s / 5 min / 30 min: alive (life > T), printed below L within (0, T], above the entry at T (last print at age ≤ T above the fill), and the act of a cover decided at age T
    (the price-alone twin and the rule act the same way: the difference is only which trades fire). Record [alive, belowL, above, dpp, dpd, price at T vs fill in bps, MFE within T in bps (twin tw10: alive and MFE < 10)]."""
    out = {}
    life = int(tr["ext"] - tr["ent"])
    for T in AGES_S:
        alive = life > T * 1000
        below = bool(np.min(z["s_lo"][:T]) < tr["L8"])
        lastT = float(z["s_last"][T - 1])
        above = lastT > tr["e8"]
        dpp = dpd = 0.0
        if alive:
            r = cover_at(tr, z, int(tr["ent"] + T * 1000))
            if r is not None:
                dpp, dpd = r[2], r[3]
        mfe = 1e4 * (tr["e8"] - float(np.min(z["s_lo"][:T]))) / tr["e8"]
        out[T] = [int(alive), int(below), int(above), dpp, dpd, 1e4 * (lastT - tr["e8"]) / tr["e8"], mfe]
    return out


# ───────────────────────────── the opposite of ST-A5: the tape at the base exit ─────────────────────────────

def a5_hold_state(P: Path):
    """at the engine exit of a trade: the taker-sell notional of the last 30 whole seconds before the exit against 1× and 2× the coin's pre-entry sell rate over 30 s, and what the price did in the next 60 / 300 / 900 s
    against the exit print (bps, positive = the price kept going down = a hold would have gained). Counts only; the money of a hold is not replayed (the base's ladder / return line after the exit is not modelled)."""
    tr, z = P.tr, P.z
    ke = int((tr["ext"] - tr["ent"]) // 1000)                  # whole seconds before the exit: bins 0 .. ke - 1
    out = {"tape": None}
    if ke >= 30 and P.U > 0 and len(P.c0) > ke:
        S = P.c0[ke] - P.c0[ke - 30]
        R = P.U * 30 / 900.0
        out["tape"] = float(S / R)
    n_s = int(z["n_s"])
    pxe = tr["pxe"]
    for T in (60, 300, 900):
        k = bin_of(tr, tr["ext"]) + T
        out[f"c{T}"] = 1e4 * (pxe - float(z["s_last"][min(k, n_s - 1)])) / pxe
    return out
