"""TK-990: path classifier of a breakout in the trade frame (pre-registration `kb/task/TK-990/prereg.md` § 2) + the path numbers of § 3.

Pure numpy, no I/O. Frame: SHORT trade, level L = support; depth beyond the level g = (L - P) / L * 1e4 bps (+ = in the trade direction).
Times are ms, ticks ascending. One value each (prereg § 2): chatter guard c = max(0.15 NATR, 3 ticks), far F = 2.0 NATR,
break window 120 min after the signal, post-break window 60 min.
"""
from __future__ import annotations

import numpy as np

MIN = 60_000
BREAK_WIN = 120 * MIN
POST_WIN = 60 * MIN
C_NATR = 0.15
F_NATR = 2.0
C_TICKS = 3
HORIZONS = (5, 15, 30, 60)
K_DELAY = 10_000


def depth_bps(P, L):
    """g(t) in bps for prices P (e8 ints or floats) against the level L."""
    return (L - np.asarray(P, dtype=np.float64)) / float(L) * 1e4


def guard_bps(natr_pct: float, tick_pct: float) -> float:
    """c = max(0.15 NATR, 3 ticks) in bps; natr_pct, tick_pct in percent of the price."""
    return max(C_NATR * natr_pct * 100.0, C_TICKS * tick_pct * 100.0)


def far_bps(natr_pct: float) -> float:
    return F_NATR * natr_pct * 100.0


def _first(mask, lo=0):
    """first index >= lo where mask is true, else a large sentinel."""
    k = np.flatnonzero(mask[lo:])
    return lo + int(k[0]) if len(k) else 1 << 60


def gw_life(g, t, i_s, ic, iz):
    return g[i_s:iz]


def classify(t, g, ts: int, c: float, F: float):
    """Class of one breakout from the ticks (t ms ascending, g bps) at or after the signal `ts`.

    Returns dict(cls, sub, t0, tc, i_c, i_far, i_fail, i_re) with cls in A B C E D; sub in {'', 'C+', 'C_re', 'E_re', 'D1', 'D2'} (a C can carry
    both C+ and C_re: 'C+C_re'). t0 = first touch (g >= 0), tc = confirmed break (g >= +c) within BREAK_WIN of ts.
    """
    t = np.asarray(t)
    g = np.asarray(g, dtype=np.float64)
    out = dict(cls="D", sub="D1", t0=None, tc=None, i_c=None, i_far=None, i_fail=None, i_re=None, a_near=False, adv_far=False, i_adv=None)
    i_s = int(np.searchsorted(t, ts, "left"))
    i_e = int(np.searchsorted(t, ts + BREAK_WIN, "right"))
    if i_e <= i_s:
        return out
    gw = g[i_s:i_e]
    k0 = np.flatnonzero(gw >= 0)
    if len(k0):
        out["t0"] = int(t[i_s + k0[0]])
        out["sub"] = "D2"
    kc = np.flatnonzero(gw >= c)
    if not len(kc):
        ka = np.flatnonzero(gw <= -F)                               # life window without a break = the break window
        if len(ka):
            out["adv_far"], out["i_adv"] = True, i_s + int(ka[0])
        return out
    ic = i_s + int(kc[0])
    tc = int(t[ic])
    out["tc"], out["i_c"] = tc, ic
    iz = int(np.searchsorted(t, tc + POST_WIN, "right"))
    gp = g[ic:iz]
    i_far = _first(gp >= F)
    i_fail = _first(gp <= -c)
    i_re = _first((gp <= 0) & (gp > -c), 1)
    out.update(i_far=None if i_far >= 1 << 60 else ic + i_far, i_fail=None if i_fail >= 1 << 60 else ic + i_fail,
               i_re=None if i_re >= 1 << 60 else ic + i_re)
    ka = np.flatnonzero(gw_life(g, t, i_s, ic, iz) <= -F)          # life window = [signal, tc + 60 min]
    if len(ka):
        out["adv_far"], out["i_adv"] = True, i_s + int(ka[0])
    if i_far < i_fail:
        out["cls"], out["sub"] = ("B" if i_re < i_far else "A"), ""
        if out["cls"] == "A":                                       # A_near: after g >= 2c back to g <= +c before far (never to 0)
            i2 = _first(gp >= 2 * c)
            k_end = min(i_far, i_re, i_fail)
            out["a_near"] = bool(i2 < k_end and (gp[i2:k_end] <= c).any())
    elif i_fail < i_far:
        out["cls"] = "C"
        out["sub"] = ("C+" if i_far < 1 << 60 else "") + ("C_re" if i_re < i_fail else "")
    else:                       # neither far nor fail inside the post window
        out["cls"] = "E"
        out["sub"] = "E_re" if i_re < 1 << 60 else ""
    return out


def peak_stats(t, g, P, Pe: float, te: int, tc: int):
    """§ 3 break-anchored numbers for H in HORIZONS: MFE_b (bps beyond the level), time of the first peak after tc (ms), MAE_pre (bps, price above Pe
    between te and the peak, >= 0)."""
    t = np.asarray(t)
    g = np.asarray(g, dtype=np.float64)
    P = np.asarray(P, dtype=np.float64)
    i_c = int(np.searchsorted(t, tc, "left"))
    i_e = int(np.searchsorted(t, te, "left"))
    res = {}
    for h in HORIZONS:
        iz = int(np.searchsorted(t, tc + h * MIN, "right"))
        gw = g[i_c:iz]
        if not len(gw):
            res[h] = (float("nan"), None, float("nan"))
            continue
        k = int(np.argmax(gw))
        ip = i_c + k
        adv = (P[i_e:ip + 1] - Pe) / Pe * 1e4
        res[h] = (float(gw[k]), int(t[ip]), float(max(0.0, adv.max())) if len(adv) else 0.0)
    return res


def entry_mfe(t, P, Pe: float, te: int):
    """§ 3 entry-anchored MFE_e(H) in bps of Pe (price below Pe is favourable), H in HORIZONS (hindsight ceiling input)."""
    t = np.asarray(t)
    P = np.asarray(P, dtype=np.float64)
    i_e = int(np.searchsorted(t, te, "left"))
    res = {}
    for h in HORIZONS:
        iz = int(np.searchsorted(t, te + h * MIN, "right"))
        w = P[i_e:iz]
        res[h] = float((Pe - w.min()) / Pe * 1e4) if len(w) else float("nan")
    return res


def k_features(t, P, V, taker_buy, L: float, tc: int):
    """§ 5 K block at tc + 10 s: depth g there, tick count in [tc, tc + 10 s], taker-sell share of the notional in the same window, and the
    continuation MFE_k (bps of the price at tc + 10 s, price falling = favourable) over the following 60 min."""
    t = np.asarray(t)
    P = np.asarray(P, dtype=np.float64)
    i_a = int(np.searchsorted(t, tc, "left"))
    i_k = int(np.searchsorted(t, tc + K_DELAY, "right"))      # ticks up to and including tc + 10 s
    if i_k <= i_a:
        return None
    pk = P[i_k - 1]
    v = np.asarray(V, dtype=np.float64)[i_a:i_k]
    sell = ~np.asarray(taker_buy, dtype=bool)[i_a:i_k]
    iz = int(np.searchsorted(t, tc + K_DELAY + POST_WIN, "right"))
    w = P[i_k:iz]
    return dict(k_depth=float((L - pk) / L * 1e4), k_ticks=int(i_k - i_a), k_sell=float(v[sell].sum() / v.sum()) if v.sum() > 0 else float("nan"),
                k_mfe=float((pk - w.min()) / pk * 1e4) if len(w) else 0.0)
