#!/usr/bin/env python3
"""TK-1125 wick-only v2: the kernel of `levers.machines2` / `levers.exit_trade2` reduced to what the wick-only rows use (no cancel-and-exit, no hard / side stop, no re-arm cool-down, no tape trigger,
no side-off) plus ONE new exit: the FADE exit (how 6). `levers.py` stays unchanged; this copy is checked by the reconcile (the base setting reproduces the stored 8 533 fills, max difference 0)
and by `test_wick_only.py` (equal to `levers.machines2` on the same inputs where the new rule is off).

Exit of a position (the same convention as the owner's exit family `exit2`):
  how 0  maker limit at the target; the target is the fill's own `tgt` (live = 0) or, live = 1, lref + f x (the centre of the CURRENT second - lref) re-pegged every grid second (f = 1: the live Kalman centre);
         the order arrives lat after the decision, a print through it by more than half a tick fills it
  how 1  the target was already through at the arrival of the order: taker at the first print after arrival
  how 2  time-out taker: tlat = 1 -> the order is sent at te + timeout and arrives lat later (the first print at or after is the exit); tlat = 0 -> the old convention, the first print more than `timeout` after the entry
  how 3  end of the tape taker (nothing reached the position before the tape ends)
  how 6  FADE taker: with fref[s_fill] finite, the first print of a second s > s_fill with fstat[s] <= fref[s_fill] (both known at the start of that second) closes the position as a taker (order sent at the
         second's start, arrives lat later = the first print of that second): the reason of the exit is a statistic of the market (set by the caller), not a clock.
"""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round


@numba.njit(cache=True)
def exit_trade3(t, p, n, ie, entry_p, tgt, sd, fee_in, tick, lat, timeout, live, f, lref, gcv, w0, tlat, fstat, fref):
    """(index of the exit print, exit price, how, net bps) of a position entered at print ie (see the module docstring)."""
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
        sf = int((te - lat - w0) // STEP)
        if sf < 0:
            sf = 0
        if sf >= ns:
            sf = ns - 1
        fr = fref[sf]
        usefade = fr == fr
        k = j
        while k < n:
            tg = tgt
            s = int((t[k] - lat - w0) // STEP)
            if s < 0:
                s = 0
            if s >= ns:
                s = ns - 1
            if live == 1:
                tg = tick_round(lref + f * (gcv[s] - lref), sd, tick)
            if sd * (p[k] - tg) > half:
                kx = k
                xp = tg
                how = 0
                fee = MK
                break
            if usefade and s > sf and fstat[s] == fstat[s] and fstat[s] <= fr:
                kx = k
                xp = p[k]
                how = 6
                fee = TK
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
def machines3(t, p, i0, i1, w0, gy, gc, gs, act, send, smin, smax, ladder, tick, mode, f, vid, prm, fstat, fref, out, nout):
    """`levers.machines2` for the wick-only rows (fixed = 0, touch_fill = 0, soff off, trig 0, no stops, no cool-down): both sides x every rung over the prints i0 .. i1 - 1 (entries), exits run on to the end of
    the arrays. prm = (lat, timeout, cancel(0), turn, trig(0), thr, lag, live, stopk(0), sideoff(0), new, stopw(0), coinq, cool(0), sidestop(0)). fstat / fref: the fade statistic and the per-second reference
    (NaN = no fade rule). out rows as machines2: vid, sd, rung, t_in, p_in, t_out, p_out, how, net, level, centre."""
    n = t.shape[0]
    ns = gc.shape[0]
    half = 0.5 * tick
    lat = prm[0]
    timeout = prm[1]
    turn = prm[3]
    live = 1 if prm[7] > 0 else 0
    tlat = 1 if prm[10] > 0 else 0
    twait = 600_000.0 if prm[10] > 0 else timeout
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
            while i < i1:
                s = int((t[i] - lat - w0) // STEP)
                if s < 0 or s >= ns:
                    i += 1
                    continue
                nxt = send[s]
                if act[s] == 0:
                    touched = False
                    i = nxt
                    continue
                ss = gs[s]
                if ss != ss:
                    i = nxt
                    continue
                cc = gc[s]
                raw = cc - sd * d * ss
                if sd > 0:
                    L = np.floor(raw / tick + 1e-9) * tick
                else:
                    L = np.ceil(raw / tick - 1e-9) * tick
                if not touched and sd * (gy[s] - L) <= half:
                    i = nxt
                    continue
                if not touched:
                    fthr = -half if mode == 1 else half
                    if sd > 0:
                        if smin[s] >= L - fthr:
                            i = nxt
                            continue
                    elif smax[s] <= L + fthr:
                        i = nxt
                        continue
                if mode == 0:
                    diff = sd * (L - p[i])
                    if diff > half:
                        tgt = L + f * (cc - L)
                        tgt = tick_round(tgt, sd, tick)
                        kx, xp, how, net = exit_trade3(t, p, n, i, L, tgt, sd, MK, tick, lat, timeout, live, f, L, gc, w0, tlat, fstat, fref)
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
                        continue
                    i += 1
                else:
                    if not touched:
                        if sd * (L - p[i]) > -half:
                            touched = True
                            tt = t[i]
                            ext = p[i]
                            c0 = cc
                            L0 = L
                        i += 1
                    else:
                        if sd * (ext - p[i]) > 0:
                            ext = p[i]
                        full = sd * (c0 - ext)
                        fire = full > 0 and sd * (p[i] - ext) >= turn * full
                        if fire:
                            ta = t[i] + lat
                            j = i + 1
                            while j < n and t[j] < ta:
                                j += 1
                            touched = False
                            if j < n:
                                tgt = L0 + f * (c0 - L0)
                                tgt = tick_round(tgt, sd, tick)
                                if sd * (tgt - p[j]) > half:
                                    kx, xp, how, net = exit_trade3(t, p, n, j, p[j], tgt, sd, TK, tick, lat, timeout, live, f, L0, gc, w0, tlat, fstat, fref)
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
                                    continue
                        elif t[i] - tt > twait:
                            touched = False
                        i += 1
    return nout
