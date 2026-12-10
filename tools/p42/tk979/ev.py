#!/usr/bin/env python3
"""TK-979 amendment 3: the EVENT-DRIVEN pass (rows E1..E4, МПП, race table, causal state columns, event tape).
Prereg = kb/task/TK-979/prereg-v2.md «Amendment 3»; audit = docs/research/reviews/tk979-fable-audit-2026-12-10.md § B.

  ev.py run <SYM> <out_dir>     → <out_dir>/<SYM>.npz (one row per event × entry variant × row) + <out_dir>/tape/<SYM>.npz
  ev.py trunc <SYM[,SYM..]> <n>   truncation gate: T1 / T2 / 10-s features / the trigger on prints cut at the decision print = full data
  ev.py ident <SYM[,SYM..]> <ev_dir> [<run2_dir>]   identity gate: E1 4-ms entry price = run2 taker-4-ms qe (src 1, X*)

Events (v2.py detector, unchanged): own-side taker $ at ONE price within 10 s ≥ X, no print beyond that price in those 10 s, the print
−100 … +5 bps from L(60), NATR(30) ≥ 1 %. xi = v2.XS index: 2 = full trigger X* = 12 500 $ (rows E1 / E2 at latency 4 / 50 / 250 ms),
1 = half trigger 6 250 $ (rows E3 / E4 at 4 ms), src 2 = pool moment of v2 (rows E1 / E2 at 4 ms, the no-burst base).
No one-position filter, no fresh / TK-977 filter in the engine (M6): every trade is stored; the reader sequences them (exit time in ms stored).

Rows (q-space: q = d · price, favourable = higher q; N = NATR(30) bps; P* = the price of the trigger print = decision print):
  E1 taker after the full trigger; take = maker limit at the nearest of L(60) / L(240) / L(1440) that is ≥ 0,25 N above the entry (filled by
     a print ≥ 1 tick through, from t_e + 5 ms), if none: take at entry + 1 N (`take_fb` = 1, M5); stop = first print ≤ P* − 0,1 N → market.
  E2 same entry; no take; market at the first of: opposite burst (exit-side taker $ at ONE price ≥ X*/2 within 10 s, no print beyond it on the
     exit side), stall (2 s without a new high since the fill AND exit-side taker $ > own-side taker $ over those 2 s), the stop P* − 0,1 N.
  E3 IOC limit at P* sent at t0 + 4 ms after the HALF trigger: entry t_e = t0 + 4 ms at P*; «filled» = own-side prints at P* in (t0 + 4 ms,
     t0 + 4 ms + 1 s] sum ≥ 2 500 $ (tape rule, `filled`, `tfill_usd`); unfilled → kind −2. Exits: E1 take (fallback too), stop P* − 0,25 N, opposite burst.
  E4 same entry as E3; exits of E2 with the stop P* − 0,25 N.
  Cap 30 min from the fill → market (kind 5). Priority at one print: stop > take > opposite burst > stall.
Entry (taker): the worse of the worst print in [t0, t0 + lat) and the first own-side aggressor print at ≥ t0 + lat (v2.trade rule, identity-gated).
Market exits (K6 print model): the worse of the worst print (any aggressor) in [t_x, t_x + 4 ms) and the first exit-side aggressor print at ≥ t_x + 4 ms;
exit time = that print's time. Take exits: the limit price, time of the print that went through.
kind: 1 take, 2 stop, 3 opposite burst, 4 stall, 5 cap 30 min, −1 no exit-side print after the trigger (`t_last` / `q_last` = the last print of the span, close there),
−2 short (the span ends before the cap is reachable; entry known), −3 noentry (no own-side print at / after t0 + lat), −4 E3 / E4 unfilled (was −2 before the review-9 patch).
Lost kinds −2 / −3 / −4 are records (race −2, race_t −1); every row has t_last / q_last. race_t[3 i + j] = ms from the fill at which the cell resolved, −1 unresolved.
МПП (bps from the fill, ≥ 0): until the exit (`*_x`: prints after the fill up to the exit print) and until the idea is cancelled (`*_c`: first print ≤ P* − stop
distance of the row, cap 30 min, that print included); `adv_*` = the lowest print before the МПП print (0 if none), `tmpp_*` ms from the fill, `mae_*` = the lowest
print over the whole window. race[3 i + j] for a = (0,25; 0,5; 1) N, b = same: 1 = +a N before −b N, 0 = −b first, −1 = neither within 30 min.
State at the decision print (prints / bars before it only): t1 = (q(t0) − q(t0 − 15 min)) / N (last print at or before each time), t2 = own-side taker $ of the last
5 min / the median of the 5-min own-side taker $ windows ending in the previous 24 h of FINISHED minutes (per-minute sums, NaN if < 720 valid windows = 12 h),
burst = own-side $ in the last 10 s (burst_x = burst / X*), move10 bps, tick_bps.
Event tape (tape/<SYM>.npz): every full-trigger (xi 2) event + a hashed pool sample (≈ equal size × POOL_TAPE, default 0,25 = «1 of 4» of the amendment, env TK979_POOLTAPE): ev_* (t0 ms, d, src, xi, pstar q e8, g = price unit e8, poff);
prints t0 − 10 s … t0 + 5 min stored as deltas to the previous print: p_ddt int32 ms (cumsum = ms offset from t0), p_dpx int32 ((q − P*) / g, cumsum), p_qty float32 signed
contracts (+ own-side taker, − exit-side taker, NaN unknown; $ = contracts × price); grid g_px int32 (last print (q − P*) / g), g_own / g_ex float32 $ per second, 1 800 s
from t0. `load_tape()` decodes (ms, q e8, signed $ float32).
"""
import json
import os
import sys
import time
import zlib

import numba
import numpy as np
from numba import types
from numba.typed import Dict

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import v2 as V  # noqa: E402
from ticks import DAY_MS, Ticks  # noqa: E402

XI_HALF, XI_FULL = 1, 2
XSTAR, XHALF = V.XS[XI_FULL], V.XS[XI_HALF]
XIS = (XI_HALF, XI_FULL)
LATS = (4, 50, 250)
CAP_MS = 1_800_000
WIN_MS = 10_000
STALL_MS = 2_000
XLAT_MS = 4
TFILL_MS, TFILL_USD = 1_000, 2_500.0
SPAN_EV = CAP_MS + 130_000                 # decision up to 60 s after t_from (pool) + the entry + 30 min + margin
STOP_F = {1: 0.1, 2: 0.1, 3: 0.25, 4: 0.25}
MODE = {1: 1, 2: 6, 3: 3, 4: 6}            # bits: 1 take, 2 opposite burst, 4 stall
RA = (0.25, 0.5, 1.0)
GRID_S = 1800
KIND_SHORT, KIND_NOENTRY, KIND_UNFILLED = -2, -3, -4
TAPE_PRE, TAPE_POST = 10_000, 300_000
T1_MS, T2_MS = 900_000, 300_000
T2_MIN_WIN = 720
POOL_TAPE = float(os.environ.get("TK979_POOLTAPE", "0.25"))     # pool tape = this share of the equal-size sample (amendment 3: full tape > 10 GB → 1 of 4, hash)


# ---------------------------------------------------------------- tick store with per-minute sums (T2)

class TickPM(Ticks):
    """Ticks + per-minute own-side taker $ of every day ever read (pm[d][abs minute − m0], d = +1 buyer-taker, −1 seller-taker).
    cut = (day, n): the day `day` is cut to its first n prints and later days do not exist (truncation gate); src = a full TickPM
    to take the decoded days from (the test only)."""

    def __init__(self, sym, m0, n_min, keep=3, cut=None, src=None):
        super().__init__(sym, keep)
        self.m0, self.cut, self.src = m0, cut, src
        self.pm = {1: np.full(n_min, np.nan), -1: np.full(n_min, np.nan)}
        self.seen = set()
        self._med = {}
        self.n_read, self.t_read = 0, 0.0

    def _read(self, a):
        t_ = time.perf_counter()
        self.n_read += 1
        try:
            return self._read1(a)
        finally:
            self.t_read += time.perf_counter() - t_

    def span(self, t0, t1):
        """Ticks.span with views (no copy) when the span lies inside one day."""
        a0, a1 = t0 // DAY_MS, (t1 - 1) // DAY_MS
        if a0 != a1:
            return super().span(t0, t1)
        v = self.day(a0)
        if v is None:
            return None
        i, j = int(np.searchsorted(v[0], t0, "left")), int(np.searchsorted(v[0], t1, "left"))
        return v[0][i:j], v[1][i:j], v[2][i:j], v[3][i:j], v[4]

    def _read1(self, a):
        if self.cut is not None and a > self.cut[0]:
            v = None
        else:
            v = self.src.day(a) if self.src is not None else super()._read(a)
            if v is not None and self.cut is not None and a == self.cut[0]:
                n = self.cut[1]
                v = (v[0][:n], v[1][:n], v[2][:n], v[3][:n], v[4])
        self._fill_pm(a, v)
        return v

    def _fill_pm(self, a, v):
        self.seen.add(a)
        if v is None:
            return
        t, _p, sd, usd, _tick = v
        base = a * 1440 - self.m0
        if base < 0 or base + 1440 > len(self.pm[1]):
            return
        mi = (t - a * DAY_MS) // 60_000
        u = np.nan_to_num(usd)
        for s in (1, -1):
            sel = sd == s
            self.pm[s][base:base + 1440] = np.bincount(mi[sel], weights=u[sel], minlength=1440)[:1440]

    def ensure_pm(self, a):
        if a not in self.seen:
            self._read(a)

    def med5(self, m_abs, d):
        """→ (median of the 5-min own-side $ windows ending at the FINISHED minutes m − 1440 … m − 1, number of complete windows); nan if < 12 h."""
        key = (m_abs, d)
        if key in self._med:
            return self._med[key]
        for a in range((m_abs - 1444) // 1440, (m_abs - 1) // 1440 + 1):
            self.ensure_pm(a)
        i1 = m_abs - self.m0
        i0 = i1 - 1444
        res = (float("nan"), 0)
        if i0 >= 0:
            x = self.pm[d][i0:i1]
            ok = ~np.isnan(x)
            c = np.r_[0.0, np.cumsum(np.where(ok, x, 0.0))]
            k = np.r_[0, np.cumsum(ok)]
            s5, k5 = c[5:] - c[:-5], k[5:] - k[:-5]
            valid = k5 == 5
            nw = int(valid.sum())
            if nw >= T2_MIN_WIN:
                res = (float(np.median(s5[valid])), nw)
            else:
                res = (float("nan"), nw)
        self._med[key] = res
        return res

    def pre_sum(self, d, tlo, thi):
        """Own-side (aggressor d) taker $ of the prints with tlo < t < thi (the days before the span). nan if a day is missing."""
        tot = 0.0
        for a in range((tlo + 1) // DAY_MS, (thi - 1) // DAY_MS + 1):
            v = self.day(a)
            if v is None:
                return float("nan")
            t, _p, sd, usd, _ = v
            i, j = int(np.searchsorted(t, tlo, "right")), int(np.searchsorted(t, thi, "left"))
            tot += float(np.nansum(np.where(sd[i:j] == d, usd[i:j], 0.0)))
        return tot

    def last_p(self, tms):
        """Price e8 of the last print at or before tms (previous days if the day has none yet); None if unknown."""
        a = tms // DAY_MS
        for aa in (a, a - 1, a - 2):
            v = self.day(aa)
            if v is None:
                return None
            i = int(np.searchsorted(v[0], tms, "right")) - 1
            if i >= 0:
                return int(v[1][i])
        return None


def state_feats(tk, d, nbps, ts0, t, q, agd, usd, idec, tick):
    """Causal state at the decision print idec of the span arrays (the span starts at ts0): uses t[:idec + 1], the days before ts0 and finished minutes only."""
    t0 = int(t[idec])
    burst, move10 = V.feat(t, q, agd, usd, idec)
    qd = float(q[idec])
    p15 = tk.last_p(t0 - T1_MS)
    t1 = (qd - p15 * d) / abs(qd) * 1e4 / nbps if p15 is not None else float("nan")
    pre = tk.pre_sum(d, t0 - T2_MS, ts0)
    sl = slice(0, idec + 1)
    own5 = pre + float(np.nansum(np.where((t[sl] > t0 - T2_MS) & (agd[sl] == 1), usd[sl], 0.0)))
    med, nw = tk.med5(t0 // 60_000, d)
    return dict(t1=t1, t2=(own5 / med if med > 0 else float("nan")), t2_own5=own5, t2_med=med, t2_n=float(nw), burst=burst,
                burst_x=burst / XSTAR, move10=move10, tick_bps=float(tick / abs(qd) * 1e4))


# ---------------------------------------------------------------- kernels

@numba.njit(cache=True)
def row_kernel(t, q, agd, usd, k_e, t_e, qe, tl, thr, stopq, mode, XB, cap, out):
    """One row from the fill (print index k_e = the last print at / before t_e; the exit scan starts at k_e + 1). out: 0 kind, 1 t_x, 2 t_exit, 3 q_exit,
    4 gross bps, 5 mpp, 6 adv, 7 tmpp ms, 8 mae, 9 exit print index."""
    n = t.shape[0]
    ea = abs(qe)
    tcap = t_e + cap
    take = (mode & 1) != 0
    opp = (mode & 2) != 0
    stall = (mode & 4) != 0
    sums = Dict.empty(key_type=types.int64, value_type=types.float64)
    dq = np.empty(n if opp else 1, np.int64)
    hd = 0
    tail = 0
    lo = 0
    if opp:
        j = k_e
        while j >= 0 and t[j] > t_e - WIN_MS:
            j -= 1
        lo = j + 1
        for k in range(lo, k_e + 1):
            while tail > hd and q[dq[tail - 1]] >= q[k]:
                tail -= 1
            dq[tail] = k
            tail += 1
            if agd[k] == -1 and usd[k] == usd[k]:
                sums[q[k]] = sums.get(q[k], 0.0) + usd[k]
    hi = q[k_e]
    t_hi = t_e
    own2 = 0.0
    ex2 = 0.0
    lo2 = k_e + 1
    kind = 5
    kx = -1
    t_x = tcap
    for k in range(k_e + 1, n):
        tk_ = t[k]
        if tk_ >= tcap:
            break
        qk = q[k]
        if opp:
            while tail > hd and q[dq[tail - 1]] >= qk:
                tail -= 1
            dq[tail] = k
            tail += 1
            if agd[k] == -1 and usd[k] == usd[k]:
                sums[qk] = sums.get(qk, 0.0) + usd[k]
            while t[lo] <= tk_ - WIN_MS:
                if agd[lo] == -1 and usd[lo] == usd[lo]:
                    v = sums.get(q[lo], 0.0) - usd[lo]
                    if v <= 1e-6:
                        if q[lo] in sums:
                            del sums[q[lo]]
                    else:
                        sums[q[lo]] = v
                lo += 1
            while dq[hd] < lo:
                hd += 1
        if stall:
            if usd[k] == usd[k]:
                if agd[k] == 1:
                    own2 += usd[k]
                elif agd[k] == -1:
                    ex2 += usd[k]
            while t[lo2] <= tk_ - STALL_MS:
                if usd[lo2] == usd[lo2]:
                    if agd[lo2] == 1:
                        own2 -= usd[lo2]
                    elif agd[lo2] == -1:
                        ex2 -= usd[lo2]
                lo2 += 1
        if qk <= stopq:
            kind, kx, t_x = 2, k, tk_
            break
        if take and tk_ > t_e + 5 and qk >= thr:
            kind, kx, t_x = 1, k, tk_
            break
        if opp and agd[k] == -1 and q[dq[hd]] >= qk and sums.get(qk, 0.0) >= XB:
            kind, kx, t_x = 3, k, tk_
            break
        if stall:
            if qk > hi:
                hi = qk
                t_hi = tk_
            elif tk_ - t_hi >= STALL_MS and ex2 > own2 + 1e-6:
                kind, kx, t_x = 4, k, tk_
                break
    for i in range(10):
        out[i] = np.nan
    out[0] = kind
    out[1] = t_x
    kend = -1
    if kind == 1:
        out[2] = t[kx]
        out[3] = tl
        out[4] = (tl - qe) / ea * 1e4
        out[9] = kx
        kend = kx
    else:
        jx = kx
        if jx < 0:
            jx = k_e + 1
            while jx < n and t[jx] < tcap:
                jx += 1
        worst = 4.0e18
        j = jx
        while j < n and t[j] < t_x + XLAT_MS:
            if q[j] < worst:
                worst = q[j]
            j += 1
        kf = j
        while kf < n and agd[kf] != -1:
            kf += 1
        if kf >= n:
            out[0] = -1
            return
        qx = worst if worst < q[kf] else q[kf]
        out[2] = t[kf]
        out[3] = qx
        out[4] = (qx - qe) / ea * 1e4
        out[9] = kf
        kend = kf
    hi2 = qe
    lo_ = qe
    advq = qe
    tm = 0
    for k in range(k_e + 1, kend + 1):
        qk = q[k]
        if qk > hi2:
            hi2 = qk
            advq = lo_
            tm = t[k] - t_e
        if qk < lo_:
            lo_ = qk
    out[5] = (hi2 - qe) / ea * 1e4
    out[6] = (advq - qe) / ea * 1e4
    out[7] = tm
    out[8] = (lo_ - qe) / ea * 1e4


@numba.njit(cache=True)
def stats_kernel(t, q, k_e, t_e, qe, stopq, nbps, cap, ra, out, race, race_t):
    """Idea-cancel МПП and the 3 × 3 race from the fill. out: 0 mpp_c, 1 adv_c, 2 tmpp_c, 3 mae_c, 4 t_cancel ms from the fill (nan: none within cap).
    race_t[3 i + j] = ms from the fill at which the cell resolved (the print that first reached +a N or −b N), −1 unresolved."""
    n = t.shape[0]
    ea = abs(qe)
    tcap = t_e + cap
    ku = np.full(3, -1, np.int64)
    kd = np.full(3, -1, np.int64)
    up = np.empty(3)
    dn = np.empty(3)
    for i in range(3):
        up[i] = qe + ea * ra[i] * nbps / 1e4
        dn[i] = qe - ea * ra[i] * nbps / 1e4
    hi = qe
    lo = qe
    advq = qe
    tm = 0
    cdone = False
    out[4] = np.nan
    for k in range(k_e + 1, n):
        if t[k] >= tcap:
            break
        qk = q[k]
        for i in range(3):
            if ku[i] < 0 and qk >= up[i]:
                ku[i] = k
            if kd[i] < 0 and qk <= dn[i]:
                kd[i] = k
        if not cdone:
            if qk > hi:
                hi = qk
                advq = lo
                tm = t[k] - t_e
            if qk < lo:
                lo = qk
            if qk <= stopq:
                cdone = True
                out[4] = t[k] - t_e
        if cdone and (ku[2] >= 0 or kd[2] >= 0):
            break
    out[0] = (hi - qe) / ea * 1e4
    out[1] = (advq - qe) / ea * 1e4
    out[2] = tm
    out[3] = (lo - qe) / ea * 1e4
    for i in range(3):
        for j in range(3):
            a, b = ku[i], kd[j]
            if a >= 0 and (b < 0 or a < b):
                race[3 * i + j] = 1
                race_t[3 * i + j] = t[a] - t_e
            elif b >= 0 and (a < 0 or b < a):
                race[3 * i + j] = 0
                race_t[3 * i + j] = t[b] - t_e
            else:
                race[3 * i + j] = -1
                race_t[3 * i + j] = -1


# ---------------------------------------------------------------- one event → rows

class Ev:
    """The span of one event and its decision print."""
    __slots__ = ("t", "p", "q", "agd", "usd", "tick", "d", "i0", "idec", "t0", "pstar")


def prep_event(v, d, src, t_from, kofs):
    """v = tk.span(...) → Ev, or a loss reason (str). i0 = the first print at / after t_from (v2.trade rule); the decision print = the trigger print (i0 + kofs) / i0 (pool)."""
    t, p, ag, usd, tick = v
    if len(t) == 0:
        return "tick"
    i0 = int(np.searchsorted(t, t_from, "left"))
    if i0 >= len(t):
        return "tick"
    idec = i0 + (kofs if src == 1 else 0)
    if idec >= len(t) or (src == 1 and int(t[idec]) != t_from):
        return "tick"
    E = Ev()
    E.t, E.p, E.tick, E.d, E.usd = t, p, tick, d, usd
    E.q = p * d
    E.agd = (ag * d).astype(np.int8)
    E.i0, E.idec, E.t0, E.pstar = i0, idec, int(t[idec]), int(E.q[idec])
    return E


def entry_taker(E, lat):
    """v2.trade taker rule → (k, qe) or None."""
    t, q, agd, i0 = E.t, E.q, E.agd, E.i0
    j = int(np.searchsorted(t, int(t[i0]) + lat, "left"))
    own = np.flatnonzero(agd[j:] == 1)
    if not len(own):
        return None
    k = j + int(own[0])
    return k, int(max(q[i0:max(j, i0 + 1)].max(), q[k]))


def take_level(qe, nbps, lv, tick):
    """The nearest of L(60) / L(240) / L(1440) that is ≥ 0,25 N above the entry (q-space); none → entry + 1 N (M5). → (limit q rounded up to the tick, window, fallback flag)."""
    ea = abs(qe)
    need = qe + ea * 0.25 * nbps / 1e4
    best = None
    for w, (lq, ok) in zip(V.WS, lv):
        if ok and lq >= need and (best is None or lq < best[0]):
            best = (lq, w)
    if best is not None:
        return float(np.ceil(best[0] / tick) * tick), best[1], 0
    return float(np.ceil((qe + ea * nbps / 1e4) / tick) * tick), 0, 1


def eval_rows(E, xi, src, lv, nbps):
    """All rows of the event → (rows [dict], losses [str]). lv = ((L q-space float, valid) for W 60, 240, 1440).
    Every row carries t_last / q_last = the last print of the span (the reader closes kind −1 rows there). Events lost as `short` (the span ends before the 30-min cap
    is reachable: kind −2) or `noentry` (no own-side print at / after t0 + lat: kind −3) are records too (entry fields nan where unknown, race −2)."""
    t, q, agd, usd = E.t, E.q, E.agd, E.usd
    tick = float(E.tick)
    ps = float(E.pstar)
    rows, lost = [], []
    ra = np.array(RA)
    out = np.zeros(10)
    so = np.zeros(5)
    race = np.zeros(9, np.int8)
    race_t = np.zeros(9, np.int32)
    nan = float("nan")
    t_last, q_last = float(t[-1]), float(q[-1])

    def finish(row, kk, t_e, qe, tl, tlw, fb, mode, stopf, stats):
        thr = tl + tick if tl == tl else np.inf
        row_kernel(t, q, agd, usd, kk, t_e, qe, tl if tl == tl else 0.0, thr, ps - abs(ps) * stopf * nbps / 1e4, mode, XSTAR / 2, CAP_MS, out)
        r = dict(row=row, t_e=t_e, qe=qe, slip=(qe - ps) / abs(ps) * 1e4, tl=tl, tlw=tlw, take_fb=fb, kind=out[0], t_x=out[1], t_exit=out[2],
                 q_exit=out[3], gross=out[4], mpp_x=out[5], adv_x=out[6], tmpp_x=out[7], mae_x=out[8], mpp_c=stats[0], adv_c=stats[1],
                 tmpp_c=stats[2], mae_c=stats[3], t_cancel=stats[4], race=race.copy(), race_t=race_t.copy(), t_last=t_last, q_last=q_last)
        return r

    def lost_row(row, kind, t_e=nan, qe=nan):
        return dict(row=row, kind=float(kind), t_e=t_e, qe=qe, slip=((qe - ps) / abs(ps) * 1e4 if qe == qe else nan), t_last=t_last, q_last=q_last)

    if src == 2 or xi == XI_FULL:
        for lat in (LATS if src == 1 else (4,)):
            en = entry_taker(E, lat)
            if en is None:
                lost.append(f"noentry:{lat}")
                for row in (1, 2):
                    r = lost_row(row, KIND_NOENTRY)
                    r.update(lat=lat, filled=nan, tfill_usd=nan)
                    rows.append(r)
                continue
            k, qe = en
            t_e = int(t[k])
            if t[-1] < t_e + CAP_MS + 5_000:
                lost.append(f"short:{lat}")
                for row in (1, 2):
                    r = lost_row(row, KIND_SHORT, float(t_e), float(qe))
                    r.update(lat=lat, filled=nan, tfill_usd=nan)
                    rows.append(r)
                continue
            stats_kernel(t, q, k, t_e, float(qe), ps - abs(ps) * STOP_F[1] * nbps / 1e4, nbps, CAP_MS, ra, so, race, race_t)
            tl, tlw, fb = take_level(qe, nbps, lv, tick)
            for row in (1, 2):
                r = finish(row, k, t_e, float(qe), tl if row == 1 else float("nan"), tlw if row == 1 else 0, fb if row == 1 else 0,
                           MODE[row], STOP_F[row], so)
                r.update(lat=lat, filled=1.0, tfill_usd=float("nan"))
                rows.append(r)
    elif src == 1 and xi == XI_HALF:
        t0 = E.t0
        t_e = t0 + 4
        k = int(np.searchsorted(t, t_e, "right")) - 1
        j, tf = k + 1, 0.0
        while j < len(t) and t[j] <= t_e + TFILL_MS:
            if q[j] == E.pstar and agd[j] == 1 and usd[j] == usd[j]:
                tf += float(usd[j])
            j += 1
        filled = tf >= TFILL_USD
        short = bool(t[-1] < t_e + CAP_MS + 5_000)
        if filled and short:
            lost.append("short:e3")
        if filled and not short:
            stats_kernel(t, q, k, t_e, ps, ps - abs(ps) * STOP_F[3] * nbps / 1e4, nbps, CAP_MS, ra, so, race, race_t)
            tl, tlw, fb = take_level(ps, nbps, lv, tick)
        for row in (3, 4):
            if filled and not short:
                r = finish(row, k, t_e, ps, tl if row == 3 else float("nan"), tlw if row == 3 else 0, fb if row == 3 else 0, MODE[row], STOP_F[row], so)
            elif filled:
                r = lost_row(row, KIND_SHORT, float(t_e), ps)
            else:
                r = lost_row(row, KIND_UNFILLED, float(t_e), ps)
            r.update(lat=4, filled=float(filled), tfill_usd=tf)
            rows.append(r)
    return rows, lost


# ---------------------------------------------------------------- event tape

def build_tape(E):
    """→ (dt delta int32, px delta int32, signed contracts float32, g unit e8, grid px int32, grid own float32, grid exit float32) for one event.
    Prints t0 − 10 s … t0 + 5 min: the ms offset from t0 and the price offset (q − P*) / g are stored as deltas to the previous print (cumsum decodes),
    the size as signed contracts (+ own-side taker, − exit-side taker; NaN = quantity unknown): $ = contracts × price (load_tape)."""
    t, q, agd, usd, t0, ps = E.t, E.q, E.agd, E.usd, E.t0, E.pstar
    lo = int(np.searchsorted(t, t0 - TAPE_PRE, "left"))
    hi = int(np.searchsorted(t, t0 + TAPE_POST, "right"))
    h30 = int(np.searchsorted(t, t0 + GRID_S * 1000, "left"))
    dq = q[lo:max(hi, h30)] - ps
    g = int(E.tick)                                    # the day tick divides every offset (prices of one day); the gcd only if it does not
    if g <= 0 or (dq % g).any():
        g = int(np.gcd.reduce(np.abs(dq)))
        g = g if g > 0 else 1
    ag, us, pp = agd[lo:hi], usd[lo:hi], np.abs(q[lo:hi])
    qty = (us / (pp / 1e8) * ag).astype(np.float32)
    qty[ag == 0] = np.nan
    bnd = t0 + (np.arange(GRID_S) + 1) * 1000
    li = np.searchsorted(t, bnd, "left") - 1
    gpx = ((q[np.maximum(li, 0)] - ps) // g).astype(np.int32)
    s0 = int(np.searchsorted(t, t0, "left"))
    b = ((t[s0:h30] - t0) // 1000).astype(np.int64)
    ag2, u2 = agd[s0:h30], np.nan_to_num(usd[s0:h30])
    own = np.bincount(b[ag2 == 1], weights=u2[ag2 == 1], minlength=GRID_S)[:GRID_S].astype(np.float32)
    ex = np.bincount(b[ag2 == -1], weights=u2[ag2 == -1], minlength=GRID_S)[:GRID_S].astype(np.float32)
    return (np.diff(t[lo:hi] - t0, prepend=0).astype(np.int32), np.diff(dq[:hi - lo] // g, prepend=0).astype(np.int32), qty, g, gpx, own, ex)


def _zip_npz(path, arrays, level=2):
    """np.load-compatible npz written with a chosen deflate level (np.savez_compressed is fixed at 6 — 2 × slower for the same size class)."""
    import zipfile
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=level) as zf:
        for k, v in arrays.items():
            with zf.open(k + ".npy", "w", force_zip64=True) as f:
                np.lib.format.write_array(f, np.ascontiguousarray(v), allow_pickle=False)


def save_tape(path, evs):
    """evs = [(t0, d, src, xi, pstar, parts)] → one npz."""
    n = len(evs)
    poff = np.zeros(n + 1, np.int64)
    for i, e in enumerate(evs):
        poff[i + 1] = poff[i] + len(e[5][0])
    cat = (lambda k, dt_: np.concatenate([e[5][k] for e in evs]) if n else np.zeros(0, dt_))
    _zip_npz(path, dict(
        ev_t0=np.array([e[0] for e in evs], np.int64), ev_d=np.array([e[1] for e in evs], np.int8), ev_src=np.array([e[2] for e in evs], np.int8),
        ev_xi=np.array([e[3] for e in evs], np.int8), ev_pstar=np.array([e[4] for e in evs], np.int64), ev_g=np.array([e[5][3] for e in evs], np.int64),
        ev_poff=poff, p_ddt=cat(0, np.int32), p_dpx=cat(1, np.int32), p_qty=cat(2, np.float32),
        g_px=np.array([e[5][4] for e in evs], np.int32).reshape(n, GRID_S), g_own=np.array([e[5][5] for e in evs], np.float32).reshape(n, GRID_S),
        g_ex=np.array([e[5][6] for e in evs], np.float32).reshape(n, GRID_S)))


def load_tape(path):
    """→ dict with the event table and, per event i, `prints(i)` = (abs ms, q e8, signed $ float32) and `grid(i)` = (q e8 per second, own $, exit $)."""
    z = dict(np.load(path))

    def prints(i):
        s = slice(int(z["ev_poff"][i]), int(z["ev_poff"][i + 1]))
        q = z["ev_pstar"][i] + np.cumsum(z["p_dpx"][s].astype(np.int64)) * z["ev_g"][i]
        return z["ev_t0"][i] + np.cumsum(z["p_ddt"][s].astype(np.int64)), q, (z["p_qty"][s] * (np.abs(q) / 1e8)).astype(np.float32)

    def grid(i):
        return z["ev_pstar"][i] + z["g_px"][i].astype(np.int64) * z["ev_g"][i], z["g_own"][i], z["g_ex"][i]
    z["prints"], z["grid"] = prints, grid
    return z


# ---------------------------------------------------------------- driver

def lvl_at(LV, m, d):
    out = []
    for w in V.WS:
        lq, _idx, valid = LV[w][d]
        out.append((float(lq[m]), bool(valid[m]) and bool(np.isfinite(lq[m]))))
    return out


def day_jobs(a, tk, m0, LV, CM, rng, trig_t, lose):
    """The v2.cmd_run jobs of ONE candidate day: src 1 at xi ∈ (half, full) and the pool (the rng is advanced in day / side / minute order as in v2, so the pool
    moments are v2's). The detector triggers of the day are appended to trig_t (pool columns dtrig / dprev, filled at the end)."""
    jobs = []
    v = tk.day(int(a))
    if v is None:
        lose("tape:day")
        return jobs
    t, p, ag, usd, _tick = v
    if len(t) == 0:
        return jobs
    mins = t // 60_000 - m0
    for d in (1, -1):
        lq, idx, _valid = LV[60][d]
        q = p * d
        agd = (ag * d).astype(np.int8)
        cm = CM[d]
        for xi in XIS:
            ks = V.tape(t, q, agd, usd, V.XS[xi], V.TAPE_WIN, V.TAPE_GAP)
            trig_t[(d, xi)].append(t[ks])
            for k in ks:
                m = int(mins[k])
                if not (0 <= m < len(cm) and cm[m]):
                    continue
                dist = (q[k] - lq[m]) / abs(lq[m]) * 1e4
                if V.ZLO <= dist <= V.BEYOND:
                    kofs = int(k) - int(np.searchsorted(t, t[k], "left"))
                    jobs.append((int(t[k]), (1, m, d, 60, xi, int(round(abs(lq[m]))), m - 1 - int(idx[m]), kofs)))
        dm = np.flatnonzero(cm[(a * V.D - m0):(a * V.D - m0 + V.D)]) + a * V.D - m0 if a * V.D - m0 >= 0 else np.zeros(0, np.int64)
        for m in dm:
            if zlib.crc32(f"{sym_of(tk)}|{m + m0}|{d}".encode()) % V.SUB_POOL:
                continue
            for ts in np.sort(rng.integers(0, 60_000, V.POOL_K)) + (m + m0) * 60_000:
                jobs.append((int(ts), (2, int(m), d, 60, -1, int(round(abs(lq[m]))), int(m) - 1 - int(idx[m]), 0)))
    jobs.sort(key=lambda x: x[0])
    return jobs


def sym_of(tk):
    return tk.sym


def pool_trig_cols(trig, d, t0):
    dtr, dpv = [], []
    for xi in XIS:
        tr = trig[(d, xi)]
        j = int(np.searchsorted(tr, t0))
        dtr.append(min(abs(int(tr[j]) - t0) if j < len(tr) else 10 ** 12, abs(int(tr[j - 1]) - t0) if j > 0 else 10 ** 12))
        jr = int(np.searchsorted(tr, t0, "right"))
        dpv.append(t0 - int(tr[jr - 1]) if jr > 0 else 10 ** 12)
    return np.array(dtr, np.float64), np.array(dpv, np.float64)


def cmd_run(sym, out_dir):
    """One pass over the candidate days (each day is decoded once): detect → trade the day's jobs in time order. The pool tape sample is hashed with the
    running ratio (full triggers / expected surviving pool moments up to and including the day) × POOL_TAPE (0,25 = the amendment's 1 of 4; 1 = equal size)."""
    m0, o, h, l, c, ok, nat, LV, m_lo, m_hi = V.prep(sym)
    tk = TickPM(sym, m0, len(h))
    lost = {}

    def lose(k):
        lost[k] = lost.get(k, 0) + 1
    CM = V.cand_minutes(h, l, ok, nat, LV, m_lo, m_hi)
    days = np.unique((np.flatnonzero(CM[1] | CM[-1]) + m0) // V.D)
    rng = np.random.default_rng(zlib.crc32(sym.encode()))
    trig_t = {(d, xi): [] for d in (1, -1) for xi in XIS}
    recs, tapes, pool_pending = [], [], []
    prof = {}
    n_full = n_pool_jobs = n_pool_ev = n_jobs = 0

    def pt(k, t_):
        prof[k] = prof.get(k, 0.0) + time.perf_counter() - t_
    for a in days:
        t_ = time.perf_counter()
        jobs = day_jobs(int(a), tk, m0, LV, CM, rng, trig_t, lose)
        pt("detect", t_)
        n_jobs += len(jobs)
        n_full += sum(1 for j in jobs if j[1][0] == 1 and j[1][4] == XI_FULL)
        pool_today = sum(1 for j in jobs if j[1][0] == 2)
        exp_pool = n_pool_ev + (n_pool_ev + 1.0) / (n_pool_jobs + 2.0) * pool_today          # pool moments that will survive the zone filter (running survival rate)
        keep_pool = POOL_TAPE * min(1.0, n_full / exp_pool) if exp_pool > 0 else 0.0
        n_pool_jobs += pool_today
        for t_from, (src, m, d, w, xi, lp, lage, kofs) in jobs:
            t_ = time.perf_counter()
            nbps = float(nat[m]) * 100
            v = tk.span(t_from - V.TAPE_WIN, t_from + SPAN_EV)
            pt("span", t_)
            if v is None:
                lose(f"{src}:tick")
                continue
            t_ = time.perf_counter()
            E = prep_event(v, d, src, t_from, kofs)
            pt("prep", t_)
            if isinstance(E, str):
                lose(f"{src}:{E}")
                continue
            lq = float(lp) * d
            dist0 = float((E.q[E.i0] - lq) / abs(lq) * 1e4)
            if dist0 > V.BEYOND:
                lose(f"{src}:jump")
                continue
            if src == 2 and (not (V.ZLO <= dist0 <= V.BEYOND) or E.t0 - t_from > 60_000):
                lose("2:outzone")
                continue
            lv = lvl_at(LV, m, d)
            t_ = time.perf_counter()
            rows, ls = eval_rows(E, xi, src, lv, nbps)
            pt(f"rows src{src} xi{xi}", t_)
            for x in ls:
                lose(f"{src}:{x}")
            if not rows:
                continue
            t_ = time.perf_counter()
            st = state_feats(tk, d, nbps, t_from - V.TAPE_WIN, E.t, E.q, E.agd, E.usd, E.idec, E.tick)
            pt("state", t_)
            t_ = time.perf_counter()
            ti = -1
            if src == 1 and xi == XI_FULL or (src == 2 and zlib.crc32(f"{sym}|{E.t0}|{d}|tape".encode()) % 1_000_000 < keep_pool * 1_000_000):
                ti = len(tapes)
                tapes.append((E.t0, d, src, xi, E.pstar, build_tape(E)))
            pt("tape", t_)
            base = dict(src=src, xi=xi, d=d, m=m + m0, t0=E.t0, pstar=E.pstar, dist0=dist0, l60=lv[0][0] if lv[0][1] else np.nan,
                        l240=lv[1][0] if lv[1][1] else np.nan, l1440=lv[2][0] if lv[2][1] else np.nan, lage=lage, natr=nbps, tape=ti, **st)
            for r in rows:
                r.update(base)
                recs.append(r)
            if src == 2:
                pool_pending.append((rows, d, E.t0))
                n_pool_ev += 1
    trig = {k: np.sort(np.concatenate(v)) if v else np.zeros(0, np.int64) for k, v in trig_t.items()}
    for rows, d, t0 in pool_pending:
        dtr, dpv = pool_trig_cols(trig, d, t0)
        for r in rows:
            r["dtrig"], r["dprev"] = dtr, dpv
    t_ = time.perf_counter()
    save(sym, out_dir, recs, lost, tk.bad)
    os.makedirs(f"{out_dir}/tape", exist_ok=True)
    save_tape(f"{out_dir}/tape/{sym}.npz", tapes)
    pt("save", t_)
    if os.environ.get("TK979_PROF"):
        print(f"{sym}: jobs {n_jobs}, day reads {tk.n_read} {tk.t_read:.1f} s, " + ", ".join(f"{k} {v:.1f} s" for k, v in sorted(prof.items())), flush=True)


SCAL = ("src", "xi", "d", "row", "lat", "m", "t0", "pstar", "dist0", "l60", "l240", "l1440", "lage", "natr", "tape", "t1", "t2", "t2_own5", "t2_med",
        "t2_n", "burst", "burst_x", "move10", "tick_bps", "t_e", "qe", "slip", "filled", "tfill_usd", "tl", "tlw", "take_fb", "kind", "t_x",
        "t_exit", "q_exit", "gross", "mpp_x", "adv_x", "tmpp_x", "mae_x", "mpp_c", "adv_c", "tmpp_c", "mae_c", "t_cancel", "t_last", "q_last")
VEC = (("race", 9, np.int8, -2), ("race_t", 9, np.int32, -1), ("dtrig", len(XIS), np.float64, np.nan), ("dprev", len(XIS), np.float64, np.nan))


def save(sym, out_dir, recs, lost, bad):
    out = {k: np.array([r.get(k, np.nan) for r in recs], np.float64) for k in SCAL}
    for k, wd, dt_, fill in VEC:
        a = np.full((len(recs), wd), fill, dt_)
        for i, r in enumerate(recs):
            if k in r:
                a[i] = r[k]
        out[k] = a
    os.makedirs(out_dir, exist_ok=True)
    np.savez_compressed(f"{out_dir}/{sym}.npz", lost=json.dumps(lost), bad=bad, **out)


# ---------------------------------------------------------------- gates

def _same(a, b):
    return all((x == y) or (isinstance(x, float) and x != x and y != y) for x, y in zip(a, b))


def cmd_trunc(syms, n_total):
    """Truncation gate: for random triggers (xi 1 / 2, both sides) and pool moments, the trigger and the state columns (T1, T2, 10-s features) computed on the
    tick store cut right after the decision print equal the full-data values. The cut store is rebuilt from the cut prints (per-minute sums too)."""
    rng = np.random.default_rng(9793)
    syms = syms.split(",")
    per = -(-n_total // len(syms))
    tot = dict(ev=0, trig=0, state=0, days=0)
    bad_fields = {}
    for sym in syms:
        m0, o, h, l, c, ok, nat, LV, m_lo, m_hi = V.prep(sym)
        CM = V.cand_minutes(h, l, ok, nat, LV, m_lo, m_hi)
        days = np.unique((np.flatnonzero(CM[1] | CM[-1]) + m0) // V.D)
        tk = TickPM(sym, m0, len(h))
        done = 0
        while done < per and len(days):
            a = int(days[rng.integers(len(days))])
            v = tk.day(a)
            if v is None:
                continue
            tot["days"] += 1
            t, p, ag, usd, _ = v
            cand = []
            for d in (1, -1):
                q = p * d
                agd = (ag * d).astype(np.int8)
                lq = LV[60][d][0]
                for xi in XIS:
                    ks = V.tape(t, q, agd, usd, V.XS[xi], V.TAPE_WIN, V.TAPE_GAP)
                    for k in ks:
                        m = int(t[k] // 60_000 - m0)
                        if 0 <= m < len(h) and CM[d][m] and V.ZLO <= (q[k] - lq[m]) / abs(lq[m]) * 1e4 <= V.BEYOND:
                            cand.append((int(k), d, xi, m))
                dm = np.flatnonzero(CM[d][(a * V.D - m0):(a * V.D - m0 + V.D)]) + a * V.D - m0
                for m in rng.permutation(dm)[:12]:
                    ts = int(rng.integers(0, 60_000)) + (int(m) + m0) * 60_000
                    k = int(np.searchsorted(t, ts, "left"))
                    if k < len(t) and t[k] - ts < 60_000:
                        cand.append((int(np.searchsorted(t, t[k], "left")), d, -1, int(m)))
            for ci in rng.permutation(len(cand))[:60]:
                k, d, xi, m = cand[int(ci)]
                nbps = float(nat[m]) * 100
                q = p * d
                agd = (ag * d).astype(np.int8)
                if xi > 0:
                    kt = V.tape(t[:k + 1], q[:k + 1], agd[:k + 1], usd[:k + 1], V.XS[xi], V.TAPE_WIN, V.TAPE_GAP)
                    tot["trig"] += 1
                    if not len(kt) or kt[-1] != k:
                        bad_fields["trigger"] = bad_fields.get("trigger", 0) + 1
                t_from = int(t[k])
                first = int(np.searchsorted(t, t_from, "left"))
                kofs = k - first if xi > 0 else 0
                ts0 = t_from - V.TAPE_WIN
                src = 1 if xi > 0 else 2
                vf = tk.span(ts0, t_from + SPAN_EV)
                tc = TickPM(sym, m0, len(h), cut=(a, k + 1), src=tk)
                vc = tc.span(ts0, t_from + 1)
                if vf is None or vc is None:
                    continue
                Ef, Ec = prep_event(vf, d, src, t_from, kofs), prep_event(vc, d, src, t_from, kofs)
                if isinstance(Ef, str) or isinstance(Ec, str):
                    continue
                sf = state_feats(tk, d, nbps, ts0, Ef.t, Ef.q, Ef.agd, Ef.usd, Ef.idec, Ef.tick)
                sc = state_feats(tc, d, nbps, ts0, Ec.t, Ec.q, Ec.agd, Ec.usd, Ec.idec, Ec.tick)
                tot["state"] += 1
                for key in sf:
                    if not _same([sf[key]], [sc[key]]):
                        bad_fields[key] = bad_fields.get(key, 0) + 1
                done += 1
                tot["ev"] += 1
                if done >= per:
                    break
        print(f"{sym}: events {done}", flush=True)
    res = (f"truncation test (ev.py): events {tot['ev']} on {tot['days']} coin-days of {len(syms)} coins; trigger rechecks {tot['trig']} "
           f"mismatches {bad_fields.get('trigger', 0)}; state rows {tot['state']} (T1, T2, T2 baseline, own-5-min $, burst, move10, tick bps) "
           f"mismatches {sum(v for k, v in bad_fields.items() if k != 'trigger')} {bad_fields}")
    print(res)
    return res


def cmd_ident(syms, ev_dir, run2_dir="/data/tk979/out2"):
    """Identity gate: E1 taker 4-ms entry (src 1, X*) of this engine = run2 taker-4-ms qe (v2 records, src 1, zx 2, ent 2), matched by (d, t0)."""
    n_match = n_bad = n_mine_only = n_run2_only = 0
    lost_sum = {}
    detail = []
    for sym in syms.split(","):
        A = np.load(f"{ev_dir}/{sym}.npz")
        B = np.load(f"{run2_dir}/{sym}.npz")
        s = (A["src"] == 1) & (A["xi"] == XI_FULL) & (A["row"] == 1) & (A["lat"] == 4) & (A["kind"] >= -1)
        def keyed(d_, t0_, qe_):              # (side, ms, k-th record of that side and ms): two triggers at different prices can share a millisecond
            seen, out = {}, {}
            for d, t0, qe in zip(d_, t0_, qe_):
                kk = (int(d), int(t0))
                out[kk + (seen.get(kk, 0),)] = float(qe)
                seen[kk] = seen.get(kk, 0) + 1
            return out
        mine = keyed(A["d"][s], A["t0"][s], A["qe"][s])
        r = (B["src"] == 1) & (B["zx"] == XI_FULL) & (B["ent"] == 2)
        run2 = keyed(B["d"][r], B["t0"][r], B["qe"][r])
        both = mine.keys() & run2.keys()
        bad = [k for k in both if mine[k] != run2[k]]
        n_match += len(both)
        n_bad += len(bad)
        n_mine_only += len(mine.keys() - run2.keys())
        n_run2_only += len(run2.keys() - mine.keys())
        for k, vv in json.loads(str(A["lost"])).items():
            lost_sum[k] = lost_sum.get(k, 0) + vv
        detail.append(f"{sym}: mine {len(mine)}, run2 {len(run2)}, matched {len(both)}, qe mismatches {len(bad)}"
                      + (f" e.g. {[(k, mine[k], run2[k]) for k in bad[:3]]}" if bad else ""))
    print("\n".join(detail))
    res = (f"identity (E1 4-ms qe vs run2 taker-4-ms qe, src 1 X*): matched {n_match}, qe mismatches {n_bad}; only in ev {n_mine_only}, only in run2 {n_run2_only}; "
           f"ev lost {lost_sum}")
    print(res)
    return res


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        import resource
        import time
        t_ = time.time()
        cmd_run(sys.argv[2], sys.argv[3])
        mb = os.path.getsize(f"{sys.argv[3]}/tape/{sys.argv[2]}.npz") / 1e6
        print(f"{sys.argv[2]} {time.time() - t_:.0f} s, peak {resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1e6:.2f} GB, tape {mb:.1f} MB", flush=True)
    elif cmd == "trunc":
        cmd_trunc(sys.argv[2], int(sys.argv[3]))
    elif cmd == "ident":
        cmd_ident(sys.argv[2], sys.argv[3], *(sys.argv[4:5]))
