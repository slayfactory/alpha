#!/usr/bin/env python3
"""TK-1125 H1 kernel: the life of the burst decides the re-arming and the exit (turbo-critic record `tk1125-turbo-critic-2026-12-17-hypotheses.md`, H1).

The machinery of `wick_kernel.machines3` (the wick-only v2 kernel: live Kalman centre re-pegged every grid second, no clock, 4 ms order delay), restructured as an event merge so that a rule can couple the rungs:
  block = 1   (a) NO RE-ARM while the burst is alive: a same-side fill opens a block from te + lat (the cancel of the resting rungs arrives lat later; fills inside that lat stand) until the tape of the burst has FADED;
              bdelay > lat (variant c): the block opens only te + bdelay after the fill (bdelay = the coin's own fade time: a stack inside the usual life of a wick stands, a fill added after the burst outlived it is not taken); NaN = no block (not measured);
              a rung that would fill inside the block is not filled and is re-armed fresh (a new touch is needed) at the fade second + lat.
  tpull > 0   (b) PULLED TARGET: a position whose burst is still alive tpull ms after its fill (tpull = the coin's own fade time, set by the caller from earlier fills only) has its resting maker target pulled from the
              live centre to the nearest bounce = the best price printed since the fill (floor: the entry price), re-pegged each grid second from prints BEFORE the second (a maker order, never a stop). how 7 = filled at a pulled target.
Fade (the same for both rules, from the tape only, up to the decision): fstat[s] = the notional printed in the 10 s BEFORE second s (prints with t < w0 + s STEP); fthr[s] = 3 x the coin's own MEAN of that number over the 1 800 s that
ended 60 s before s (NaN = no reference = no fade rule). The burst of a fill at second sf has faded at the first second s > sf with fstat[s] <= fthr[sf].
block = 0 and tpull = NaN reproduces `wick_kernel.machines3` of the v2 rule a exactly (reconcile in the run)."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round

BIG = 1e18


@numba.njit(cache=True)
def fade_sec(fstat, fthr, sf, ns):
    """First second s > sf with fstat[s] <= fthr[sf] (both known at the start of s), else -1 (never faded in the tape, or no reference)."""
    fr = fthr[sf]
    if fr != fr:
        return -1
    for s in range(sf + 1, ns):
        v = fstat[s]
        if v == v and v <= fr:
            return s
    return -1


@numba.njit(cache=True)
def exit_trade5(t, p, n, ie, entry_p, tgt, sd, fee_in, tick, lat, f, lref, gcv, w0, fstat, fthr, tpull):
    """(index of the exit print, exit price, how, net bps): how 0 maker at the live centre, 1 taker (the target was already through), 3 end of the tape, 7 maker at the pulled target."""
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
        spull = ns + 10
        if tpull == tpull:
            fs = fade_sec(fstat, fthr, sf, ns)
            if fthr[sf] == fthr[sf]:
                sp = int(np.ceil((te + tpull - w0) / STEP))
                if sp <= sf:
                    sp = sf + 1
                if fs < 0 or fs > sp:                # the burst is still alive at the decision second sp
                    spull = sp
        gbest = sd * entry_p
        b = ie
        k = j
        while k < n:
            s = int((t[k] - lat - w0) // STEP)
            if s < 0:
                s = 0
            if s >= ns:
                s = ns - 1
            tg = tick_round(lref + f * (gcv[s] - lref), sd, tick)
            if s >= spull:
                dt = w0 + s * STEP
                while b < n and t[b] < dt:
                    g = sd * p[b]
                    if g > gbest:
                        gbest = g
                    b += 1
                gt = sd * tg
                if gbest < gt:
                    gt = gbest
                tp = sd * gt
                if sd * (p[k] - tp) > half:
                    kx = k
                    xp = tp
                    how = 0 if tp == tg else 7
                    fee = MK
                    break
            elif sd * (p[k] - tg) > half:
                kx = k
                xp = tg
                how = 0
                fee = MK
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
def next_entry(t, p, i, i1, w0, gy, gc, gs, act, send, smin, smax, sd, d, tick, mode, f, lat, turn, twait, res):
    """The first fill of the rung (side sd, depth d sigma) scanning the prints from i (the body of `wick_kernel.machines3` for one rung, up to its first fill). res = (entry print, entry price, fee flag 0 maker / 1 taker,
    level, centre, target); False when there is none before i1. A fresh scan at i is the state the kernel has after an exit (nothing touched)."""
    n = t.shape[0]
    ns = gc.shape[0]
    half = 0.5 * tick
    touched = False
    tt = 0.0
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
                tgt = tick_round(L + f * (cc - L), sd, tick)
                res[0] = i
                res[1] = L
                res[2] = 0.0
                res[3] = L
                res[4] = cc
                res[5] = tgt
                return True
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
                        tgt = tick_round(L0 + f * (c0 - L0), sd, tick)
                        if sd * (tgt - p[j]) > half:
                            res[0] = j
                            res[1] = p[j]
                            res[2] = 1.0
                            res[3] = L0
                            res[4] = c0
                            res[5] = tgt
                            return True
                elif t[i] - tt > twait:
                    touched = False
                i += 1
    return False


@numba.njit(cache=True)
def machines5(t, p, i0, i1, w0, gy, gc, gs, act, send, smin, smax, ladder, tick, mode, f, vid, lat, turn, twait, block, bdelay, tpull, fstat, fthr, cb, out, nout):
    """All rungs of both sides, fills taken in time order. cb (2, 3) = the block state carried from the coin's earlier windows, per side (buy, sell): (block start ms, the fade threshold 3 x reference of the fill that set the block,
    its fill time); NaN threshold = no block. At the start the fade of that burst is searched in THIS window's grid (the same statistic) from the second after the fill (and not before the 11th second of the grid: the first 10 s of a grid
    hold less than 10 s of tape); at the end cb holds the state for the next window. out rows: vid, sd, rung, t_in, p_in, t_out, p_out, how, net, level, centre, fade_ms (te -> start of the fade second, NaN = never / no reference), tpull."""
    n = t.shape[0]
    ns = gc.shape[0]
    nr = ladder.shape[0]
    nk = 2 * nr
    cand = np.zeros((nk, 6))
    has = np.zeros(nk, np.bool_)
    res = np.zeros(6)
    for key in range(nk):
        sd = 1.0 if key < nr else -1.0
        has[key] = next_entry(t, p, i0, i1, w0, gy, gc, gs, act, send, smin, smax, sd, ladder[key % nr], tick, mode, f, lat, turn, twait, res)
        cand[key, :] = res
    bfrom = np.zeros(2)
    buntil = np.zeros(2)
    if block == 1:
        for k2 in range(2):
            if cb[k2, 1] == cb[k2, 1]:
                s0 = int((cb[k2, 2] - w0) // STEP) + 1
                if s0 < 10:
                    s0 = 10
                fs0 = -1
                for s2 in range(s0, ns):
                    v2 = fstat[s2]
                    if v2 == v2 and v2 <= cb[k2, 1]:
                        fs0 = s2
                        break
                bfrom[k2] = cb[k2, 0]
                buntil[k2] = (w0 + fs0 * STEP + lat) if fs0 >= 0 else BIG
    while True:
        best = -1
        bi = n + 5
        for key in range(nk):
            if has[key] and int(cand[key, 0]) < bi:
                bi = int(cand[key, 0])
                best = key
        if best < 0:
            break
        sdi = 0 if best < nr else 1
        sd = 1.0 if sdi == 0 else -1.0
        r = best % nr
        ie = bi
        te = t[ie]
        if block == 1 and te >= bfrom[sdi] and te < buntil[sdi]:
            j = int(np.searchsorted(t, buntil[sdi]))
            if j >= i1:
                has[best] = False
                continue
            has[best] = next_entry(t, p, j, i1, w0, gy, gc, gs, act, send, smin, smax, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
            cand[best, :] = res
            continue
        entry_p = cand[best, 1]
        fee_in = MK if cand[best, 2] == 0.0 else TK
        kx, xp, how, net = exit_trade5(t, p, n, ie, entry_p, cand[best, 5], sd, fee_in, tick, lat, f, cand[best, 3], gc, w0, fstat, fthr, tpull)
        sf = int((te - lat - w0) // STEP)
        if sf < 0:
            sf = 0
        if sf >= ns:
            sf = ns - 1
        fs = fade_sec(fstat, fthr, sf, ns)
        fade_ms = np.nan
        if fs >= 0:
            fade_ms = (w0 + fs * STEP) - te
        if nout < out.shape[0]:
            out[nout, 0] = vid
            out[nout, 1] = sd
            out[nout, 2] = r
            out[nout, 3] = te
            out[nout, 4] = entry_p
            out[nout, 5] = t[kx]
            out[nout, 6] = xp
            out[nout, 7] = how
            out[nout, 8] = net
            out[nout, 9] = cand[best, 3]
            out[nout, 10] = cand[best, 4]
            out[nout, 11] = fade_ms
            out[nout, 12] = tpull
        nout += 1
        if block == 1 and fthr[sf] == fthr[sf] and bdelay == bdelay:
            nu = (w0 + fs * STEP + lat) if fs >= 0 else BIG
            bs = te + lat
            if bdelay > lat:
                bs = te + bdelay
            if te < buntil[sdi]:
                if nu > buntil[sdi]:
                    buntil[sdi] = nu
                    cb[sdi, 0] = bfrom[sdi]
                    cb[sdi, 1] = fthr[sf]
                    cb[sdi, 2] = te
            else:
                bfrom[sdi] = bs
                buntil[sdi] = nu
                cb[sdi, 0] = bs
                cb[sdi, 1] = fthr[sf]
                cb[sdi, 2] = te
        has[best] = next_entry(t, p, kx + 1, i1, w0, gy, gc, gs, act, send, smin, smax, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
        cand[best, :] = res
    return nout
