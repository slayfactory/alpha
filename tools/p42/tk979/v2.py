#!/usr/bin/env python3
"""TK-979 (H-368) tick pass: V2 (the moments of the restated task WITHOUT the wall), V1t / V3t (a wall eaten by prints, seen on the
tape) and the matched-base pool. Prereg = kb/task/TK-979/prereg-v2.md (Chronicle P-42, --prereg).

  v2.py count <SYM> <out_dir>      sizing only (no outcome): V2 events per month × W × Z × NATR bucket → <out_dir>/<SYM>.json
  v2.py run <SYM> <out_dir>        all trades → <out_dir>/<SYM>.npz
  v2.py gate1 <SYM> <day> ...      level / NATR(30) of this code vs tools/p42/h368 (desc.py roll_ext, count.py natr1) on coin-days

Events (q-space: q = d · price, d = +1 long toward the local high, −1 short toward the local low; favourable = higher q; prices e8):
  level     L(W, m) = the extreme of the closed 1-min bars m − W … m − 1 (≥ 0,9·W valid), set ≥ 5 closed minutes before m.
  NATR      NATR(30) % at m = mean true range of the closed bars m − 30 … m − 1 / close m − 1 (all 31 bars present).
  src 0  V2 plain: minute m with close m − 1 further than Z bps before L and the bar reaching L − Z; the first print of m at ≥ L − Z
         is the decision print (skipped if > L + 5 bps); first entry per (side, level minute, W, Z). NATR < 1 %: W 60 · Z 100 only, 1 of 32 coin-days.
  src 1  tape trigger (V1t / V3t): own-side taker $ printed at ONE price within the last 10 s ≥ X and no print beyond that price in
         the same 10 s (a wall being eaten, price not through); one trigger per price per 60 s of continued eating; kept when the
         print sits −100 … +5 bps from L(60) of its minute at NATR(30) ≥ 1 %. X ∈ XS (each X its own detector run).
  src 2  pool (matched base): POOL_K uniform random ms per candidate minute (every minute, amendment 1) (bar meets the −100 … +5 zone of L(60), NATR ≥ 1 %); the
         first print at / after it is the decision print, kept if inside the zone. Distance to the nearest tape trigger per X stored.
Trade: taker entry = the worse of the worst print in [t0, t0 + 250 ms) and the first own-side aggressor print at ≥ t0 + 250 ms;
cells CELLS (take = maker limit at L + k·NATR filled by a print ≥ 1 tick through, bound row: at the touch; stop s·NATR from the entry
by market = the first exit-side aggressor print after the trigger print; sharp exit at 60 s if the last print is below the entry;
time exit). Gross bps = (q_exit − q_entry) / |q_entry| · 1e4 (short = 1 − c1 / c0). Fees by read.py.
"""
import datetime as dt
import json
import os
import sys
import zlib

import numba
import numpy as np
from numba import types
from numba.typed import Dict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bars42 as B  # noqa: E402
from ticks import DAY_MS, Ticks, roll_ext_idx  # noqa: E402

M42 = os.environ.get("TK979_M42", "/data/bars/m42")
FXC = os.environ.get("TK979_FX", "/data/tk973/fx-cache")
FX_T0 = dt.date(2026, 11, 5)
D = 1440
LOAD0 = dt.date(2025, 6, 26)
EV0, EV1 = dt.date(2025, 6, 28), dt.date(2026, 12, 6)          # events, inclusive (TK-901 store + P-42 store)
WS = (60, 240, 1440)
AGE = 5
NW = 30
ZS = (100, 10)
ZLO, BEYOND = -100.0, 5.0                                         # tape / pool zone, bps from L(60)
NBK = (0.45, 1.0, 2.0)
HV = 1.0                                                          # «скорость света»: NATR(30) ≥ 1 %
SUB_LOW = 32                                                      # NATR < 1 % V2 rows (W 60, Z 100 only): 1 of SUB_LOW coin-days (hash)
SUB_POOL = 1                                                      # pool: 1 of SUB_POOL candidate minutes (hash); amendment 1: every minute
POOL_K = 4                                                        # pool: POOL_K uniform random moments per kept candidate minute
XS = (2500.0, 6250.0, 12500.0, 25000.0)                           # tape thresholds, $
TAPE_WIN, TAPE_GAP = 10_000, 60_000
LAT_MS = 250
# entry variants (amendment 2, post-hoc after the read; critic review 3 R4 + coordinator: headline 4 ms, В-162):
# (name, latency ms, limit) — taker: the worse of the worst print in [t0, t0 + lat) and the first own-side aggressor print at ≥ t0 + lat;
# limit: a passive order at the decision-print price placed at t0 + lat, life LIMIT_LIFE ms, filled at its price by the first print
# ≥ 1 tick through it (queue-honest), maker fee; unfilled → not a trade (counted).
ENTS = (("taker 250 ms", 250, 0), ("taker 50 ms", 50, 0), ("taker 4 ms", 4, 0), ("limit 4 ms", 4, 1), ("limit 250 ms", 250, 1))
ENT_MIN = (0, 2)                                                  # entries of the non-primary rows (other W / Z / NATR, other X)
XSTAR_I = 2                                                       # X* = XS[2] = 12 500 $ (calibration, amendment 1)
LIMIT_LIFE = 2_000
# name, k (take at L + k·NATR), s (stop s·NATR, 0 none), sharp, hold s, take filled at the touch (bound)
CELLS = (("P", 1.0, 0.5, 0, 300, 0), ("take at L", 0.0, 0.5, 0, 300, 0), ("stop 1 NATR", 1.0, 1.0, 0, 300, 0),
         ("time only", 1.0, 0.0, 0, 300, 0), ("sharp 60 s", 1.0, 0.5, 1, 300, 0), ("time 30 min", 1.0, 0.5, 0, 1800, 0),
         ("take at touch (bound)", 1.0, 0.5, 0, 300, 1))
NC = len(CELLS)
CK = np.array([c[1] for c in CELLS])
CS = np.array([c[2] for c in CELLS])
CH = np.array([c[3] for c in CELLS], np.int64)
CT = np.array([c[4] * 1000 for c in CELLS], np.int64)
CB = np.array([c[5] for c in CELLS], np.int64)
FIX = np.array([2, 60, 300, 1800], np.int64)
SPAN_MS = 250 + LIMIT_LIFE + int(FIX[-1]) * 1000 + 60_000 + 15_000     # + the decision up to 60 s after t_from (src 0) + margin


def aday(d):
    return (d - dt.date(1970, 1, 1)).days


def load_bars(sym, d0=LOAD0, d1=EV1):
    """→ (m0 abs minute of d0, o, h, l, c int64 e8, ok) — m42 plus the forward bot cache after 24.11.2026 (TK-973 A3)."""
    b, days, _ = B.read_store(f"{M42}/{sym}.m42")
    a0, a1 = aday(d0), aday(d1)
    n = (a1 - a0 + 1) * D
    cols = np.zeros((5, n), np.int64)
    ok = np.zeros(n, bool)
    for d, off, ln in days:
        if a0 <= d <= a1:
            k = (d - a0) * D
            cols[:, k:k + D] = B.decode_day(b[off:off + ln])
            ok[k:k + D] = True
    fx = f"{FXC}/{sym}.b42"
    if os.path.exists(fx):
        nf, fc, _ = B.load_full(fx)
        f0 = aday(FX_T0) * D - a0 * D
        for k in range(0, nf, D):
            j = f0 + k
            if 0 <= j and j + D <= n and not ok[j:j + D].any() and (fc[1, k:k + D] > 0).any():
                cols[:, j:j + D] = fc[:, k:k + D]
                ok[j:j + D] = True
    ok &= (cols[1] > 0) & (cols[2] > 0) & (cols[3] > 0)
    return a0 * D, cols[0], cols[1], cols[2], cols[3], ok


def natr30(h, l, c, ok):
    n = len(h)
    hf, lf, cf = h.astype(np.float64), l.astype(np.float64), c.astype(np.float64)
    pc = np.r_[np.nan, cf[:-1]]
    tr = np.maximum(hf - lf, np.maximum(np.abs(hf - pc), np.abs(lf - pc)))
    okt = ok & np.r_[False, ok[:-1]]
    cs = np.r_[0.0, np.cumsum(np.where(okt, tr, 0.0))]
    co = np.r_[0, np.cumsum(okt)]
    out = np.full(n, np.nan)
    m = np.arange(NW + 1, n)
    full = (co[m] - co[m - NW]) == NW
    with np.errstate(invalid="ignore", divide="ignore"):
        out[m] = np.where(full, (cs[m] - cs[m - NW]) / NW / cf[m - 1] * 100, np.nan)
    return out


def levels(h, l, ok, w):
    """→ {d: (Lq float q-space level at m, idx int level minute, valid bool incl. age)}"""
    out = {}
    n = len(h)
    mm = np.arange(n)
    for d in (1, -1):
        hq = (h if d == 1 else -l).astype(np.float64)
        idx = roll_ext_idx(hq, ok, w, int(0.9 * w))
        lq = np.where(idx >= 0, hq[np.maximum(idx, 0)], np.nan)
        valid = (idx >= 0) & ((mm - 1 - idx) >= AGE)
        out[d] = (lq, idx, valid)
    return out


def v2_events(c, h, l, ok, nat, LV, m_lo, m_hi):
    """→ int64 array rows (m, d, W, Z, level px e8, level minute): first zone entry per (d, W, Z, level minute), sorted by m."""
    rows = []
    n = len(h)
    mm = np.arange(n)
    okp = np.r_[False, ok[:-1]]
    base = ok & okp & (mm >= m_lo) & (mm < m_hi) & np.isfinite(nat)
    for w in WS:
        for d in (1, -1):
            lq, idx, valid = LV[w][d]
            hq = (h if d == 1 else -l).astype(np.float64)
            cprev = np.r_[np.nan, (c * d).astype(np.float64)[:-1]]
            for z in ZS:
                zq = lq - np.abs(lq) * z / 1e4
                with np.errstate(invalid="ignore"):
                    cand = np.flatnonzero(base & valid & (cprev < zq) & (hq >= zq))
                if not len(cand):
                    continue
                _, first = np.unique(idx[cand], return_index=True)
                mk = cand[np.sort(first)]
                rows.append(np.c_[mk, np.full(len(mk), d), np.full(len(mk), w), np.full(len(mk), z),
                                  np.round(np.abs(lq[mk])).astype(np.int64), idx[mk]])
    if not rows:
        return np.zeros((0, 6), np.int64)
    r = np.concatenate(rows).astype(np.int64)
    return r[np.argsort(r[:, 0], kind="stable")]


def low_day_kept(sym, a):
    return zlib.crc32(f"{sym}|{a}".encode()) % SUB_LOW == 0


# ---------------------------------------------------------------- tick kernels

@numba.njit(cache=True)
def tape(t, q, agd, usd, X, win, gap):
    """Indices k: own-side (agd == 1) taker $ at price q[k] within (t[k] − win, t[k]] ≥ X and no print with q > q[k] in that window.
    One trigger per price per `gap` ms of continued qualifying prints."""
    n = t.shape[0]
    sums = Dict.empty(key_type=types.int64, value_type=types.float64)
    last = Dict.empty(key_type=types.int64, value_type=types.int64)
    dq = np.empty(n, np.int64)
    hd, tl, lo = 0, 0, 0
    out = np.empty(n, np.int64)
    no = 0
    for k in range(n):
        while tl > hd and q[dq[tl - 1]] <= q[k]:
            tl -= 1
        dq[tl] = k
        tl += 1
        if agd[k] == 1 and usd[k] == usd[k]:
            sums[q[k]] = sums.get(q[k], 0.0) + usd[k]
        while t[lo] <= t[k] - win:
            if agd[lo] == 1 and usd[lo] == usd[lo]:
                v = sums[q[lo]] - usd[lo]
                if v <= 1e-6:
                    del sums[q[lo]]
                else:
                    sums[q[lo]] = v
            lo += 1
        while dq[hd] < lo:
            hd += 1
        if agd[k] == 1 and q[dq[hd]] <= q[k] and sums.get(q[k], 0.0) >= X:
            lt = last.get(q[k], -(1 << 62))
            if t[k] - lt > gap:
                out[no] = k
                no += 1
            last[q[k]] = t[k]
    return out[:no]


@numba.njit(cache=True)
def exit_fill(q, agd, k):
    n = q.shape[0]
    while k < n and agd[k] != -1:
        k += 1
    return k if k < n else -1


@numba.njit(cache=True)
def trade_kernel(tt, q, agd, k_e, t_e, qe, tick, lq, nbps, CK, CS, CH, CT, CB, out_kind, out_g, out_off, FIX, out_fix, mm):
    """kind: 0 no trade (take limit ≤ entry), 1 take, 2 stop, 3 sharp exit at 60 s, 4 time exit, −1 path too short."""
    n = tt.shape[0]
    ea = abs(qe)
    jt = k_e + 1
    while jt < n and tt[jt] <= t_e + 5:
        jt += 1
    j60 = k_e
    while j60 + 1 < n and tt[j60 + 1] <= t_e + 60000:
        j60 += 1
    k60 = j60 + 1
    for c in range(CK.shape[0]):
        hold = CT[c]
        tl = np.ceil((lq + abs(lq) * CK[c] * nbps / 1e4) / tick) * tick
        if tl <= qe:
            out_kind[c] = 0
            out_g[c] = 0.0
            out_off[c] = 0
            continue
        thr = tl if CB[c] == 1 else tl + tick
        KT = n
        for k in range(jt, n):
            if tt[k] >= t_e + hold:
                break
            if q[k] >= thr:
                KT = k
                break
        KS = n
        if CS[c] > 0:
            qs = qe - ea * CS[c] * nbps / 1e4
            for k in range(k_e + 1, n):
                if tt[k] >= t_e + hold:
                    break
                if q[k] <= qs:
                    KS = k
                    break
        kH = k_e + 1
        while kH < n and tt[kH] < t_e + hold:
            kH += 1
        sharp = CH[c] == 1 and k60 < n and q[j60] < qe and KT >= k60 and KS >= k60
        if KT < n and KT < KS and not sharp:
            out_kind[c] = 1
            out_g[c] = (tl - qe) / ea * 1e4
            out_off[c] = tt[KT] - t_e
            continue
        if KS < n and not sharp:
            kind, ktr = 2, KS
        elif sharp:
            kind, ktr = 3, k60
        elif kH < n:
            kind, ktr = 4, kH
        else:
            out_kind[c] = -1
            out_g[c] = np.nan
            out_off[c] = 0
            continue
        kf = exit_fill(q, agd, ktr)
        if kf < 0:
            out_kind[c] = -1
            out_g[c] = np.nan
            out_off[c] = 0
            continue
        out_kind[c] = kind
        out_g[c] = (q[kf] - qe) / ea * 1e4
        out_off[c] = tt[kf] - t_e
    for i in range(FIX.shape[0]):
        k = k_e + 1
        while k < n and tt[k] < t_e + FIX[i] * 1000:
            k += 1
        kf = exit_fill(q, agd, k) if k < n else -1
        out_fix[i] = (q[kf] - qe) / ea * 1e4 if kf >= 0 else np.nan
    hi, lo = qe, qe
    k = k_e + 1
    while k < n and tt[k] < t_e + 300000:
        if q[k] > hi:
            hi = q[k]
        if q[k] < lo:
            lo = q[k]
        k += 1
    mm[0] = (hi - qe) / ea * 1e4
    mm[1] = (lo - qe) / ea * 1e4


def feat(t, q, agd, usd, i0):
    """Causal features at the decision print i0 (prints with index ≤ i0 only): own-side taker $ and the q move over the last 10 s."""
    w0 = int(np.searchsorted(t[:i0 + 1], t[i0] - TAPE_WIN, "right"))
    sl = slice(w0, i0 + 1)
    return float(np.nansum(np.where(agd[sl] == 1, usd[sl], 0.0))), float((q[i0] - q[w0]) / abs(q[w0]) * 1e4)


def trade(tk, t_from, d, lq_abs, nbps, zone_z=None, t_to=None, ents=(0,)):
    """zone_z: the decision print = the first print in [t_from, t_to) with q ≥ L − Z; else the first print at ≥ t_from.
    → list of (entry variant, dict) (a variant that cannot enter is lost as «<reason>:<ent>» in the list as a str) or a loss reason (str)."""
    v = tk.span(t_from - TAPE_WIN, t_from + SPAN_MS)
    if v is None:
        return "tick"
    t, p, ag, usd, tick = v
    if len(t) == 0:
        return "tick"
    q = p * d
    lq = lq_abs * d
    i_lo = int(np.searchsorted(t, t_from, "left"))
    if zone_z is not None:
        i_hi = int(np.searchsorted(t, t_to, "left"))
        hit = np.flatnonzero(q[i_lo:i_hi] >= lq - abs(lq) * zone_z / 1e4)
        if not len(hit):
            return "notouch"
        i0 = i_lo + int(hit[0])
    else:
        if i_lo >= len(t):
            return "tick"
        i0 = i_lo
    dist0 = float((q[i0] - lq) / abs(lq) * 1e4)
    if dist0 > BEYOND:
        return "jump"
    t0 = int(t[i0])
    agd = (ag * d).astype(np.int8)
    burst, move10 = feat(t, q, agd, usd, i0)
    res = []
    for e in ents:
        _nm, lat, lim = ENTS[e]
        j = int(np.searchsorted(t, t0 + lat, "left"))
        if lim:
            j2 = int(np.searchsorted(t, t0 + lat + LIMIT_LIFE, "left"))
            thr = q[i0] - tick
            hit = np.flatnonzero(q[j:j2] <= thr)
            if not len(hit):
                res.append(f"nofill:{e}")
                continue
            k = j + int(hit[0])
            qe = int(q[i0])
        else:
            own = np.flatnonzero(agd[j:] == 1)
            if not len(own):
                res.append(f"noentry:{e}")
                continue
            k = j + int(own[0])
            qe = int(max(q[i0:max(j, i0 + 1)].max(), q[k]))
        t_e = int(t[k])
        if t[-1] < t_e + int(CT.max()) + 5_000:
            res.append(f"short:{e}")
            continue
        kind = np.zeros(NC, np.int8)
        g = np.zeros(NC)
        off = np.zeros(NC, np.int64)
        fix = np.zeros(len(FIX))
        mm = np.zeros(2)
        trade_kernel(t, q, agd, k, t_e, float(qe), float(tick), float(lq), float(nbps), CK, CS, CH, CT, CB, kind, g, off, FIX, fix, mm)
        res.append((e, dict(t0=t0, t_e=t_e, qe=qe, dist0=dist0, slip=float((qe - q[i0]) / abs(q[i0]) * 1e4), burst=burst, move10=move10,
                            tick_bps=float(tick / abs(lq) * 1e4), kind=kind, g=g, off=off, fix=fix, mfe=mm[0], mae=mm[1], ent=e)))
    return res


# ---------------------------------------------------------------- driver

def prep(sym):
    m0, o, h, l, c, ok = load_bars(sym)
    nat = natr30(h, l, c, ok)
    LV = {w: levels(h, l, ok, w) for w in WS}
    m_lo, m_hi = aday(EV0) * D - m0, (aday(EV1) + 1) * D - m0
    return m0, o, h, l, c, ok, nat, LV, m_lo, m_hi


def cmd_count(sym, out_dir):
    m0, o, h, l, c, ok, nat, LV, m_lo, m_hi = prep(sym)
    ev = v2_events(c, h, l, ok, nat, LV, m_lo, m_hi)
    res = {}
    if len(ev):
        mon = ((ev[:, 0] + m0) * 60).astype("datetime64[s]").astype("datetime64[M]").astype(str)
        nb = np.digitize(nat[ev[:, 0]], NBK)
        keys = np.char.add(np.char.add(np.char.add(ev[:, 2].astype(str), "|"), np.char.add(ev[:, 3].astype(str), "|")),
                           np.char.add(np.char.add(nb.astype(str), "|"), mon))
        u, cnt = np.unique(keys, return_counts=True)
        res = {str(k): int(v) for k, v in zip(u, cnt)}
    json.dump(res, open(f"{out_dir}/{sym}.json", "w"))


def cand_minutes(h, l, ok, nat, LV, m_lo, m_hi):
    """Tape / pool candidate minutes per side: L(60) valid, NATR ≥ 1 %, the bar meets the −100 … +5 zone."""
    out = {}
    n = len(h)
    mm = np.arange(n)
    for d in (1, -1):
        lq, _idx, valid = LV[60][d]
        hq = (h if d == 1 else -l).astype(np.float64)
        lowq = (l if d == 1 else -h).astype(np.float64)
        with np.errstate(invalid="ignore"):
            m = valid & ok & (mm >= m_lo) & (mm < m_hi) & (nat >= HV) & (hq >= lq + np.abs(lq) * ZLO / 1e4) & (lowq <= lq + np.abs(lq) * BEYOND / 1e4)
        out[d] = m
    return out


def cmd_run(sym, out_dir):
    m0, o, h, l, c, ok, nat, LV, m_lo, m_hi = prep(sym)
    tk = Ticks(sym, keep=3)
    jobs = []           # (t_from ms, kind tuple) sorted by time; trades read spans in time order
    lost = {}

    def lose(k):
        lost[k] = lost.get(k, 0) + 1

    for m, d, w, z, lp, li in v2_events(c, h, l, ok, nat, LV, m_lo, m_hi).tolist():
        a = (m + m0) // D
        if nat[m] < HV and not (w == 60 and z == 100 and low_day_kept(sym, a)):
            continue
        jobs.append(((m + m0) * 60_000, (0, m, d, w, z, lp, m - 1 - li, -1)))
    CM = cand_minutes(h, l, ok, nat, LV, m_lo, m_hi)
    anyc = CM[1] | CM[-1]
    days = np.unique((np.flatnonzero(anyc) + m0) // D)
    rng = np.random.default_rng(zlib.crc32(sym.encode()))
    trig_t = {(d, xi): [] for d in (1, -1) for xi in range(len(XS))}
    for a in days:
        v = tk.day(int(a))
        if v is None:
            lose("tape:day")
            continue
        t, p, ag, usd, _tick = v
        if len(t) == 0:
            continue
        mins = t // 60_000 - m0
        for d in (1, -1):
            lq, idx, _valid = LV[60][d]
            q = p * d
            agd = (ag * d).astype(np.int8)
            cm = CM[d]
            for xi, X in enumerate(XS):
                ks = tape(t, q, agd, usd, X, TAPE_WIN, TAPE_GAP)
                trig_t[(d, xi)].append(t[ks])
                for k in ks:
                    m = int(mins[k])
                    if not (0 <= m < len(cm) and cm[m]):
                        continue
                    dist = (q[k] - lq[m]) / abs(lq[m]) * 1e4
                    if ZLO <= dist <= BEYOND:
                        jobs.append((int(t[k]), (1, m, d, 60, xi, int(round(abs(lq[m]))), m - 1 - int(idx[m]), int(k))))
            # pool: one random ms per candidate minute of this day
            dm = np.flatnonzero(cm[(a * D - m0):(a * D - m0 + D)]) + a * D - m0 if a * D - m0 >= 0 else np.zeros(0, np.int64)
            for m in dm:
                if zlib.crc32(f"{sym}|{m + m0}|{d}".encode()) % SUB_POOL:
                    continue
                for ts in np.sort(rng.integers(0, 60_000, POOL_K)) + (m + m0) * 60_000:
                    jobs.append((int(ts), (2, int(m), d, 60, -1, int(round(abs(lq[m]))), int(m) - 1 - int(idx[m]), -1)))
    trig = {k: np.sort(np.concatenate(v)) if v else np.zeros(0, np.int64) for k, v in trig_t.items()}
    jobs.sort(key=lambda x: x[0])
    recs = []

    def add(r, src, m, d, w, zx, lp, lage, nt):
        if src == 2:
            dtr, dpv = [], []
            for xi in range(len(XS)):
                tr = trig[(d, xi)]
                j = int(np.searchsorted(tr, r["t0"]))
                near = min(abs(int(tr[j]) - r["t0"]) if j < len(tr) else 10 ** 12, abs(int(tr[j - 1]) - r["t0"]) if j > 0 else 10 ** 12)
                dtr.append(near)
                jr = int(np.searchsorted(tr, r["t0"], "right"))       # causal: the last trigger at / before t0
                dpv.append(r["t0"] - int(tr[jr - 1]) if jr > 0 else 10 ** 12)
            r["dtrig"] = np.array(dtr, np.float64)
            r["dprev"] = np.array(dpv, np.float64)
        r.update(src=src, m=m + m0, d=d, w=w, zx=zx, lpx=lp, lage=lage, natr=nt)
        recs.append(r)
    for t_from, (src, m, d, w, zx, lp, lage, _k) in jobs:
        nt = float(nat[m])
        if src == 0:
            ents = range(len(ENTS)) if (w == 60 and zx == 100 and nt >= HV) else ENT_MIN
            rl = trade(tk, t_from, d, lp, nt * 100, zone_z=zx, t_to=t_from + 60_000, ents=ents)
        else:
            ents = range(len(ENTS)) if (src == 2 or zx == XSTAR_I) else ENT_MIN
            rl = trade(tk, t_from, d, lp, nt * 100, ents=ents)
        if isinstance(rl, str):
            lose(f"{src}:{rl}")
            continue
        for r in rl:
            if isinstance(r, str):
                lose(f"{src}:{r}")
        rl = [r for _e, r in (x for x in rl if not isinstance(x, str))]
        if not rl:
            continue
        if src == 2:
            if not (ZLO <= rl[0]["dist0"] <= BEYOND) or (rl[0]["t0"] - t_from) > 60_000:
                lose("2:outzone")
                continue
        for r in rl:
            add(r, src, m, d, w, zx, lp, lage, nt)
    save(sym, out_dir, recs, lost, tk.bad)


SCAL = ("src", "m", "d", "w", "zx", "lpx", "lage", "natr", "t0", "t_e", "qe", "dist0", "slip", "burst", "move10", "tick_bps", "mfe",
        "mae", "ent")
VEC = (("kind", NC, np.int8), ("g", NC, np.float32), ("off", NC, np.int32), ("fix", len(FIX), np.float32), ("dtrig", len(XS), np.float64), ("dprev", len(XS), np.float64))


def save(sym, out_dir, recs, lost, bad):
    out = {k: np.array([r.get(k, np.nan) for r in recs], np.float64) for k in SCAL}
    for k, wd, dt_ in VEC:
        a = np.full((len(recs), wd), np.nan)
        for i, r in enumerate(recs):
            if k in r:
                a[i] = r[k]
        out[k] = np.nan_to_num(a, nan=-9).astype(dt_) if dt_ in (np.int8, np.int32) else a.astype(dt_)
    np.savez_compressed(f"{out_dir}/{sym}.npz", lost=json.dumps(lost), bad=bad, **out)


def cmd_gate1(sym, days):
    """Level and NATR(30) of this code vs tools/p42/h368 (desc.py roll_ext over [j − w + 1, j], count.py natr1) at every minute."""
    sys.path.insert(0, os.path.join(HERE, "..", "h368"))
    import desc as X
    m0, o, h, l, c, ok, nat, LV, _lo, _hi = prep(sym)
    xm0, xh, xl, xc, xok = X.bars(sym)
    n1 = len(xh)
    pc1 = np.r_[np.nan, xc[:-1]]
    tr1 = np.maximum(xh - xl, np.maximum(np.abs(xh - pc1), np.abs(xl - pc1)))
    cs = np.r_[0, np.cumsum(np.nan_to_num(tr1))]
    xn = np.full(n1, np.nan)
    xn[30:] = (cs[31:] - cs[1:-30]) / 30 / xc[30:] * 100
    xe, xa = X.roll_ext(xh, 60, 1.0)
    for day in days:
        a = aday(dt.date.fromisoformat(day))
        mine = np.arange(a * D - m0, (a + 1) * D - m0)
        j = mine + m0 - xm0 - 1                       # their closed-minute index j = m − 1
        okm = ok[mine] & np.isfinite(nat[mine]) & xok[j] & xok[j + 1]
        dn = np.abs(nat[mine] - xn[j])[okm]
        lq, idx, valid = LV[60][1]
        vm = okm & valid[mine]
        dl = np.abs(lq[mine] / 1e8 - xe[j])[vm] / xe[j][vm] * 1e4
        da = ((mine - 1 - idx[mine]) - (j - xa[j]))[vm]
        print(f"{sym} {day}: minutes {okm.sum()}; NATR |Δ| max {dn.max():.2e} %; level (60, high) |Δ| max {dl.max():.2e} bps; "
              f"age Δ ≠ 0: {(da != 0).sum()}")


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "count":
        cmd_count(sys.argv[2], sys.argv[3])
    elif cmd == "run":
        import resource
        import time
        t_ = time.time()
        cmd_run(sys.argv[2], sys.argv[3])
        print(f"{sys.argv[2]} {time.time() - t_:.0f} s, peak {resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1e6:.2f} GB", flush=True)
    elif cmd == "gate1":
        cmd_gate1(sys.argv[2], sys.argv[3:])
