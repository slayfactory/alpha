#!/usr/bin/env python3
"""TK-1125 H8 kernel: the combined kernel of the wick-only pieces, one event merge over all rungs of both sides (the structure of `wick_h1_kernel.machines5`), with
  * the rung level of a second = `lbase[side, s] - side x depth x lunit[side, s]` (`wick_burst_kernel.machines4`): v2 rows lbase = the live centre, lunit = the live sigma (equals `machines3`);
    H6 rows lbase = the 10-s running extreme, lunit = V10 (the fastest 1-s range of the last 10 s), dfloor = the coin's own floor;
  * H1 part (a): NO RE-ARM while the burst is alive (block from te + lat to the fade second + lat, state carried across windows in `cb`) - the block code of `machines5` unchanged;
  * H2 first-fill guard (`gmode` 1): a BUY entry that opens a NEW STACK (no accepted buy fill of the coin within `gap` ms before it; `lb` carries the last buy fill time across windows) needs the H2 phase guard G1
    (the ~10-min centre is not falling over the last 300 s, `g1[s]`, prints before the second only) at its placement second; a refused entry is not filled and the rung is scanned again from the next second (the H2 mask semantics:
    a disarmed second places no order). Later buys of a stack and every sell are never guarded. gmode 0 = no guard;
  * `rung_on[key]` (key = side x rungs + rung): a rung that is off is never armed (the H6 per-coin rung rule, set by the caller at the window start from the coin's own earlier fills).
With block = 0, gmode = 0 and all rungs on this kernel equals `machines3` (v2 rows) / `machines4` (H6 rows) fill for fill (reconcile in the run). The exit is `wick_h1_kernel.exit_trade5` (tpull NaN = the v2 / v3 exit: a maker at the
live centre, re-pegged every grid second, no clock). Out columns (13): vid, side, rung, t_in, p_in, t_out, p_out, how, net, level, centre, fade_ms, sigma-or-unit at the fill second."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round
from wick_h1_kernel import BIG, exit_trade5, fade_sec


@numba.njit(cache=True)
def next_entry8(t, p, i, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sd, sdi, d, tick, mode, f, lat, turn, twait, strict, res):
    """The first fill of the rung (side sd, depth multiple d) scanning the prints from i: `wick_burst_kernel.machines4` for one rung up to its first fill (a fresh scan at i = the state after an exit).
    res = (entry print, entry price, fee flag 0 maker / 1 taker, level, centre, target, unit at the fill second); False when there is none before i1."""
    n = t.shape[0]
    ns = gc.shape[0]
    half = 0.5 * tick
    touched = False
    tt = 0.0
    ext = 0.0
    c0 = 0.0
    L0 = 0.0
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
        L = 0.0
        if not touched:
            un = lunit[sdi, s]
            bs = lbase[sdi, s]
            ss = gs[s]
            if ss != ss or (strict == 1 and (un != un or bs != bs or un <= 0.0)):          # strict = 1: the burst rows of `machines4` (a NaN / non-positive unit has no rung); 0: the v2 rows of `machines3` (only a NaN sigma has none)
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
                tgt = tick_round(L + f * (cc - L), sd, tick)
                res[0] = i
                res[1] = L
                res[2] = 0.0
                res[3] = L
                res[4] = cc
                res[5] = tgt
                res[6] = un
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
                        tgt = tick_round(L0 + f * (c0 - L0), sd, tick)
                        if sd * (tgt - p[j]) > half:
                            res[0] = j
                            res[1] = p[j]
                            res[2] = 1.0
                            res[3] = L0
                            res[4] = c0
                            res[5] = tgt
                            res[6] = un0
                            return True
                elif t[i] - tt > twait:
                    touched = False
                i += 1
    return False


@numba.njit(cache=True)
def machines8(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, rung_on, tick, mode, f, vid, lat, turn, twait, strict, block, gmode, g1, gap, fstat, fthr, cb, lb, out, nout):
    """All rungs of both sides (ladder = the depth multiples, the same on both sides), fills taken in time order. cb (2, 3) = the H1 block state carried per side; lb (1,) = the time of the last accepted BUY fill of the coin
    (NaN = none), carried across the coin's windows; g1 (int8 per grid second) = the H2 phase guard; rung_on (2 x nr, bool) = which rungs are armed. At the end cb and lb hold the state for the next window."""
    n = t.shape[0]
    ns = gc.shape[0]
    nr = ladder.shape[0]
    nk = 2 * nr
    cand = np.zeros((nk, 7))
    has = np.zeros(nk, np.bool_)
    res = np.zeros(7)
    for key in range(nk):
        if not rung_on[key]:
            continue
        sd = 1.0 if key < nr else -1.0
        sdi = 0 if key < nr else 1
        has[key] = next_entry8(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sd, sdi, ladder[key % nr], tick, mode, f, lat, turn, twait, strict, res)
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
            has[best] = next_entry8(t, p, j, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sd, sdi, ladder[r], tick, mode, f, lat, turn, twait, strict, res)
            cand[best, :] = res
            continue
        if gmode == 1 and sdi == 0:
            lbt = lb[0]
            if not (lbt == lbt and te - lbt < gap):           # the first buy of a new stack: the phase guard at the placement second decides
                sg = int((te - lat - w0) // STEP)
                if sg < 0:
                    sg = 0
                if sg >= ns:
                    sg = ns - 1
                if g1[sg] == 0:
                    j = int(send[sg])
                    if j <= ie:
                        j = ie + 1
                    if j >= i1:
                        has[best] = False
                        continue
                    has[best] = next_entry8(t, p, j, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sd, sdi, ladder[r], tick, mode, f, lat, turn, twait, strict, res)
                    cand[best, :] = res
                    continue
        entry_p = cand[best, 1]
        fee_in = MK if cand[best, 2] == 0.0 else TK
        kx, xp, how, net = exit_trade5(t, p, n, ie, entry_p, cand[best, 5], sd, fee_in, tick, lat, f, cand[best, 3], gc, w0, fstat, fthr, np.nan)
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
            out[nout, 12] = cand[best, 6]
        nout += 1
        if sdi == 0:
            lb[0] = te
        if block == 1 and fthr[sf] == fthr[sf]:
            nu = (w0 + fs * STEP + lat) if fs >= 0 else BIG
            bs2 = te + lat
            if te < buntil[sdi]:
                if nu > buntil[sdi]:
                    buntil[sdi] = nu
                    cb[sdi, 0] = bfrom[sdi]
                    cb[sdi, 1] = fthr[sf]
                    cb[sdi, 2] = te
            else:
                bfrom[sdi] = bs2
                buntil[sdi] = nu
                cb[sdi, 0] = bs2
                cb[sdi, 1] = fthr[sf]
                cb[sdi, 2] = te
        has[best] = next_entry8(t, p, kx + 1, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sd, sdi, ladder[r], tick, mode, f, lat, turn, twait, strict, res)
        cand[best, :] = res
    return nout
