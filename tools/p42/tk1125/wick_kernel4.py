#!/usr/bin/env python3
"""TK-1125 wick-only v3 kernel: `wick_kernel.machines3` (v2) with the exit side replaced by ONE pass that returns, for every position, the v2 rule-a exit AND the exits of R return-reaction rules.

Rule a (the reference, the v2 exit): a maker limit at the live Kalman centre, re-pegged every grid second, no clock, no fade; closed as a taker only at the end of the tape of the window. The scan for the NEXT fill of the rung
continues after rule a's exit, so every rule is run on EXACTLY the same fills (a paired comparison: no re-fill after an early cut, no mix of exit and entry).

A reaction rule only ever closes a position EARLIER than rule a does, as a TAKER (3.5 bps), by the first print at or after the order arrives (4 ms after the decision); the maker target keeps resting until the rule fires, and a print through
the target wins over a rule that would fire on the same print (as the v2 fade rule). Each rule is decided at the START of a grid second s > the fill's second with the prints before that second only (state `best`, `lastb`, `y[s]`, `sg[s]`,
`tstat[s]` are all known at u_s = w0 + s STEP; the order arrives at u_s + lat = the start of the kernel's second s and fills at its first print). Armed: only after the price has made a new best ABOVE the entry limit (a long; below it for a
short), i.e. the bounce has taken back the fill's own adverse move; before that no reaction rule can fire (the stops of the card's item 3 lost their money in the first second after the fill).
  kind 1 (how 7) STALL  no new best price for X ms (best = the best print since the fill; X = par[r], the coin's own earlier measure, set by the caller; NaN = no rule)
  kind 2 (how 8) TRAIL  the last print before the second (y[s], the close of the previous second) is par[r] x sg[s] (the live MAD sigma) or more below the best price
  kind 3 (how 9) TAPE   the print count of the last 10 s before the second (tstat[s]) is at or below its pre-burst level (tref[second of the fill], set by the caller)
Output of `exit_trade4`: res (R + 1, 4) = (index of the exit print, exit price, how, net bps) for rule a (row 0) and for each reaction rule (row r + 1; the rule's own exit when it fired, else rule a's).
"""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round

K_STALL, K_TRAIL, K_TAPE = 1, 2, 3
HOW_OF_KIND = (0, 7, 8, 9)


@numba.njit(cache=True)
def _net(sd, xp, entry_p, fee_in, fee):
    return sd * (xp - entry_p) / entry_p * 1e4 - fee_in - fee


@numba.njit(cache=True)
def exit_trade4(t, p, n, ie, entry_p, tgt, sd, fee_in, tick, lat, live, f, lref, gcv, gy, gsg, w0, kinds, par, tstat, tref, res):
    """See the module docstring. `tgt` is the target at the fill moment (used only for the 'already through at the arrival' test, as in `exit_trade3`); live = 1: re-pegged every second to lref + f (gcv[s] - lref)."""
    half = 0.5 * tick
    R = kinds.shape[0]
    te = t[ie]
    ta = te + lat
    ns = gcv.shape[0]
    j = ie
    while j < n and t[j] < ta:
        j += 1
    if j >= n:
        nt = _net(sd, p[n - 1], entry_p, fee_in, TK)
        for r in range(R + 1):
            res[r, 0] = n - 1
            res[r, 1] = p[n - 1]
            res[r, 2] = 3
            res[r, 3] = nt
        return
    if sd * (p[j - 1] - tgt) > half:
        nt = _net(sd, p[j], entry_p, fee_in, TK)
        for r in range(R + 1):
            res[r, 0] = j
            res[r, 1] = p[j]
            res[r, 2] = 1
            res[r, 3] = nt
        return
    sf = int((te - lat - w0) // STEP)
    if sf < 0:
        sf = 0
    if sf >= ns:
        sf = ns - 1
    fr = tref[sf]
    usetape = fr == fr
    fired = np.zeros(R, np.bool_)
    best = p[ie]
    lastb = float(te)
    armed = False
    m = ie + 1
    s_eval = sf
    kx = -1
    xp = 0.0
    how = 0
    fee = MK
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
        if s > s_eval:
            u = w0 + s * STEP
            while m < n and t[m] < u:
                if sd * (p[m] - best) > 0:
                    best = p[m]
                    lastb = float(t[m])
                m += 1
            if not armed and sd * (best - entry_p) > 0:
                armed = True
            s_eval = s
            if armed:
                for r in range(R):
                    if fired[r]:
                        continue
                    kd = kinds[r]
                    trig = False
                    if kd == 1:
                        x = par[r]
                        trig = (x == x) and (u - lastb >= x)
                    elif kd == 2:
                        gs = gsg[s]
                        trig = (gs == gs) and (sd * (best - gy[s]) >= par[r] * gs)
                    elif kd == 3:
                        trig = usetape and (tstat[s] == tstat[s]) and (tstat[s] <= fr)
                    if trig:
                        fired[r] = True
                        res[r + 1, 0] = k
                        res[r + 1, 1] = p[k]
                        res[r + 1, 2] = 6 + kd
                        res[r + 1, 3] = _net(sd, p[k], entry_p, fee_in, TK)
        k += 1
    if kx < 0:
        kx = n - 1
        xp = p[n - 1]
        how = 3
        fee = TK
    res[0, 0] = kx
    res[0, 1] = xp
    res[0, 2] = how
    res[0, 3] = _net(sd, xp, entry_p, fee_in, fee)
    for r in range(R):
        if not fired[r]:
            res[r + 1, 0] = res[0, 0]
            res[r + 1, 1] = res[0, 1]
            res[r + 1, 2] = res[0, 2]
            res[r + 1, 3] = res[0, 3]


@numba.njit(cache=True)
def max_pause(t, p, ie, kx, sd, entry_p):
    """The longest pause (ms) between two new best prints of a position that reached its target, from the print that first made a best price above the entry to the exit print (the last gap = last new best -> exit
    print counts). 0 when the price never made a best above the entry."""
    best = p[ie]
    armed = False
    last = 0.0
    mg = 0.0
    for m in range(ie + 1, kx + 1):
        if sd * (p[m] - best) > 0:
            best = p[m]
            if armed:
                g = t[m] - last
                if g > mg:
                    mg = g
                last = float(t[m])
            elif sd * (best - entry_p) > 0:
                armed = True
                last = float(t[m])
    if armed:
        g = t[kx] - last
        if g > mg:
            mg = g
    return mg


@numba.njit(cache=True)
def max_giveback(t, p, n, ie, kx, sd, entry_p, lat, gy, gsg, w0):
    """The largest give-back from the best price, in live sigma, a position that reached its target showed at the starts of the grid seconds after the fill (the trail rule's own statistic: state from the prints before the second,
    the close of the previous second `gy[s]`, sigma `gsg[s]`; only after the best price was above the entry). 0 when never armed."""
    ns = gy.shape[0]
    te = t[ie]
    sf = int((te - lat - w0) // STEP)
    if sf < 0:
        sf = 0
    if sf >= ns:
        sf = ns - 1
    best = p[ie]
    armed = False
    m = ie + 1
    s_eval = sf
    mg = 0.0
    for k in range(ie + 1, kx + 1):
        s = int((t[k] - lat - w0) // STEP)
        if s < 0:
            s = 0
        if s >= ns:
            s = ns - 1
        if s > s_eval:
            u = w0 + s * STEP
            while m < n and t[m] < u:
                if sd * (p[m] - best) > 0:
                    best = p[m]
                m += 1
            if not armed and sd * (best - entry_p) > 0:
                armed = True
            s_eval = s
            if armed:
                gs = gsg[s]
                if gs == gs and gs > 0:
                    g = sd * (best - gy[s]) / gs
                    if g > mg:
                        mg = g
    return mg


@numba.njit(cache=True)
def seed_rng(seed):
    np.random.seed(seed)


@numba.njit(cache=True)
def random_cuts(t, p, n, ie, kxa, sd, entry_p, fee_in, lat, net_a, out):
    """The shuffle null of the reaction rules: out[d] = the net bps of the position if it were cut at a RANDOM decision time uniform over its own holding time [te, t_exit_a - lat] (a taker, the order arrives lat after the decision,
    the first print at or after it), or net_a when that print is not before rule a's exit. One draw of the numba generator per element of `out`."""
    te = t[ie]
    span = float(t[kxa] - te) - lat
    for d in range(out.shape[0]):
        u = np.random.random()
        if span <= 0.0:
            out[d] = net_a
            continue
        arr = te + u * span + lat
        j = ie
        lo = ie
        hi = kxa
        while lo < hi:
            mid = (lo + hi) // 2
            if t[mid] < arr:
                lo = mid + 1
            else:
                hi = mid
        j = lo
        if j >= kxa:
            out[d] = net_a
        else:
            out[d] = _net(sd, p[j], entry_p, fee_in, TK)


@numba.njit(cache=True)
def machines4(t, p, i0, i1, w0, gy, gc, gs, act, send, smin, smax, ladder, tick, mode, f, vid, prm, kinds, par, tstat, tref, out, nout):
    """`wick_kernel.machines3` with `exit_trade4`: both sides x every rung over the prints i0 .. i1 - 1; the scan continues after RULE A's exit (the same fills for every rule). prm = (lat, timeout, cancel, turn, trig, thr, lag,
    live, ...) as in `machines3` (the timeout is unused: no clock); par = (the rule parameters of this row, one per kind). out rows: vid, sd, rung, ie, kx_a, t_in, p_in, level, centre, then (t_out, p_out, how, net) for rule a and
    for each of the R reaction rules (width 9 + 4 (R + 1))."""
    n = t.shape[0]
    ns = gc.shape[0]
    R = kinds.shape[0]
    half = 0.5 * tick
    lat = prm[0]
    turn = prm[3]
    live = 1 if prm[7] > 0 else 0
    twait = 600_000.0
    res = np.zeros((R + 1, 4))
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
                        exit_trade4(t, p, n, i, L, tgt, sd, MK, tick, lat, live, f, L, gc, gy, gs, w0, kinds, par, tstat, tref, res)
                        if nout < out.shape[0]:
                            out[nout, 0] = vid
                            out[nout, 1] = sd
                            out[nout, 2] = r
                            out[nout, 3] = i
                            out[nout, 4] = res[0, 0]
                            out[nout, 5] = t[i]
                            out[nout, 6] = L
                            out[nout, 7] = L
                            out[nout, 8] = cc
                            for q in range(R + 1):
                                out[nout, 9 + 4 * q] = t[int(res[q, 0])]
                                out[nout, 10 + 4 * q] = res[q, 1]
                                out[nout, 11 + 4 * q] = res[q, 2]
                                out[nout, 12 + 4 * q] = res[q, 3]
                        nout += 1
                        i = int(res[0, 0]) + 1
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
                                    exit_trade4(t, p, n, j, p[j], tgt, sd, TK, tick, lat, live, f, L0, gc, gy, gs, w0, kinds, par, tstat, tref, res)
                                    if nout < out.shape[0]:
                                        out[nout, 0] = vid
                                        out[nout, 1] = sd
                                        out[nout, 2] = r
                                        out[nout, 3] = j
                                        out[nout, 4] = res[0, 0]
                                        out[nout, 5] = t[j]
                                        out[nout, 6] = p[j]
                                        out[nout, 7] = L0
                                        out[nout, 8] = c0
                                        for q in range(R + 1):
                                            out[nout, 9 + 4 * q] = t[int(res[q, 0])]
                                            out[nout, 10 + 4 * q] = res[q, 1]
                                            out[nout, 11 + 4 * q] = res[q, 2]
                                            out[nout, 12 + 4 * q] = res[q, 3]
                                    nout += 1
                                    i = int(res[0, 0]) + 1
                                    continue
                        elif t[i] - tt > twait:
                            touched = False
                        i += 1
    return nout
