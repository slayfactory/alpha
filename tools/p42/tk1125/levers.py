#!/usr/bin/env python3
"""TK-1125 levers on the per-coin fit (owner words in `kb/task/TK-1125.md`, sections «Per-coin fit …» and «Levers …»).

Seen data only (the days of the tick store 2025-12-12 .. 2026-11-13; a day after 13.11.2026 is never read), a DESCRIPTION, NOT a registered trial, no engine. Everything below is OURS and was written BEFORE any lever money was seen.
The walk-forward fit of `coin_fit.py` (Kalman centre, MAD sigma, the ladder from the coin's own earlier bursts, the choice among 4 variants by the money of the coin's last 8 earlier burst windows) is UNCHANGED;
this module adds (a) a selector = a time-varying gate (which coins, which seconds), (b) one lever at a time on the kernel, replayed on the same decoded tape.

Selector (owner 17.12: «мы можем взять топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» · «объём вообще любой мне кажется от ляма»; turbo-critic F4: the hot watchlist on ALL hours, armed 24 / 72 h after a wick, no window chosen by a burst to come):
  watchlist at an hour boundary h = the N coins of the highest 3-h NATR (the catalogue's NATR: mean true range of the 180 candles BEFORE the minute) among the coins with a trailing 24-h quote volume >= 1 000 000 $ (the 1 440 candles before the minute);
            re-ranked every hour from data before it; the second u uses the list of its hour.
  armed(u)  = on the watchlist at u AND >= k catalogue wicks (events of `setups.py`: depth >= 2 %, 5 candle ranges, rank >= 90 %, either side) of that coin KNOWN within the last W (a wick is known at the close of its 1-min candle: conservative) [AND the extra gate].
  The grid of the coin rests on both sides only while armed (orders are cancelled when it turns off), on EVERY second of the armed time; the armed time is cut into windows of at most 2 h and the fit is redone at the start of each window (a decision D):
  the ladder from the bursts known at D (so the bursts of the current episode count once their last wick is 20 min old), the Kalman centre and sigma from the tape before D, the variant by the coin's last 8 earlier burst windows.
  Rows: all coins armed 24 h (no list: the contrast); top 20 armed 24 h (THE lever base, written before any money); top 20 armed 72 h; top 20 armed 60 min; top 20 with k=2 and k=3 wicks in 24 h; top 20 armed 24 h + the coin's own earlier bursts mostly A;
        top 20 armed 24 h + its last wick returned (half back within 10 s); top 10 and top 40 armed 24 h (sensitivity). Usable count (written before): >= 100 fills on >= 15 coins; if not, the base moves to the 72-h row.
  The fit history (the money the choice of the variant looks at) = the coin's earlier burst windows of `coin_fit.py` (ungated, window -60 min .. +10 min around a burst) re-run under the same lever.

Levers (each alone against the base, same cases; 25 kernel settings + 4 aggregation rows):
  exit: to centre / half / fixed 50, 100, 200 bps from the fill / time-out 30 s, 120 s (600 s = base) / the target follows the LIVE centre (re-pegged every second; turbo-critic: «лимитки следуют за ценой» on the exit too);
  stop: a hard stop K sigma beyond the fill (K = 4, 8, 16: a taker at the first print 4 ms after the stop print); far side off: no buy rung in a down-run / no sell rung in an up-run (the centre clipped >= 10 s in a row);
  depth: the ladder x0.75, x1.25, x1.5, the deepest 3 rungs only, the shallowest 3 only;
  cancel-and-exit: N = 50 / 200 / 1000 ms after the fill the position is closed as a taker when the last print known then is still >= 1 tick through the fill level (no bounce = a break seen); reaction before the real order (virtual rungs):
  the price turn 10 % / 50 % of the way (base 25 %), the volume repeat (notional in the 500 ms after the extreme >= the 500 ms before, price >= 1 tick off the extreme), the tape decay (notional per 500 ms in s 1-2 after / its peak 500-ms bucket <= 0.5, evaluated 2 s after the extreme);
  size: x2 on a coin whose earlier bursts are mostly A, x0.5 / x0 on mostly B; first fill of a case only; latency 2 ms (base 4).
"""
import datetime as dt
import multiprocessing as mp
import os
import sys
import time

import numba
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coin_fit as cf
from coin_fit import (AI, DAY0, DAY1, DAY_MS, EPOCH, KNOWN, MINKNOWN, MK, PRE, POST, SEED, STEP, TK, WARM, ladder_of, tick_of, grid_filter, known_mask)

M42 = "/data/bars/m42"
ROOT = cf.ROOT
NH = (DAY1 - DAY0 + 1) * 24                    # hours of the window
T0_MS = DAY0 * DAY_MS
VOL_MIN = 1_000_000.0                          # $ quote volume of the trailing 24 h
LISTS = (10, 20, 40)
MAXSPAN = 7_200_000                            # an armed stretch is cut into windows of at most 2 h (a new decision D at each start)
GAP_MERGE = 600_000                            # armed stretches closer than 10 min are one window
RUN_SECONDS = 10                               # a clipped centre in the same direction for this many seconds = a run (far side off)
CLIP = cf.CL
HALF_BACK_S = 10.0                             # the last wick "returned" = half back within this many seconds
CAP = 400_000

# parameter vector of the kernel
P_LAT, P_TIMEOUT, P_CANCEL, P_TURN, P_TRIG, P_THR, P_LAG, P_LIVE, P_STOPK, P_SIDEOFF, P_NEW, P_STOPW, P_COINQ, P_COOL, P_SIDESTOP = range(15)
# P_NEW = 1: the exit convention of the owner's exit family (a time-out exit is ordered at te + timeout and arrives lat later; the virtual rung keeps waiting 600 s for its retrace whatever the time-out);
# P_STOPW > 0: a price stop P_STOPW x the wick depth (the fill's distance from the centre) beyond the fill; P_COINQ > 0: the time-out is the quantile P_COINQ of the coin's own earlier time to half back (set per window)
# TK-1125 item 9 (turbo-critic L4): P_COOL > 0: after a break exit (time-out, cancel-and-exit or stop taker) the rung does not enter again for P_COOL ms; P_COOL < 0: it waits until the last price known is back at the centre (a buy rung: y >= centre);
# P_SIDESTOP = k > 1: every position of the side is stopped at the level k x the deepest rung's depth from the centre (a price level past rung 5, the same for all rungs of the side); both default 0 = the old kernel (a prm vector of 13 values is still valid)
BASE_P = (4.0, 600_000.0, 0.0, 0.25, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
FS_BASE = (1.0, 0.5, 1.0, 0.5)                 # exit fraction of variants v0..v3 (v0 / v1 resting, v2 / v3 virtual)


# ---------------------------------------------------------------------------------------------- the kernel (a copy of coin_fit.machines with parameters)
@numba.njit(cache=True)
def grid_filter2(t, p, w0, ns, kg, nw):
    """coin_fit.grid_filter with the Kalman gain kg and the sigma window nw (s) as arguments (equal to it at kg = 0.05, nw = 1800)."""
    n = t.shape[0]
    y = np.empty(ns + 1)
    c = np.empty(ns + 1)
    sg = np.full(ns + 1, np.nan)
    inn = np.zeros(ns + 1)
    j = 0
    last = p[0]
    for s in range(ns + 1):
        u = w0 + s * STEP
        while j < n and t[j] < u:
            last = p[j]
            j += 1
        y[s] = last
    c[0] = y[0]
    sig = np.nan
    for s in range(1, ns + 1):
        e = y[s] - c[s - 1]
        inn[s] = abs(e)
        if s >= cf.SMIN:
            if s % 10 == 0 or sig != sig:
                lo = max(1, s - nw + 1)
                sig = 1.4826 * np.median(inn[lo:s + 1])
            fl = 2e-4 * c[s - 1]
            sg[s] = sig if sig > fl else fl
            lim = cf.CL * sg[s]
            if e > lim:
                e = lim
            elif e < -lim:
                e = -lim
        c[s] = c[s - 1] + kg * e
    return y, c, sg


def range60(y, ns):
    """r[s] = the range (max - min) of the last prices y[s-60 .. s] (0 for s < 60)."""
    r = np.zeros(ns + 1)
    if ns + 1 > 61:
        w = np.lib.stride_tricks.sliding_window_view(y[:ns + 1], 61)
        r[60:] = w.max(axis=1) - w.min(axis=1)
    return r


def rest_range(r):
    """The coin's rest 60-s range at second s = the median of r over the 1 800 s BEFORE s (causal; NaN before 300 s)."""
    import pandas as pd
    return pd.Series(r).rolling(1800, min_periods=300).median().shift(1).to_numpy()


def apply_gate(gate, act, soff, y, sg, w0, ns, tk, side, ladder=None):
    """gate = (burst side only, moving threshold[, unit]). Burst side: from the last catalogue wick known at u_s (tk = its candle close, within 24 h; none -> no order) only the side of that wick is armed (a down wick -> buys only: soff = -1 = sells off);
    moving: the range of the last prints of the last 60 s >= threshold x the unit (a coin at rest is not armed); unit 0 = sigma (the old rows), 1 = the distance of rung 1 of the row's own ladder (ladder[0] x sigma),
    2 = the coin's rest 60-s range (the median of the 60-s range over the 1 800 s before; TK-1125 item 9). Returns (act, soff)."""
    bs, mv = gate[0], gate[1]
    unit = gate[2] if len(gate) > 2 else 0
    a = act.copy()
    us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
    if bs:
        k = np.searchsorted(tk, us, side="right") - 1
        kk = np.maximum(k, 0)
        ok = (k >= 0) & (us - tk[kk] <= 86_400_000) if len(tk) else np.zeros(ns + 1, bool)
        a = (a * ok).astype(np.int8)
        soff = np.where(side[kk] == 1, -1, 1).astype(np.int8) if len(tk) else np.zeros(ns + 1, np.int8)
    if mv > 0:
        r = range60(y, ns)
        if unit == 0:
            ok = (sg == sg) & (r >= mv * np.where(sg == sg, sg, 1.0))
        elif unit == 1:
            ok = (sg == sg) & (r >= mv * ladder[0] * np.where(sg == sg, sg, 1.0))
        else:
            rest = rest_range(r)
            ok = (sg == sg) & (rest > 0) & (r >= mv * np.where(rest > 0, rest, 1.0))
        a = (a * ok).astype(np.int8)
    return a, soff


@numba.njit(cache=True)
def tick_round(x, sd, tick):
    """The target rounded in favour of the passive side: up for a buy position (sd > 0), down for a sell."""
    if sd > 0:
        return np.ceil(x / tick - 1e-9) * tick
    return np.floor(x / tick + 1e-9) * tick


@numba.njit(cache=True)
def exit_trade2(t, p, n, ie, entry_p, tgt, sd, fee_in, tick, lat, timeout, cancel, stopd, live, f, lref, gcv, w0, tlat=0):
    """The exit of a position entered at print ie: (index of the exit print, exit price, how, net bps). how 0 maker at the target, 1 taker at the arming instant, 2 time-out taker, 3 end of tape taker,
    4 cancel-and-exit taker (cancel > 0: at te + cancel the last print known is still >= 1 tick through the entry price -> the market exit arrives at te + cancel + lat),
    5 hard stop taker (stopd > 0: a print more than stopd beyond the entry price -> the market order arrives lat later, the first print at or after is the exit).
    live = 1: the target is re-pegged every second to lref + f x (the centre of that second - lref) (the limit follows the price). tlat = 1: the time-out order is sent at te + timeout and arrives lat later (the first print at or after is the exit)."""
    half = 0.5 * tick
    te = t[ie]
    ta = te + lat
    ns = gcv.shape[0]
    j = ie
    while j < n and t[j] < ta:
        j += 1
    if j >= n:
        kx = n - 1
        xp = p[n - 1]
        how = 3
        fee = TK
    elif sd * (p[j - 1] - tgt) > half:
        kx = j
        xp = p[j]
        how = 1
        fee = TK
    else:
        kx = -1
        xp = 0.0
        how = 0
        fee = MK
        tc = te + cancel
        decided = cancel <= 0
        k = j
        while k < n:
            if (not decided) and t[k] >= tc + lat:
                decided = True
                m = ie
                while m + 1 < n and t[m + 1] <= tc:
                    m += 1
                if sd * (entry_p - p[m]) > half:
                    kx = k
                    xp = p[k]
                    how = 4
                    fee = TK
                    break
            if stopd > 0 and sd * (entry_p - p[k]) > stopd:
                ts = t[k] + lat
                jj = k + 1
                while jj < n and t[jj] < ts:
                    jj += 1
                if jj >= n:
                    jj = n - 1
                kx = jj
                xp = p[jj]
                how = 5
                fee = TK
                break
            tg = tgt
            if live == 1:
                s = int((t[k] - lat - w0) // STEP)
                if s < 0:
                    s = 0
                if s >= ns:
                    s = ns - 1
                tg = tick_round(lref + f * (gcv[s] - lref), sd, tick)
            if sd * (p[k] - tg) > half:
                kx = k
                xp = tg
                how = 0
                fee = MK
                break
            if (t[k] >= te + timeout + lat) if tlat > 0 else (t[k] - te > timeout):
                kx = k
                xp = p[k]
                how = 2
                fee = TK
                break
            k += 1
        if kx < 0:
            kx = n - 1
            xp = p[n - 1]
            how = 3
            fee = TK
    net = sd * (xp - entry_p) / entry_p * 1e4 - fee_in - fee
    return kx, xp, how, net


@numba.njit(cache=True)
def run_flags(y, c, sg, minrun):
    """soff[s] = +1 (buy rungs off) while the last price has been below the centre by more than the clip for >= minrun seconds in a row (a down-run), -1 (sell rungs off) in an up-run, else 0."""
    n = y.shape[0]
    out = np.zeros(n, np.int8)
    run = 0
    last = 0
    for s in range(1, n):
        sgn = 0
        if sg[s] == sg[s]:
            e = y[s] - c[s - 1]
            if e > CLIP * sg[s]:
                sgn = 1
            elif e < -CLIP * sg[s]:
                sgn = -1
        if sgn != 0 and sgn == last:
            run += 1
        elif sgn != 0:
            run = 1
        else:
            run = 0
        last = sgn
        if run >= minrun:
            out[s] = 1 if sgn < 0 else -1
    return out


@numba.njit(cache=True)
def notional_in(t, cn, a, b):
    """Notional of the prints with a <= t < b (cn[k] = notional of the prints before index k)."""
    return cn[np.searchsorted(t, b, side="left")] - cn[np.searchsorted(t, a, side="left")]


@numba.njit(cache=True)
def confirm(t, cn, iext, text, trig, lag, thr):
    """The tape confirmation of a running extreme, evaluated once `lag` ms after it: trig 1 = the volume repeats (notional in (text, text + lag] / notional in [text - lag, text) >= thr),
    trig 2 = the tape decays (notional per 500 ms in [text + 1000, text + 2000) / the peak 500-ms bucket of [text - 2000, text + 2000) <= thr)."""
    if trig == 1:
        before = notional_in(t, cn, text - lag, text)
        after = cn[np.searchsorted(t, text + lag, side="right")] - cn[iext + 1]
        return before > 0 and after >= thr * before
    peak = 0.0
    for b in range(8):
        a = text - 2000 + 500 * b
        v = notional_in(t, cn, a, a + 500)
        if v > peak:
            peak = v
    late = 0.5 * notional_in(t, cn, text + 1000, text + 2000)
    return peak > 0 and late <= thr * peak


@numba.njit(cache=True)
def second_arrays(t, p, w0, lat, ns):
    """(send, smin, smax) of a window for the latency lat: second s holds the prints with t in [w0 + s STEP + lat, w0 + (s+1) STEP + lat); send[s] = the first print of the next second."""
    n = t.shape[0]
    send = np.empty(ns, np.int64)
    smin = np.full(ns, np.inf)
    smax = np.full(ns, -np.inf)
    j = 0
    while j < n and t[j] < w0 + lat:
        j += 1
    for s in range(ns):
        edge = w0 + (s + 1) * STEP + lat
        while j < n and t[j] < edge:
            v = p[j]
            if v < smin[s]:
                smin[s] = v
            if v > smax[s]:
                smax[s] = v
            j += 1
        send[s] = j
    return send, smin, smax


@numba.njit(cache=True)
def machines2(t, p, cn, i0, i1, w0, gy, gc, gs, act, soff, send, smin, smax, ladder, tick, mode, f, fixed, touch_fill, vid, prm, out, nout):
    """Both sides x every rung of one variant over the prints i0 .. i1-1 (entries); exits may run on to the end of the arrays. As coin_fit.machines plus: act[s] == 0 -> no order that second (a virtual rung is forgotten),
    soff[s] == sd (and prm sideoff) -> the side is off that second (a run), prm = (lat, timeout, cancel, turn, trig, thr, lag, live, stopk, sideoff, new, stopw, coinq),
    fixed > 0 -> the exit target is fixed bps from the fill instead of the fraction f of the way to the centre, stopk > 0 -> a hard stop stopk x sigma beyond the fill.
    send[s] = the first print of the next second (second s = the prints with t in [w0 + s STEP + lat, w0 + (s+1) STEP + lat)), smin / smax = the lowest / highest price of second s: a second in which no print can fill or touch is skipped whole
    (the same result as the print-by-print loop of coin_fit.machines: the level, the gate and the last price known are constant within a second)."""
    n = t.shape[0]
    ns = gc.shape[0]
    half = 0.5 * tick
    lat = prm[0]
    timeout = prm[1]
    cancel = prm[2]
    turn = prm[3]
    trig = int(prm[4])
    thr = prm[5]
    lag = prm[6]
    live = 1 if (prm[7] > 0 and fixed <= 0) else 0
    stopk = prm[8]
    useoff = prm[9] > 0
    tlat = 1 if prm[10] > 0 else 0
    twait = 600_000.0 if prm[10] > 0 else timeout
    stopw = prm[11]
    cool = prm[13] if prm.shape[0] > 13 else 0.0
    sidestop = prm[14] if prm.shape[0] > 14 else 0.0
    dmax = ladder[ladder.shape[0] - 1]
    for sdi in range(2):
        sd = 1.0 if sdi == 0 else -1.0
        for r in range(ladder.shape[0]):
            d = ladder[r]
            i = i0
            touched = False
            tt = 0
            ext = 0.0
            c0 = 0.0
            L0 = 0.0
            iext = 0
            text = 0
            checked = False
            cool_until = 0.0
            waitc = False
            while i < i1:
                if t[i] < cool_until:
                    i += 1
                    continue
                s = int((t[i] - lat - w0) // STEP)
                if s < 0 or s >= ns:
                    i += 1
                    continue
                nxt = send[s]
                if act[s] == 0 or (useoff and soff[s] == sd):
                    touched = False
                    i = nxt
                    continue
                ss = gs[s]
                if ss != ss:
                    i = nxt
                    continue
                cc = gc[s]
                if waitc:
                    if sd * (gy[s] - cc) >= 0:
                        waitc = False
                    else:
                        touched = False
                        i = nxt
                        continue
                raw = cc - sd * d * ss
                if sd > 0:
                    L = np.floor(raw / tick + 1e-9) * tick
                else:
                    L = np.ceil(raw / tick - 1e-9) * tick
                if not touched and sd * (gy[s] - L) <= half:
                    i = nxt
                    continue
                if not touched:
                    fthr = -half if (mode == 1 or touch_fill == 1) else half
                    if sd > 0:
                        if smin[s] >= L - fthr:
                            i = nxt
                            continue
                    elif smax[s] <= L + fthr:
                        i = nxt
                        continue
                if mode == 0:
                    diff = sd * (L - p[i])
                    if diff > half or (touch_fill == 1 and diff > -half):
                        if fixed > 0:
                            tgt = L + sd * fixed * 1e-4 * L
                        else:
                            tgt = L + f * (cc - L)
                        tgt = tick_round(tgt, sd, tick)
                        sdist = stopk * ss + stopw * sd * (cc - L)
                        if sidestop > 0:
                            ssd = sd * (L - cc) + sidestop * dmax * ss
                            if ssd > 0 and (sdist <= 0 or ssd < sdist):
                                sdist = ssd
                        kx, xp, how, net = exit_trade2(t, p, n, i, L, tgt, sd, MK, tick, lat, timeout, cancel, sdist, live, f, L, gc, w0, tlat)
                        if nout < out.shape[0]:
                            out[nout, 0] = vid
                            out[nout, 1] = sd
                            out[nout, 2] = r
                            out[nout, 3] = t[i]
                            out[nout, 4] = L
                            out[nout, 5] = t[kx]
                            out[nout, 6] = xp
                            out[nout, 7] = how
                            out[nout, 8] = net
                            out[nout, 9] = L
                            out[nout, 10] = cc
                        nout += 1
                        i = kx + 1
                        if cool != 0 and (how == 2 or how == 4 or how == 5):
                            if cool > 0:
                                cool_until = t[kx] + cool
                            else:
                                waitc = True
                        continue
                    i += 1
                else:
                    if not touched:
                        if sd * (L - p[i]) > -half:
                            touched = True
                            tt = t[i]
                            ext = p[i]
                            iext = i
                            text = t[i]
                            checked = False
                            c0 = cc
                            L0 = L
                        i += 1
                    else:
                        if sd * (ext - p[i]) > 0:
                            ext = p[i]
                            iext = i
                            text = t[i]
                            checked = False
                        full = sd * (c0 - ext)
                        fire = False
                        if trig == 0:
                            fire = full > 0 and sd * (p[i] - ext) >= turn * full
                        elif (not checked) and t[i] >= text + lag:
                            checked = True
                            if full > 0 and sd * (p[i] - ext) >= tick * 0.999:
                                fire = confirm(t, cn, iext, text, trig, lag, thr)
                        if fire:
                            ta = t[i] + lat
                            j = i + 1
                            while j < n and t[j] < ta:
                                j += 1
                            touched = False
                            if j < n:
                                if fixed > 0:
                                    tgt = L0 + sd * fixed * 1e-4 * L0
                                else:
                                    tgt = L0 + f * (c0 - L0)
                                tgt = tick_round(tgt, sd, tick)
                                if sd * (tgt - p[j]) > half:
                                    sdist = stopk * ss + stopw * full
                                    if sidestop > 0:
                                        ssd = sd * (p[j] - c0) + sidestop * dmax * ss
                                        if ssd > 0 and (sdist <= 0 or ssd < sdist):
                                            sdist = ssd
                                    kx, xp, how, net = exit_trade2(t, p, n, j, p[j], tgt, sd, TK, tick, lat, timeout, cancel, sdist, live, f, L0, gc, w0, tlat)
                                    if nout < out.shape[0]:
                                        out[nout, 0] = vid
                                        out[nout, 1] = sd
                                        out[nout, 2] = r
                                        out[nout, 3] = t[j]
                                        out[nout, 4] = p[j]
                                        out[nout, 5] = t[kx]
                                        out[nout, 6] = xp
                                        out[nout, 7] = how
                                        out[nout, 8] = net
                                        out[nout, 9] = L0
                                        out[nout, 10] = c0
                                    nout += 1
                                    i = kx + 1
                                    if cool != 0 and (how == 2 or how == 4 or how == 5):
                                        if cool > 0:
                                            cool_until = t[kx] + cool
                                        else:
                                            waitc = True
                                    continue
                        elif t[i] - tt > twait:
                            touched = False
                        i += 1
    return nout


# ---------------------------------------------------------------------------------------------- levers and selectors (the plan)
# lever = (name, group, params override, fs override (4), fixed bps, ladder op)
def _lv(name, group, prm=None, fs=FS_BASE, fixed=0.0, ladder=None, kal=None, gate=None, own=False):
    p = list(BASE_P)
    for k, v in (prm or {}).items():
        p[k] = v
    return dict(name=name, group=group, prm=np.array(p, dtype=np.float64), fs=tuple(fs), fixed=float(fixed), ladder=ladder, kal=kal, gate=gate, own=own)


LEVERS = [
    _lv("base", "base"),
    _lv("exit to the centre", "exit", fs=(1, 1, 1, 1)),
    _lv("exit half way", "exit", fs=(.5, .5, .5, .5)),
    _lv("exit fixed 50 bps", "exit", fixed=50),
    _lv("exit fixed 100 bps", "exit", fixed=100),
    _lv("exit fixed 200 bps", "exit", fixed=200),
    _lv("time-out 30 s", "exit", prm={P_TIMEOUT: 30_000.0}),
    _lv("time-out 120 s", "exit", prm={P_TIMEOUT: 120_000.0}),
    _lv("exit target on the live centre", "exit", prm={P_LIVE: 1.0}),
    _lv("hard stop 4 sigma", "stop", prm={P_STOPK: 4.0}),
    _lv("hard stop 8 sigma", "stop", prm={P_STOPK: 8.0}),
    _lv("hard stop 16 sigma", "stop", prm={P_STOPK: 16.0}),
    _lv("far side off in a run", "run", prm={P_SIDEOFF: 1.0}),
    _lv("ladder x0.75", "depth", ladder=("scale", 0.75)),
    _lv("ladder x1.25", "depth", ladder=("scale", 1.25)),
    _lv("ladder x1.5", "depth", ladder=("scale", 1.5)),
    _lv("deepest 3 rungs only", "depth", ladder=("sub", (2, 3, 4))),
    _lv("shallowest 3 rungs only", "depth", ladder=("sub", (0, 1, 2))),
    _lv("cancel-and-exit 50 ms", "cancel", prm={P_CANCEL: 50.0}),
    _lv("cancel-and-exit 200 ms", "cancel", prm={P_CANCEL: 200.0}),
    _lv("cancel-and-exit 1000 ms", "cancel", prm={P_CANCEL: 1000.0}),
    _lv("reaction: turn 10 %", "reaction", prm={P_TURN: 0.10}),
    _lv("reaction: turn 50 %", "reaction", prm={P_TURN: 0.50}),
    _lv("reaction: volume repeat", "reaction", prm={P_TRIG: 1.0, P_THR: 1.0, P_LAG: 500.0}),
    _lv("reaction: tape decay", "reaction", prm={P_TRIG: 2.0, P_THR: 0.5, P_LAG: 2000.0}),
    _lv("latency 2 ms", "latency", prm={P_LAT: 2.0}),
    # the owner's exit family (14 lever settings above are the first run; these 8 are added after «что значит висели 600 секунд?))) зачем?)»): the exit is ordered at the instant, the 4 ms counted
    _lv("exit at 1 s if not back", "exit2", prm={P_NEW: 1.0, P_TIMEOUT: 1_000.0}),
    _lv("exit at 3 s if not back", "exit2", prm={P_NEW: 1.0, P_TIMEOUT: 3_000.0}),
    _lv("exit at 10 s if not back", "exit2", prm={P_NEW: 1.0, P_TIMEOUT: 10_000.0}),
    _lv("exit at 30 s if not back", "exit2", prm={P_NEW: 1.0, P_TIMEOUT: 30_000.0}),
    _lv("exit at the coin's own p50 return time", "exit2", prm={P_NEW: 1.0, P_COINQ: 0.5}),
    _lv("exit at the coin's own p90 return time", "exit2", prm={P_NEW: 1.0, P_COINQ: 0.9}),
    _lv("price stop 1 x the fill's own distance from the centre past the fill", "exit2", prm={P_NEW: 1.0, P_STOPW: 1.0}),
    _lv("price stop 2 x the fill's own distance from the centre past the fill", "exit2", prm={P_NEW: 1.0, P_STOPW: 2.0}),
    # the owner's «есть еще дебильные допущения саботирующие намеренно страту?»: our assumptions of coin_fit tested one at a time
    _lv("arm only the burst side (the side of the last wick)", "assume", prm={P_SIDEOFF: 1.0}, gate=(True, 0.0)),
    _lv("arm only while the coin moves (60-s range >= 30 sigma)", "assume", gate=(False, 30.0)),
    _lv("arm only while the coin moves (60-s range >= 60 sigma)", "assume", gate=(False, 60.0)),
    _lv("burst side only and moving (>= 30 sigma)", "assume", prm={P_SIDEOFF: 1.0}, gate=(True, 30.0)),
] + [_lv(f"Kalman gain {g} / sigma window {w} s", "kalman", kal=(g, w)) for g in (0.02, 0.05, 0.10) for w in (600, 1800, 3600) if (g, w) != (0.05, 1800)]
N_LEV_V1 = len(LEVERS)                          # the levers of the three runs before the FIX pass (their run indices stay as they were)
KAL_SET = tuple((g, w) for g in (0.02, 0.05, 0.10) for w in (600, 1800, 3600) if (g, w) != (0.05, 1800))
# TK-1125 item 9 (turbo-critic L4 item 9), one assumption at a time against the base:
LEVERS += [_lv(f"Kalman gain {g} / sigma window {w} s, ladder in its own sigma", "kalman2", kal=(g, w), own=True) for g, w in KAL_SET]
LEVERS += [
    _lv("arm only while the 60-s range >= 0.5 x the distance of rung 1", "moving2", gate=(False, 0.5, 1)),
    _lv("arm only while the 60-s range >= 1 x the distance of rung 1", "moving2", gate=(False, 1.0, 1)),
    _lv("arm only while the 60-s range >= 3 x the coin's rest 60-s range", "moving2", gate=(False, 3.0, 2)),
    _lv("arm only while the 60-s range >= 6 x the coin's rest 60-s range", "moving2", gate=(False, 6.0, 2)),
    _lv("burst side only and the 60-s range >= 1 x the distance of rung 1", "moving2", prm={P_SIDEOFF: 1.0}, gate=(True, 1.0, 1)),
    _lv("burst side only and the 60-s range >= 3 x the coin's rest 60-s range", "moving2", prm={P_SIDEOFF: 1.0}, gate=(True, 3.0, 2)),
    _lv("re-arm cool-down: a rung stays off 60 s after a break exit", "rearm", prm={P_COOL: 60_000.0}),
    _lv("re-arm cool-down: a rung stays off 300 s after a break exit", "rearm", prm={P_COOL: 300_000.0}),
    _lv("re-arm cool-down: a rung stays off until the price is back at the centre", "rearm", prm={P_COOL: -1.0}),
    _lv("side stop at 1.25 x the depth of the deepest rung (from the centre)", "sidestop", prm={P_SIDESTOP: 1.25}),
    _lv("side stop at 1.5 x the depth of the deepest rung (from the centre)", "sidestop", prm={P_SIDESTOP: 1.5}),
    _lv("side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre", "sidestop", prm={P_SIDESTOP: 1.5, P_COOL: -1.0}),
    _lv("exit at 10 s if not back + the rung stays off until the price is back at the centre", "rearm", prm={P_NEW: 1.0, P_TIMEOUT: 10_000.0, P_COOL: -1.0}),
    _lv("exit at 30 s if not back + the rung stays off until the price is back at the centre", "rearm", prm={P_NEW: 1.0, P_TIMEOUT: 30_000.0, P_COOL: -1.0}),
]
N_LEV_OLD = 26                                  # the levers of the first run (their run indices stay as they were)
N_LEV_EXIT = 34                                 # + the 8 of the exit family; the rest = the assumptions and the Kalman settings
AGG_LEVERS = ("size A x2", "size B x0.5", "size B x0", "first fill of an episode only")      # applied at the aggregation on the base run (the money is linear in the size)

# selector = (name, N list or 0 for no list, k wicks, W minutes, extra)
H24, H72 = 24 * 60, 72 * 60
SELECTORS = [
    dict(name="all coins, armed 24 h (no list)", n=0, k=1, w=H24, extra=""),
    dict(name="top 20, armed 24 h", n=20, k=1, w=H24, extra=""),
    dict(name="top 20, armed 72 h", n=20, k=1, w=H72, extra=""),
    dict(name="top 20, armed 60 min", n=20, k=1, w=60, extra=""),
    dict(name="top 20, 2 wicks in 24 h", n=20, k=2, w=H24, extra=""),
    dict(name="top 20, 3 wicks in 24 h", n=20, k=3, w=H24, extra=""),
    dict(name="top 20, armed 24 h, own bursts mostly A", n=20, k=1, w=H24, extra="A"),
    dict(name="top 20, armed 24 h, last wick returned", n=20, k=1, w=H24, extra="R"),
    dict(name="top 10, armed 24 h", n=10, k=1, w=H24, extra=""),
    dict(name="top 40, armed 24 h", n=40, k=1, w=H24, extra=""),
]
MAIN_SEL = 1


def plan_runs():
    """[(fam, selector or -1, lever)]: H = the fit history windows (ungated) under every kernel lever; T = the cases: every selector under the base, the main selector under every kernel lever."""
    runs = [("H", -1, li) for li in range(N_LEV_OLD)]
    runs += [("T", si, 0) for si in range(len(SELECTORS))]
    runs += [("T", MAIN_SEL, li) for li in range(1, N_LEV_OLD)]
    runs += [("H", -1, li) for li in range(N_LEV_OLD, N_LEV_EXIT)]
    runs += [("T", MAIN_SEL, li) for li in range(N_LEV_OLD, N_LEV_EXIT)]
    runs += [("H", -1, li) for li in range(N_LEV_EXIT, N_LEV_V1)]
    runs += [("T", MAIN_SEL, li) for li in range(N_LEV_EXIT, N_LEV_V1)]
    runs += [("H", -1, li) for li in range(N_LEV_V1, len(LEVERS))]          # the item-9 levers (the FIX pass), added over the same windows
    runs += [("T", MAIN_SEL, li) for li in range(N_LEV_V1, len(LEVERS))]
    return runs


RUNS = plan_runs()
RUNS_FROM = RUNS.index(("H", -1, N_LEV_V1)) if os.environ.get("RUNS_FROM", "0") == "v2" else int(os.environ.get("RUNS_FROM", "0"))      # only the runs with an index >= this (the added levers: RUNS_FROM = the first of the added runs; "v2" = the item-9 levers)


def lever_ladder(ladder, op):
    if op is None:
        return ladder
    if op[0] == "scale":
        return ladder * op[1]
    return ladder[list(op[1])]


# ---------------------------------------------------------------------------------------------- the tape (with notional)
class CoinTape2(cf.CoinTape):
    """CoinTape that also returns the notional of every print."""

    def slice2(self, a, b, need_a=None):
        need_a = a if need_a is None else need_a
        ts, ps, qs = [], [], []
        ok = True
        for d in range(int(a // DAY_MS), int((b - 1) // DAY_MS) + 1):
            r = self.day(d)
            if r is None:
                if d * DAY_MS + DAY_MS > need_a:
                    ok = False
                continue
            t, pe8, nv = r[0], r[1], r[2]
            i, j = np.searchsorted(t, [a, b], side="left")
            ts.append(t[i:j])
            ps.append(pe8[i:j])
            qs.append(nv[i:j])
        if not ts:
            return np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0), False
        return np.concatenate(ts), np.concatenate(ps), np.concatenate(qs), ok


class CachedTape:
    """The decoded prints of a coin over its window stretches (stage tape_cache), the same interface as CoinTape2.slice2: slice2(a, b, need_a) = the prints of [a, b) and the same `complete` flag
    (a day without a readable file inside [a, b) that ends after need_a makes it False). A window is always inside one stretch (the stretches are the union of the windows' [D - WARM, wend + 660 s])."""

    def __init__(self, path):
        z = np.load(path)
        self.a, self.b, self.off = z["a"], z["b"], z["off"]
        self.t, self.pe8, self.nv = z["t"], z["pe8"], z["nv"]
        self.miss = set(int(x) for x in z["miss"])

    def slice2(self, a, b, need_a=None):
        need_a = a if need_a is None else need_a
        k = int(np.searchsorted(self.a, a, side="right")) - 1
        if k < 0 or b > self.b[k]:
            raise KeyError(f"window [{a}, {b}) is not inside a cached stretch")
        o0, o1 = int(self.off[k]), int(self.off[k + 1])
        t = self.t[o0:o1]
        i, j = np.searchsorted(t, [a, b], side="left")
        ok = True
        any_day = False
        for d in range(int(a // DAY_MS), int((b - 1) // DAY_MS) + 1):
            if d in self.miss:
                if d * DAY_MS + DAY_MS > need_a:
                    ok = False
            else:
                any_day = True
        if not any_day:
            return np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0), False
        return t[i:j], self.pe8[o0:o1][i:j], self.nv[o0:o1][i:j], ok


def open_tape(sym):
    """The cached tape of the coin when TAPE_CACHE names a directory that holds it, else the decoder of the tick store."""
    d = os.environ.get("TAPE_CACHE", "")
    if d and os.path.exists(f"{d}/{sym}.npz"):
        return CachedTape(f"{d}/{sym}.npz")
    return CoinTape2(sym)


# ---------------------------------------------------------------------------------------------- the watchlist
def coin_series(sym):
    """-> (NATR at the hour boundaries (NH,), trailing 24-h quote volume at them (NH,)) of one coin from the minute store, or None."""
    from bars42 import decode_day
    import setups
    path = f"{M42}/{sym}.m42"
    if not os.path.exists(path):
        return None
    b, days = setups.abs_days_of(path)
    Dm = 1440
    n = (DAY1 - DAY0 + 2) * Dm
    cols = np.full((5, n), np.nan)
    got = False
    for d, off, ln in days:
        if d < DAY0 - 1 or d > DAY1:
            continue
        cols[:, (d - DAY0 + 1) * Dm:(d - DAY0 + 2) * Dm] = decode_day(b[off:off + ln]).astype(np.float64)
        got = True
    if not got:
        return None
    o, h, l, c, q = cols[0] / 1e8, cols[1] / 1e8, cols[2] / 1e8, cols[3] / 1e8, cols[4] / 1e5
    pc = np.full(n, np.nan)
    pc[1:] = c[:-1]
    with np.errstate(invalid="ignore", divide="ignore"):
        tr = np.maximum.reduce([h - l, np.abs(h - pc), np.abs(l - pc)]) / pc
    cs = np.concatenate([[0.0], np.cumsum(np.nan_to_num(tr))])
    bad = np.concatenate([[0], np.cumsum(~np.isfinite(tr))])
    natr = np.full(n, np.nan)
    idx = np.arange(setups.LOOK, n)
    ok = (bad[idx] - bad[idx - setups.LOOK]) == 0
    natr[idx[ok]] = (cs[idx[ok]] - cs[idx[ok] - setups.LOOK]) / setups.LOOK
    qcs = np.concatenate([[0.0], np.cumsum(np.nan_to_num(q))])
    hi = Dm + np.arange(NH) * 60                              # array position of the minute at the hour boundary
    q24 = qcs[hi] - qcs[hi - Dm]
    return natr[hi].astype(np.float32), q24.astype(np.float64)


def rank_table(NAT, Q24):
    """rank[h, coin] = 1 .. (1 = the highest NATR of the hour among the eligible coins: a finite NATR and a trailing 24-h quote volume >= VOL_MIN), 0 = not eligible."""
    elig = np.isfinite(NAT) & (Q24 >= VOL_MIN)
    key = np.where(elig, NAT, -np.inf)
    order = np.argsort(-key, axis=1, kind="stable")
    rows = np.arange(NAT.shape[0])[:, None]
    rr = np.empty(NAT.shape, np.int16)
    rr[rows, order] = np.arange(1, NAT.shape[1] + 1, dtype=np.int16)[None, :]
    return np.where(elig, rr, 0).astype(np.int16)


def stage_watch(outd):
    """The watchlist table: rank[h, coin] = 1 .. (1 = the highest 3-h NATR among the coins with a 24-h quote volume >= 1 M$), 0 = not eligible."""
    os.makedirs(outd, exist_ok=True)
    syms = sorted(s for s in os.listdir(ROOT) if os.path.isdir(f"{ROOT}/{s}"))
    t0 = time.time()
    with mp.Pool(8) as pool:
        res = pool.map(coin_series, syms, chunksize=4)
    keep = [(s, r) for s, r in zip(syms, res) if r is not None]
    names = np.array([s for s, _ in keep])
    NAT = np.stack([r[0] for _, r in keep], axis=1)            # (NH, ncoin)
    Q24 = np.stack([r[1] for _, r in keep], axis=1)
    rank = rank_table(NAT, Q24)
    elig = rank > 0
    np.savez_compressed(f"{outd}/watch.npz", syms=names, rank=rank, natr=NAT, q24=Q24.astype(np.float32))
    n_el = elig.sum(axis=1)
    print(f"coins with minute bars {len(names)}, hours {NH}; eligible per hour min {n_el.min()} median {int(np.median(n_el))} max {n_el.max()}; wall {time.time() - t0:.0f} s", flush=True)
    for N in LISTS:
        on = (rank >= 1) & (rank <= N)
        print(f"list {N}: distinct coins that were on it {int(on.any(axis=0).sum())}; on it per hour min {int(on.sum(axis=1).min())} max {int(on.sum(axis=1).max())}", flush=True)


# ---------------------------------------------------------------------------------------------- the gate (selector masks)
def gate_masks(us, tk, retk, retflag, rank_c, sel, predA):
    """int8 mask over the second grid us (ms) for one selector of one coin. tk: the known times of the coin's wicks (sorted), retk / retflag: the instant the last wick's half return is known and whether it came within HALF_BACK_S,
    rank_c: the coin's rank row (NH,), predA: the coin's earlier bursts are mostly A at the start of the case."""
    W = sel["w"] * 60_000
    cnt = np.searchsorted(tk, us, side="right") - np.searchsorted(tk, us - W, side="right")
    m = cnt >= sel["k"]
    if sel["n"]:
        h = (us - T0_MS) // 3_600_000
        ok = (h >= 0) & (h < NH)
        rk = np.zeros(len(us), np.int64)
        rk[ok] = rank_c[h[ok]]
        m &= (rk >= 1) & (rk <= sel["n"])
    if sel["extra"] == "A":
        m &= bool(predA)
    elif sel["extra"] == "R":
        ix = np.searchsorted(tk, us, side="right") - 1
        okx = ix >= 0
        fl = np.zeros(len(us), bool)
        fl[okx] = retflag[ix[okx]] & (us[okx] >= retk[ix[okx]])
        m &= fl
    return m.astype(np.int8)


def build_windows(tk, rank_c, t_end):
    """The armed stretches of one coin as decision windows [(D, E)] (ms): the union of the 24-h arms of every wick (the contrast row has no list) and of the 72-h arms inside the hours of the top-20 list, merged when closer than
    GAP_MERGE, cut into pieces of at most MAXSPAN, ends clamped to t_end (the exits need the tape after the end of the window)."""
    nmin = NH * 60 + 1
    d = np.zeros(nmin + 2, np.int64)
    d72 = np.zeros(nmin + 2, np.int64)
    m0 = np.clip((tk - T0_MS) // 60_000, 0, nmin).astype(np.int64)
    for W_, dd in ((H24 * 60_000, d), (H72 * 60_000, d72)):
        m1 = np.clip((tk + W_ - T0_MS) // 60_000 + 1, 0, nmin).astype(np.int64)
        np.add.at(dd, m0, 1)
        np.add.at(dd, m1, -1)
    arm24 = np.cumsum(d)[:nmin] > 0
    arm72 = np.cumsum(d72)[:nmin] > 0
    lst = np.zeros(nmin, bool)
    on = np.repeat((rank_c >= 1) & (rank_c <= 20), 60)
    lst[:len(on)] = on
    cov = arm24 | (arm72 & lst)
    if not cov.any():
        return []
    dc = np.diff(np.concatenate([[0], cov.astype(np.int8), [0]]))
    st, en = np.nonzero(dc == 1)[0], np.nonzero(dc == -1)[0]
    segs = []
    for a_, b_ in zip(st, en):
        if segs and a_ - segs[-1][1] < GAP_MERGE // 60_000:
            segs[-1][1] = b_
        else:
            segs.append([a_, b_])
    out = []
    for a_, b_ in segs:
        D0, E = T0_MS + int(a_) * 60_000, min(T0_MS + int(b_) * 60_000, t_end)
        while D0 < E:
            e1 = min(D0 + MAXSPAN, E)
            if e1 - D0 >= 60_000:
                out.append((D0, e1))
            D0 = e1
    return out


def predict_class(cls, tl, D):
    kn = (tl + KNOWN <= D) & np.isfinite(cls)
    if kn.sum() < 3:
        return np.nan, np.zeros(3)
    cnt = np.bincount(cls[kn].astype(int), minlength=3).astype(float)
    top = cnt.max()
    tied = np.nonzero(cnt == top)[0]
    if len(tied) == 1:
        return float(tied[0]), cnt
    last = cls[kn][-1]
    return float(last if int(last) in tied else tied[0]), cnt


# ---------------------------------------------------------------------------------------------- the run of one coin
WCOLS = ("coin", "fam", "id", "D", "wend", "status", "nk", "tick", "c0", "sg0", "r0", "r1", "r2", "r3", "r4", "t_first", "t_last", "n_ev", "pred", "armed_n", "tc50", "tc90")
TCOLS = ("w", "run", "vid", "sd", "rung", "t_in", "p_in", "t_out", "p_out", "how", "net", "level", "centre")
_OUT = None
NAN = float("nan")


def wrow(coin, fam, ident, D, wend, status, nk, tick=0.0, c0=NAN, sg0=NAN, lad=None, tf=NAN, tl=NAN, nev=0, pred=NAN, armed=0, tc50=NAN, tc90=NAN):
    """One window row of WCOLS (22 values)."""
    lad5 = [NAN] * 5
    if lad is not None:
        lad5[:len(lad)] = list(lad)
    return (coin, fam, ident, D, wend, status, nk, tick, c0, sg0, *lad5, tf, tl, nev, pred, armed, tc50, tc90)


def _outbuf():
    global _OUT
    if _OUT is None:
        _OUT = np.zeros((CAP, 11))
    return _OUT


def coin_return_times(tk, half, D):
    """The coin's own time to half back (ms) from the wicks whose 600 s are over before D: (p50, p90), floor 1 s, a wick that never came back in 600 s counts as 600 s, fewer than MINKNOWN such wicks -> 600 s (no rule)."""
    m = tk + 600_000 <= D
    if int(m.sum()) < MINKNOWN:
        return 600_000.0, 600_000.0
    h = np.where(np.isfinite(half[m]), half[m], 600.0)
    h = np.minimum(h, 600.0) * 1000.0
    return (float(min(max(np.quantile(h, 0.5), 1000.0), 600_000.0)), float(min(max(np.quantile(h, 0.9), 1000.0), 600_000.0)))


def run_cfg(t, p, cn, i0, i1, w0, y, c, sg, act, soff, sec, ladder, tick, lever, tcs=(NAN, NAN)):
    """The four variants of one lever setting over one window -> rows (m, 11) or None on overflow. sec = {lat: second_arrays}."""
    out = _outbuf()
    nout = 0
    lad = np.ascontiguousarray(lever_ladder(ladder, lever["ladder"]), dtype=np.float64)
    prm = lever["prm"]
    if prm[P_COINQ] > 0:
        prm = prm.copy()
        prm[P_TIMEOUT] = tcs[0] if prm[P_COINQ] < 0.7 else tcs[1]
    fs = lever["fs"]
    lat = float(prm[P_LAT])
    if lat not in sec:
        sec[lat] = second_arrays(t, p, float(w0), lat, len(c))
    send, smin, smax = sec[lat]
    for vid, (mode, fi) in enumerate(((0, 0), (0, 1), (1, 2), (1, 3))):
        nout = machines2(t, p, cn, i0, i1, w0, y, c, sg, act, soff, send, smin, smax, lad, tick, mode, fs[fi], lever["fixed"], 0, vid, prm, out, nout)
    if nout > CAP:
        return None
    return out[:nout].copy()


T_END = (DAY1 + 1) * DAY_MS - 700_000          # the last instant a window may end (the exits need the tape after it; a day after 13.11.2026 is never read)


def coin_job(job):
    """One coin: the fit-history windows (H, the burst windows of coin_fit) under every kernel lever + the armed windows (T, <= 2 h each, the whole armed time of the coin) under the selectors / levers of RUNS.
    -> (window rows, trade rows, armed intervals)."""
    sym, coin, A, ev, rank_c, only = job[:6]
    AK = job[6] if len(job) > 6 else None                  # depth_sig of every burst in the sigma of each KAL_SET setting (stage attrs_kal): the ladder of a "ladder in its own sigma" row
    tape = open_tape(sym)
    n = len(A)
    t_first, t_last, depth, cls = A[:, AI["t_first"]], A[:, AI["t_last"]], A[:, AI["depth_sig"]], A[:, AI["cls"]]
    tk, tx, half = ev["tk"], ev["tx"], ev["half"]
    retk = np.maximum(tk, tx + np.nan_to_num(half, nan=1e12) * 1000.0)
    retflag = np.nan_to_num(half, nan=1e9) <= HALF_BACK_S
    wins, trades, armed_iv = [], [], []
    items = []                                              # (D, wend, fam, ident, entry_from)
    prev_end = -1e30
    for k in range(n):
        D = t_first[k] - PRE
        wend = t_last[k] + POST
        items.append((D, wend, "H", k, prev_end))
        if int(known_mask(t_last, D).sum()) >= 2:
            prev_end = max(prev_end, wend)
    if only != "H":
        for q, (D0, E) in enumerate(build_windows(tk, rank_c, T_END)):
            items.append((float(D0), float(E), "T", q, float(D0)))
    items.sort(key=lambda x: (x[0], x[2]))
    need_sel = sorted({r[1] for ri_, r in enumerate(RUNS) if r[0] == "T" and ri_ >= RUNS_FROM})
    tj = time.time()
    for itn, (D, wend, fam, ident, ef) in enumerate(items):
        if itn % 200 == 0:
            print(f"  {sym}: window {itn} / {len(items)}, {time.time() - tj:.0f} s", flush=True)
        kn = known_mask(t_last, D)
        nk = int(kn.sum())
        ladder = ladder_of(depth[kn]) if nk >= 2 else None
        famc = 0 if fam == "H" else 1
        if fam == "T" and nk < MINKNOWN:
            continue
        if ladder is None:
            wins.append(wrow(coin, famc, ident, D, wend, -1, nk))
            continue
        w0 = ((int(D - cf.WARM)) // STEP) * STEP
        ns = (int(wend) - w0) // STEP + 1
        masks = {}
        if fam == "T":
            us = w0 + np.arange(ns + 1, dtype=np.int64) * STEP
            lo, hi = int(np.searchsorted(us, D)), int(np.searchsorted(us, wend, side="right"))
            predA = predict_class(cls, t_last, D)[0] == 0
            for si in need_sel:
                m = np.zeros(ns + 1, np.int8)
                m[lo:hi] = gate_masks(us[lo:hi], tk, retk, retflag, rank_c, SELECTORS[si], predA)
                if m.any():
                    masks[si] = m
                    d_ = np.diff(np.concatenate([[0], m.astype(np.int8), [0]]))
                    st, en = np.nonzero(d_ == 1)[0], np.nonzero(d_ == -1)[0]
                    for a_, b_ in zip(st, en):
                        armed_iv.append((len(wins), si, us[a_], us[b_ - 1] + STEP))
            if not masks:
                wins.append(wrow(coin, 1, ident, D, wend, -2, nk))
                continue
        a, b = D - cf.WARM, wend + cf.TIMEOUT + 60_000
        if fam == "H" and ef >= wend:
            wins.append(wrow(coin, 0, ident, D, wend, 0, nk))
            continue
        t, pe8, nv, ok = tape.slice2(a, b, need_a=D)
        if not ok or len(t) < 1000:
            wins.append(wrow(coin, famc, ident, D, wend, 1 if not ok else 2, nk))
            continue
        p = pe8.astype(np.float64) / 1e8
        cn = np.concatenate([[0.0], np.cumsum(nv)])
        i0 = int(np.searchsorted(t, max(D, ef), side="left"))
        i1 = int(np.searchsorted(t, wend, side="right"))
        tick = tick_of(pe8[int(np.searchsorted(t, D, side="left")):])
        y, c, sg = grid_filter(t, p, w0, ns)
        soff = run_flags(y, c, sg, RUN_SECONDS)
        s0 = min(max((int(D) - w0) // STEP, 0), ns)
        wi = len(wins)
        if fam == "H":
            wins.append(wrow(coin, 0, ident, D, wend, 0, nk, tick, c[s0], sg[s0], ladder, t_first[ident], t_last[ident], 0, NAN, 0, *coin_return_times(tk, half, D)))
        else:
            i_, j_ = int(np.searchsorted(tk, D, side="left")), int(np.searchsorted(tk, wend, side="right"))
            wins.append(wrow(coin, 1, ident, D, wend, 0, nk, tick, c[s0], sg[s0], ladder, tk[i_] if j_ > i_ else NAN, tk[j_ - 1] if j_ > i_ else NAN, j_ - i_, predict_class(cls, t_last, D)[0], int(sum(m.sum() for m in masks.values())), *coin_return_times(tk, half, D)))
        ones = np.ones(ns + 1, np.int8)
        sec = {}
        tcs = coin_return_times(tk, half, D)
        kc = {}
        for ri, (rf, si, li) in enumerate(RUNS):
            if rf != fam or ri < RUNS_FROM:
                continue
            if fam == "T" and si not in masks:
                continue
            lv_ = LEVERS[li]
            lad_use = ladder
            if lv_["own"]:
                if AK is None:
                    continue
                lad_use = ladder_of(AK[:, KAL_SET.index(lv_["kal"])][kn])
                if lad_use is None:
                    continue
            if lv_["kal"] is None:
                yk, ck, sgk, sofk = y, c, sg, soff
            else:
                if lv_["kal"] not in kc:
                    y2, c2, s2 = grid_filter2(t, p, float(w0), ns, lv_["kal"][0], float(lv_["kal"][1]))
                    kc[lv_["kal"]] = (y2, c2, s2, run_flags(y2, c2, s2, RUN_SECONDS))
                yk, ck, sgk, sofk = kc[lv_["kal"]]
            actk = masks[si] if fam == "T" else ones
            if lv_["gate"] is not None:
                actk, sofk = apply_gate(lv_["gate"], actk, sofk, yk, sgk, w0, ns, tk, ev["side"], lad_use)
            rows = run_cfg(t, p, cn, i0, i1, w0, yk, ck, sgk, actk, sofk, sec, lad_use, tick, lv_, tcs)
            if rows is None:
                wins[wi] = wins[wi][:5] + (3,) + wins[wi][6:]
                continue
            if len(rows):
                trades.append(np.column_stack([np.full(len(rows), wi), np.full(len(rows), ri), rows]))
    W = np.array(wins, dtype=np.float64).reshape(-1, len(WCOLS))
    T = np.concatenate(trades) if trades else np.zeros((0, len(TCOLS)))
    return W, T, np.array(armed_iv, dtype=np.float64).reshape(-1, 4)


def window_spans(A, tk, rank_c):
    """The tape spans [D - WARM, wend + TIMEOUT + 60 s] of every window of one coin (the history windows of every burst and the armed windows), merged into disjoint stretches [(a, b)]."""
    t_first, t_last = A[:, AI["t_first"]], A[:, AI["t_last"]]
    sp = [(float(t_first[k] - PRE - cf.WARM), float(t_last[k] + POST + cf.TIMEOUT + 60_000)) for k in range(len(A))]
    sp += [(float(D0 - cf.WARM), float(E + cf.TIMEOUT + 60_000)) for D0, E in build_windows(tk, rank_c, T_END)]
    sp.sort()
    out = []
    for a, b in sp:
        if out and a <= out[-1][1]:
            out[-1][1] = max(out[-1][1], b)
        else:
            out.append([a, b])
    return [(int(a), int(b)) for a, b in out]


def _cache_coin(job):
    sym, A, tk, rank_c, outd = job
    tape = CoinTape2(sym)
    spans = window_spans(A, tk, rank_c)
    ts, ps, qs, off, miss = [], [], [], [0], set()
    for a, b in spans:
        for d in range(int(a // DAY_MS), int((b - 1) // DAY_MS) + 1):
            if tape.day(d) is None:
                miss.add(d)
        t, pe8, nv, _ = tape.slice2(a, b, need_a=a)
        ts.append(t)
        ps.append(pe8)
        qs.append(nv)
        off.append(off[-1] + len(t))
    t = np.concatenate(ts) if ts else np.zeros(0, np.int64)
    np.savez_compressed(f"{outd}/{sym}.npz", a=np.array([x[0] for x in spans], np.int64), b=np.array([x[1] for x in spans], np.int64), off=np.array(off, np.int64), t=t,
                        pe8=np.concatenate(ps) if ps else np.zeros(0, np.int64), nv=np.concatenate(qs) if qs else np.zeros(0), miss=np.array(sorted(miss), np.int64))
    return sym, len(spans), len(t)


def stage_tape_cache(attrs_path, events_path, watch_path, outd):
    """The decoded tape of every coin of the run over its window stretches (history windows + armed windows), once; a run with TAPE_CACHE=<outd> reads it instead of the tick store."""
    M, asyms, df, rank, widx = build_ctx(attrs_path, events_path, watch_path)
    os.makedirs(outd, exist_ok=True)
    coins = np.unique(M[:, AI["coin"]]).astype(int)
    coins = [c for c in coins if int((M[:, AI["coin"]] == c).sum()) >= MINKNOWN + 1]
    jobs = []
    for c in coins:
        sym = str(asyms[c])
        g = df[df["sym"] == sym].sort_values("tx_ms")
        tk = np.sort(((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64))
        jobs.append((sym, M[M[:, AI["coin"]] == c], tk, rank[:, widx[sym]] if sym in widx else np.zeros(NH, np.int16), outd))
    only = os.environ.get("ONLY_SYMS", "")
    if only:
        jobs = [j for j in jobs if j[0] in set(only.split(","))]
    jobs.sort(key=lambda j: -len(j[1]))
    t0 = time.time()
    n_sp = n_pr = 0
    with mp.Pool(8) as pool:
        for k, (sym, a, b) in enumerate(pool.imap_unordered(_cache_coin, jobs, chunksize=1)):
            n_sp += a
            n_pr += b
            if k % 20 == 0:
                print(f"{k + 1} / {len(jobs)} coins, {n_pr} prints, {time.time() - t0:.0f} s", flush=True)
    print(f"tape cache: coins {len(jobs)}, stretches {n_sp}, prints {n_pr}, wall {time.time() - t0:.0f} s", flush=True)


def build_ctx(attrs_path, events_path, watch_path):
    import setups
    z = np.load(attrs_path, allow_pickle=True)
    M, asyms = z["M"], z["syms"]
    df = setups.load_events(events_path)
    df = df[df["tx_ms"].notna()].copy()
    w = np.load(watch_path, allow_pickle=True)
    wsyms = list(w["syms"])
    return M, asyms, df, w["rank"], {s: i for i, s in enumerate(wsyms)}


def stage_run(attrs_path, events_path, watch_path, outd, shard, nsh, only=""):
    M, asyms, df, rank, widx = build_ctx(attrs_path, events_path, watch_path)
    kpath = os.environ.get("ATTRS_KAL", "")
    MK = np.load(kpath)["K"] if kpath else None                # (len(M), len(KAL_SET)), the row order of M
    coins = np.unique(M[:, AI["coin"]]).astype(int)
    cnt = {c: int((M[:, AI["coin"]] == c).sum()) for c in coins}
    coins = [c for c in coins if cnt[c] >= MINKNOWN + 1]
    coins.sort(key=lambda c: -cnt[c])
    mine = coins[shard::nsh]
    lim = int(os.environ.get("SMOKE", "0"))
    if lim:
        mine = mine[:lim]
    syms_only = os.environ.get("ONLY_SYMS", "")
    if syms_only:
        keep = set(syms_only.split(","))
        mine = [c for c in coins if str(asyms[c]) in keep][shard::nsh]
    os.makedirs(outd, exist_ok=True)
    t0 = time.time()
    Ws, Ts, Is = [], [], []
    off = 0
    for c in mine:
        sym = str(asyms[c])
        A = M[M[:, AI["coin"]] == c]
        g = df[df["sym"] == sym].sort_values("tx_ms")
        ev = dict(tk=((g["minute"].to_numpy().astype(np.int64) + 1) * 60_000).astype(np.int64), tx=g["tx_ms"].to_numpy().astype(np.int64), half=g["half_s"].to_numpy().astype(np.float64), side=g["side"].to_numpy().astype(np.int64))
        order = np.argsort(ev["tk"], kind="stable")
        ev = {k: v[order] for k, v in ev.items()}
        W, T, I = coin_job((sym, c, A, ev, rank[:, widx[sym]] if sym in widx else np.zeros(NH, np.int16), only, None if MK is None else MK[M[:, AI["coin"]] == c]))
        if len(T):
            T = T.copy()
            T[:, 0] += off
        if len(I):
            I = I.copy()
            I[:, 0] += off
        off += len(W)
        Ws.append(W)
        Ts.append(T)
        Is.append(I)
        print(f"shard {shard}: {sym} windows {len(W)} trades {len(T)}  {time.time() - t0:.0f} s", flush=True)
    W = np.concatenate(Ws) if Ws else np.zeros((0, len(WCOLS)))
    T = np.concatenate(Ts) if Ts else np.zeros((0, len(TCOLS)))
    I = np.concatenate(Is) if Is else np.zeros((0, 4))
    np.savez_compressed(f"{outd}/shard{shard}.npz", W=W, T=T, I=I, wcols=np.array(WCOLS), tcols=np.array(TCOLS), coins=np.array([str(asyms[c]) for c in mine]))
    print(f"shard {shard} done: coins {len(mine)}, windows {len(W)}, trades {len(T)}, wall {time.time() - t0:.0f} s", flush=True)


def _run_shard(args):
    stage_run(*args)


def _kal_coin(job):
    sym, idx, side, te, pe = job
    tape = cf.CoinTape(sym)
    out = np.full((len(idx), len(KAL_SET)), np.nan)
    for k in range(len(idx)):
        a, b = te[k] - cf.WARM, te[k] + 601_000
        t, pe8, ok = tape.slice(a, b, need_a=te[k] - 1000)
        if len(t) < 100 or not ok:
            continue
        p = pe8.astype(np.float64) / 1e8
        w0 = (int(a) // STEP) * STEP
        ns = (int(te[k]) + 601_000 - w0) // STEP
        u = (int(te[k]) - cf.LAT - w0) // STEP
        for j, (g, w) in enumerate(KAL_SET):
            y, c, sg = grid_filter2(t, p, float(w0), ns, g, float(w))
            D = side[k] * (c[u] - pe[k])
            if D > 0 and sg[u] == sg[u]:
                out[k, j] = D / sg[u]
    return idx, out


def stage_attrs_kal(attrs_path, out_path):
    """depth_sig of every burst of attrs.npz recomputed in the Kalman centre and the MAD sigma of each KAL_SET setting (the burst's own filter, the same instant and tape as coin_fit.burst_attrs): the ladder of a Kalman row in its OWN sigma
    (turbo-critic L4 item 9). Only the bursts that have a base depth_sig are computed. Also checks the base setting (0.05, 1800) against the stored depth_sig."""
    z = np.load(attrs_path, allow_pickle=True)
    M, syms = z["M"], z["syms"]
    ok = np.isfinite(M[:, AI["depth_sig"]])
    jobs = []
    for c in np.unique(M[:, AI["coin"]]).astype(int):
        ix = np.nonzero((M[:, AI["coin"]] == c) & ok)[0]
        if len(ix):
            jobs.append((str(syms[c]), ix, M[ix, AI["side"]], M[ix, AI["t_ext"]], M[ix, AI["p_ext"]]))
    jobs.sort(key=lambda j: -len(j[1]))
    t0 = time.time()
    K = np.full((len(M), len(KAL_SET)), np.nan)
    with mp.Pool(8) as pool:
        for ix, o in pool.imap_unordered(_kal_coin, jobs, chunksize=1):
            K[ix] = o
    # the check of the machinery: the base setting through grid_filter2 at the first burst of the largest coins equals the stored depth_sig
    ix0 = np.nonzero(ok)[0][:200]
    chk = _kal_check(M, syms, ix0)
    np.savez_compressed(out_path, K=K, kal=np.array([f"{g}/{w}" for g, w in KAL_SET]))
    fin = np.isfinite(K)
    print(f"attrs_kal: bursts with a base depth {int(ok.sum())}; finite per setting {fin.sum(axis=0).tolist()}; base setting through grid_filter2 vs stored depth_sig on {chk[0]} bursts: max |diff| {chk[1]:.3e}; wall {time.time() - t0:.0f} s", flush=True)


def _kal_check(M, syms, ix):
    d, n = 0.0, 0
    tapes = {}
    for k in ix:
        sym = str(syms[int(M[k, AI["coin"]])])
        tape = tapes.setdefault(sym, cf.CoinTape(sym))
        te, pe, side = M[k, AI["t_ext"]], M[k, AI["p_ext"]], M[k, AI["side"]]
        a, b = te - cf.WARM, te + 601_000
        t, pe8, okk = tape.slice(a, b, need_a=te - 1000)
        if len(t) < 100 or not okk:
            continue
        p = pe8.astype(np.float64) / 1e8
        w0 = (int(a) // STEP) * STEP
        ns = (int(te) + 601_000 - w0) // STEP
        u = (int(te) - cf.LAT - w0) // STEP
        y, c, sg = grid_filter2(t, p, float(w0), ns, 0.05, 1800.0)
        D = side * (c[u] - pe)
        if D > 0 and sg[u] == sg[u]:
            d = max(d, abs(D / sg[u] - M[k, AI["depth_sig"]]))
            n += 1
    return n, d


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "watch":
        stage_watch(sys.argv[2])
    elif cmd == "run":
        attrs, events, watch, outd = sys.argv[2:6]
        if len(sys.argv) >= 8:
            stage_run(attrs, events, watch, outd, int(sys.argv[6]), int(sys.argv[7]))
        else:
            n = 8
            with mp.Pool(n) as pool:
                pool.map(_run_shard, [(attrs, events, watch, outd, s, n) for s in range(n)])
    elif cmd == "tape_cache":
        stage_tape_cache(*sys.argv[2:6])
    elif cmd == "attrs_kal":
        stage_attrs_kal(sys.argv[2], sys.argv[3])
    elif cmd == "agg":
        import levers_agg
        levers_agg.main(sys.argv[2:])
    else:
        raise SystemExit(f"unknown command {cmd}")
