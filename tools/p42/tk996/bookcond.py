#!/usr/bin/env python3
"""TK-996: the book condition on the zone-exit fires — kernel + definitions (pre-registered, `kb/task/TK-996/prereg.md`).

Reads a TK-956 store file (`.t956`: book rows within R ± 1,8 %, integer ticks, trades with the aggressor flag) and answers, for one trade (fill ms, fire ms, level L):

  book at tau = the state with rows t < tau applied (anchors / resets exactly as `tk956/book.py::replay`; a dense numba copy of it, plant-tested against it: `plant.py`);
  D_L(tau)    = bid notional in the band [L x (1 - 10 bps), L]                              (the level)
  D_T(tau)    = bid notional in [best bid x (1 - 10 bps), best bid]                         (the touch)
  TS          = taker-sell notional of the prints in (fill, fire)  (tr_bm = buyer is the maker = the aggressor sells)
  MED         = median of the rolling sums (step 1 s, window w = ceil((fire - fill) / 1 s) seconds, fully inside the 30 min before the fill) of the taker-sell notional; may be 0
  FLOW        = TS > 0 and TS >= MED
  DEPTH_A     = D_L(fire) >= D_L(fill) and D_L(fire) > 0 ;  DEPTH_B = D_T(fire) >= D_T(fill) and D_T(fire) > 0
  Def A = DEPTH_A and FLOW ;  Def B = DEPTH_B and FLOW
No look-ahead: every input is data strictly before the fire second's end (`fire`).
"""
from __future__ import annotations

import math
import os
import sys

import numpy as np
from numba import njit

HERE = os.path.dirname(os.path.abspath(__file__))
for _p in (os.path.join(HERE, "..", "tk956"), "/data/tk956/code/tk956"):
    if os.path.isdir(_p):
        sys.path.insert(0, _p)
import pack  # noqa: E402

BAND = 0.001          # 10 bps
VER_R = 0.003         # |mid - R| <= 30 bps: the store is exact (extract.py docstring)


@njit(cache=False)
def kernel(bt, bk, bq, bbid, rsflag, at, alo, ahi, taus, nK, base, band_lo, band_hi, out):
    """dense replay. bk / alo / ahi are offset ints (k - k0); idx = bk - kmin; kabs = idx + base (base = kmin + k0). band_lo / band_hi (kabs) per tau.
    out[ti] = (best bid kabs, best ask kabs, anchor centre kabs, sum kabs*q over the band, sum kabs*q over the touch band, found) — -1 where missing."""
    qb = np.zeros(nK, np.int64)
    qa = np.zeros(nK, np.int64)
    n = len(bt)
    na = len(at)
    i = 0
    j = 0
    umin = nK
    umax = -1
    cen = -1.0
    for ti in range(len(taus)):
        tau = taus[ti]
        while True:
            if j < na and at[j] < tau and (i >= n or at[j] <= bt[i]):
                lo = alo[j]
                hi = ahi[j]
                if umax >= 0:
                    for k in range(umin, min(lo, umax + 1)):
                        qb[k] = 0
                        qa[k] = 0
                    for k in range(max(hi + 1, umin), umax + 1):
                        qb[k] = 0
                        qa[k] = 0
                    umin = max(umin, lo)
                    umax = min(umax, hi)
                    if umin > umax:
                        umin = nK
                        umax = -1
                cen = (lo + hi) / 2.0
                j += 1
                continue
            if i >= n or bt[i] >= tau:
                break
            if rsflag[i]:
                if umax >= 0:
                    for k in range(umin, umax + 1):
                        qb[k] = 0
                        qa[k] = 0
                umin = nK
                umax = -1
            k = bk[i]
            if bbid[i]:
                qb[k] = bq[i]
            else:
                qa[k] = bq[i]
            if k < umin:
                umin = k
            if k > umax:
                umax = k
            i += 1
        bb = -1
        ba = -1
        if umax >= 0:
            for k in range(umax, umin - 1, -1):
                if qb[k] > 0:
                    bb = k
                    break
            for k in range(umin, umax + 1):
                if qa[k] > 0:
                    ba = k
                    break
        dl = 0.0
        a0 = max(band_lo[ti] - base, 0)
        a1 = min(band_hi[ti] - base, nK - 1)
        for k in range(a0, a1 + 1):
            dl += float(k + base) * float(qb[k])
        dt = 0.0
        if bb >= 0:
            lowk = int(math.ceil(0.999 * (bb + base) - 1e-9)) - base
            for k in range(max(lowk, 0), bb + 1):
                dt += float(k + base) * float(qb[k])
        out[ti, 0] = bb + base if bb >= 0 else -1.0
        out[ti, 1] = ba + base if ba >= 0 else -1.0
        out[ti, 2] = cen + base if cen >= 0 else -1.0
        out[ti, 3] = dl
        out[ti, 4] = dt
        out[ti, 5] = 1.0


class Store:
    """one `.t956` coin-day: meta + the columns the kernel needs (absolute times)."""

    def __init__(self, path: str):
        self.meta, c = pack.read(path)
        m = self.meta
        self.ok = "k0" in m and "tick" in m
        if not self.ok:
            return
        self.k0, self.tick, self.qd = int(m["k0"]), float(m["tick"]), int(m["qd"])
        self.bt, self.bk, self.bq = c["b_t"], c["b_k"], c["b_q"]
        self.bbid = c["b_bid"].astype(np.bool_)
        n = len(self.bt)
        self.rsflag = np.zeros(n + 1, np.bool_)
        if len(c["rs_i"]):
            self.rsflag[c["rs_i"][c["rs_i"] < n]] = True
        self.at, self.alo, self.ahi = c["an_t"], c["an_lo"], c["an_hi"]
        kmin = int(min(self.bk.min(), self.alo.min())) if n else 0
        kmax = int(max(self.bk.max(), self.ahi.max())) if n else 0
        self.kmin = kmin
        self.nK = kmax - kmin + 1
        if self.nK > 20_000_000:
            raise OverflowError(f"level span {self.nK}")
        self.bk_s, self.alo_s, self.ahi_s = self.bk - kmin, self.alo - kmin, self.ahi - kmin
        self.base = kmin + self.k0
        self.tr_t = c.get("tr_t", np.zeros(0, np.int64))
        self.tr_k = c.get("tr_k", np.zeros(0, np.int64))
        self.tr_q = c.get("tr_q", np.zeros(0, np.int64))
        self.tr_bm = c.get("tr_bm", np.zeros(0, bool)).astype(bool)
        self.unv = [tuple(x) for x in m.get("cov", {}).get("unv", [])]
        self.qs = 10.0 ** self.qd

    def depth_scale(self) -> float:
        """sum kabs*q  ->  quote notional"""
        return self.tick / self.qs

    def book(self, taus, band_lo_abs, band_hi_abs):
        """-> array (len(taus), 6): best bid kabs, best ask kabs, anchor centre kabs, D_L, D_T (notional), 1. taus ascending."""
        taus = np.asarray(taus, np.int64)
        out = np.zeros((len(taus), 6), np.float64)
        kernel(self.bt, self.bk_s, self.bq, self.bbid, self.rsflag, self.at, self.alo_s, self.ahi_s, taus, self.nK, self.base,
               np.asarray(band_lo_abs, np.int64), np.asarray(band_hi_abs, np.int64), out)
        out[:, 3] *= self.depth_scale()
        out[:, 4] *= self.depth_scale()
        return out

    def sell_notional(self, t0: int, t1: int) -> float:
        """taker-sell notional of the prints with t0 < t < t1 (ms)."""
        a = int(np.searchsorted(self.tr_t, t0, side="right"))
        b = int(np.searchsorted(self.tr_t, t1, side="left"))
        m = self.tr_bm[a:b]
        return float(np.sum((self.tr_k[a:b][m] + self.k0) * self.tick * (self.tr_q[a:b][m] / self.qs)))

    def sell_ref(self, fill_ms: int, w_s: int) -> tuple[float, int]:
        """(median of the rolling w_s-second taker-sell sums fully inside [fill - 30 min, fill), number of windows); (nan, 0) if w_s > 1800."""
        if w_s > 1800 or w_s < 1:
            return float("nan"), 0
        t0 = fill_ms - 1_800_000
        a = int(np.searchsorted(self.tr_t, t0, side="left"))
        b = int(np.searchsorted(self.tr_t, fill_ms, side="left"))
        m = self.tr_bm[a:b]
        t = self.tr_t[a:b][m]
        v = (self.tr_k[a:b][m] + self.k0) * self.tick * (self.tr_q[a:b][m] / self.qs)
        sec = np.zeros(1800)
        if len(t):
            np.add.at(sec, ((t - t0) // 1000).astype(np.int64), v)
        c = np.concatenate([[0.0], np.cumsum(sec)])
        roll = c[w_s:] - c[:-w_s]
        return float(np.median(roll)), int(len(roll))

    def unverified(self, t0: int, t1: int) -> bool:
        return any(a < t1 and b > t0 for a, b in self.unv)


def band_abs(L: float, tick: float) -> tuple[int, int]:
    """integer ticks of the band [L x (1 - 10 bps), L]: lo = ceil(L (1 - BAND) / tick), hi = floor(L / tick) (float guard 1e-6 of a tick)."""
    return int(math.ceil(L * (1.0 - BAND) / tick - 1e-6)), int(math.floor(L / tick + 1e-6))


def evaluate(st: Store, fill_ms: int, fire_ms: int, L: float) -> dict:
    """one trade -> flags + the four depths + the flow numbers (see the module docstring)."""
    lo, hi = band_abs(L, st.tick)
    o = st.book([fill_ms, fire_ms], [lo, lo], [hi, hi])
    w_s = int(math.ceil((fire_ms - fill_ms) / 1000.0))
    med, nw = st.sell_ref(fill_ms, w_s)
    ts = st.sell_notional(fill_ms, fire_ms)
    d = dict(w_s=w_s, ts=ts, med=med, nwin=nw, bb=[float(o[0, 0]), float(o[1, 0])], ba=[float(o[0, 1]), float(o[1, 1])],
             dl=[float(o[0, 3]), float(o[1, 3])], dt=[float(o[0, 4]), float(o[1, 4])], cen=[float(o[0, 2]), float(o[1, 2])])
    ok = True
    why = []
    for i in (0, 1):
        bb, ba, cen = o[i, 0], o[i, 1], o[i, 2]
        if bb < 0 or ba < 0 or bb >= ba:
            ok = False
            why.append("nobook" if i == 0 else "nobook_fire")
        elif cen < 0 or abs((bb + ba) / 2.0 - cen) / cen > VER_R:
            ok = False
            why.append("far_anchor" if i == 0 else "far_anchor_fire")
    if st.unverified(fill_ms, fire_ms):
        ok = False
        why.append("unverified")
    if w_s > 1800 or nw == 0:
        ok = False
        why.append("no_ref")
    d["valid"], d["why"] = ok, why
    if ok:
        flow = ts > 0 and ts >= med
        da = d["dl"][1] >= d["dl"][0] and d["dl"][1] > 0
        db = d["dt"][1] >= d["dt"][0] and d["dt"][1] > 0
        d.update(flow=bool(flow), depth_a=bool(da), depth_b=bool(db), A=bool(da and flow), B=bool(db and flow))
    return d
