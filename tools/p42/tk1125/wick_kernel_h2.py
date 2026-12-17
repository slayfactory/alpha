#!/usr/bin/env python3
"""TK-1125 H2 kernel: `wick_kernel.machines3` (v2 kernel, unchanged file) with the arming mask given PER SIDE (buy / sell), so that the sell rungs can be armed always and the buy rungs only behind a phase guard.
With actb == acts the output equals `machines3` row for row (checked in `test_wick_h2.py`)."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round
from wick_kernel import exit_trade3


@numba.njit(cache=True)
def machines_h2(t, p, i0, i1, w0, gy, gc, gs, actb, acts, send, smin, smax, ladder, tick, mode, f, vid, prm, fstat, fref, out, nout):
    """`wick_kernel.machines3` with the arming mask PER SIDE: actb (the buy = long rungs, sd +1) and acts (the sell = short rungs, sd -1), all else equal (the H2 sell-first / buy-phase-guard rows).
    `levers.machines2` for the wick-only rows (fixed = 0, touch_fill = 0, soff off, trig 0, no stops, no cool-down): both sides x every rung over the prints i0 .. i1 - 1 (entries), exits run on to the end of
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
        act = actb if sdi == 0 else acts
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
