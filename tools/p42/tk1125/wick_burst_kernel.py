#!/usr/bin/env python3
"""TK-1125 wick-only v3 (rungs from the live burst): `wick_kernel.machines3` with ONE change - the rung level of a second is not `centre - side x depth x sigma` but `lbase[side, s] - side x depth x lunit[side, s]`,
two per-second, per-side arrays built by the caller from the prints BEFORE that second:
  v2 rows        lbase = the live centre, lunit = the live sigma, depth = a fixed multiple of sigma   (this kernel then equals `machines3`: the unit test)
  burst rows     lbase = the burst's running extreme (or the centre), lunit = the burst's own range / speed / excursion so far, depth = a multiple of it.
A second with a NaN / non-positive unit or a NaN base has no rung. `dfloor` (sigma): a rung whose depth below the live centre (side x (centre - level)) is under dfloor x sigma is not placed (0 = no floor).
Everything else (entry modes, the live-centre exit re-pegged every grid second, the fade exit, the 4-ms order delay) is `wick_kernel.exit_trade3` / `machines3` unchanged; the exit is imported, not copied.
Out columns (13): vid, side, rung, t_in, p_in, t_out, p_out, how, net, level, centre, sigma at the fill second, unit at the fill second."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round
from wick_kernel import exit_trade3


@numba.njit(cache=True)
def machines4(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, mode, f, vid, prm, fstat, fref, out, nout):
    """See the module docstring; the arguments are those of `wick_kernel.machines3` plus lbase, lunit (2, ns: row 0 = the buy side sd = +1, row 1 = the sell side sd = -1), dfloor; out has 13 columns."""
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
            sg0 = 0.0
            un0 = 0.0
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
                cc = gc[s]
                un = 0.0
                ss = 0.0
                L = 0.0
                if not touched:
                    un = lunit[sdi, s]
                    bs = lbase[sdi, s]
                    ss = gs[s]
                    if un != un or bs != bs or ss != ss or un <= 0.0:
                        i = nxt
                        continue
                    raw = bs - sd * d * un
                    if sd > 0:
                        L = np.floor(raw / tick + 1e-9) * tick
                    else:
                        L = np.ceil(raw / tick - 1e-9) * tick
                    if dfloor > 0.0 and sd * (cc - L) < dfloor * ss:
                        i = nxt
                        continue
                    if sd * (gy[s] - L) <= half:
                        i = nxt
                        continue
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
                            out[nout, 11] = ss
                            out[nout, 12] = un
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
                            sg0 = ss
                            un0 = un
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
                                        out[nout, 11] = sg0
                                        out[nout, 12] = un0
                                    nout += 1
                                    i = kx + 1
                                    continue
                        elif t[i] - tt > twait:
                            touched = False
                        i += 1
    return nout
