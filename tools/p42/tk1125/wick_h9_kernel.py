#!/usr/bin/env python3
"""TK-1125 H9 kernel: the same-side stack of the h6c ladder is decided in the moment, per coin.
Owner: «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «Какая просадка на каждой монете … Макс убыток … Сколько лоссов подряд».

`wick_burst_kernel.machines4` (the h6c ladder: the rung of a second sits j x V_10 beyond the 10-s running extreme, the coin's own floor, exit at the live Kalman centre, 4 ms) restructured as an event merge over the 2 x 10 rungs, as
`wick_h1_kernel.machines5` / `wick_h1b_kernel.machines6` do for the fixed-sigma rungs, so that the rungs of a side can be coupled. The rung scan (`next_entry_b`) is the body of `machines4` for ONE rung up to its first fill; the exit is
`wick_kernel.exit_trade3` with the arguments of `machines4`. block = 0, capk = 0 reproduces `machines4` (the h6c fills, fill by fill: the reconcile in the run).
block = 1  the H1 rule as landed (`machines5`): a same-side fill opens a block from te + lat until the tape of the burst has FADED (fstat <= fthr, the coin's own 3 x mean of the 10-s notional, prints before the second only); a rung that
           would fill inside the block is not filled and is armed fresh at the fade second + lat. The block state is carried across the windows of a coin (`cb`).
capk > 0   a cap on the open positions of a side: a candidate fill of a side at te is NOT taken when at td = te - lat (the cancel needs lat to arrive; fills inside lat stand) the coin already has capk or more positions of that side open
           (filled at or before td, closed after td: the state of the moment, prints and fills before td only; the earlier windows of the coin included). The rung is armed fresh: the scan restarts at the next grid second (a new touch is needed).
The two rules are coded to be run alone; both set is allowed (the block is checked first)."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from levers import tick_round
from wick_h1_kernel import BIG, fade_sec
from wick_kernel import exit_trade3


@numba.njit(cache=True)
def next_entry_b(t, p, i, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, d, tick, mode, f, lat, turn, twait, res):
    """The first fill of the rung (side sdi / sd, multiple d of the burst unit) scanning the prints from i, a fresh scan (nothing touched) = the state `machines4` has after an exit.
    res = (entry print, entry price, fee flag 0 maker / 1 taker, level, centre, target, sigma, unit); False when there is none before i1."""
    n = t.shape[0]
    ns = gc.shape[0]
    half = 0.5 * tick
    touched = False
    tt = 0.0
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
                tgt = tick_round(L + f * (cc - L), sd, tick)
                res[0] = i
                res[1] = L
                res[2] = 0.0
                res[3] = L
                res[4] = cc
                res[5] = tgt
                res[6] = ss
                res[7] = un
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
                        tgt = tick_round(L0 + f * (c0 - L0), sd, tick)
                        if sd * (tgt - p[j]) > half:
                            res[0] = j
                            res[1] = p[j]
                            res[2] = 1.0
                            res[3] = L0
                            res[4] = c0
                            res[5] = tgt
                            res[6] = sg0
                            res[7] = un0
                            return True
                elif t[i] - tt > twait:
                    touched = False
                i += 1
    return False


@numba.njit(cache=True)
def count_open(npos, pside, pte, ptx, td, sd):
    """The same-side positions open at the decision time td: filled at or before td, closed after td."""
    cnt = 0
    for m in range(npos):
        if pside[m] == sd and pte[m] <= td and ptx[m] > td:
            cnt += 1
    return cnt


@numba.njit(cache=True)
def machines7(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, mode, f, vid, prm, nofade, block, capk, fstat, fthr, cb, pside, pte, ptx, st, out, nout):
    """All rungs of both sides, the fills taken in time order. lbase, lunit (2, ns) as `machines4`. cb (2, 3) = the H1 block state carried from the coin's earlier windows (block start ms, fade threshold, fill time; NaN = none).
    pside / pte / ptx + st (0 = positions stored, 1 = overflow, 2 = candidates blocked by the H1 block, 3 = candidates blocked by the cap) = the coin's stack, updated in place and carried across the windows.
    out rows: vid, sd, rung, t_in, p_in, t_out, p_out, how, net, level, centre, sigma, unit, n_open (the same-side open positions at td)."""
    n = t.shape[0]
    ns = gc.shape[0]
    nr = ladder.shape[0]
    nk = 2 * nr
    lat = prm[0]
    timeout = prm[1]
    turn = prm[3]
    live = 1 if prm[7] > 0 else 0
    tlat = 1 if prm[10] > 0 else 0
    twait = 600_000.0 if prm[10] > 0 else timeout
    cand = np.zeros((nk, 8))
    has = np.zeros(nk, np.bool_)
    res = np.zeros(8)
    for key in range(nk):
        sdi0 = 0 if key < nr else 1
        sd0 = 1.0 if sdi0 == 0 else -1.0
        has[key] = next_entry_b(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi0, sd0, ladder[key % nr], tick, mode, f, lat, turn, twait, res)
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
    cap = out.shape[0]
    pcap = pside.shape[0]
    npos = int(st[0])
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
        td = te - lat
        if block == 1 and te >= bfrom[sdi] and te < buntil[sdi]:
            st[2] += 1
            j = int(np.searchsorted(t, buntil[sdi]))
            if j >= i1:
                has[best] = False
                continue
            has[best] = next_entry_b(t, p, j, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
            cand[best, :] = res
            continue
        cnt = count_open(npos, pside, pte, ptx, td, sd)
        if capk > 0 and cnt >= capk:
            st[3] += 1
            s = int((te - lat - w0) // STEP)
            if s < 0:
                s = 0
            if s >= ns:
                s = ns - 1
            j = int(send[s])
            if j <= ie:
                j = ie + 1
            if j >= i1:
                has[best] = False
                continue
            has[best] = next_entry_b(t, p, j, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
            cand[best, :] = res
            continue
        entry_p = cand[best, 1]
        fee_in = MK if cand[best, 2] == 0.0 else TK
        kx, xp, how, net = exit_trade3(t, p, n, ie, entry_p, cand[best, 5], sd, fee_in, tick, lat, timeout, live, f, cand[best, 3], gc, w0, tlat, nofade, nofade)
        if nout < cap:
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
            out[nout, 11] = cand[best, 6]
            out[nout, 12] = cand[best, 7]
            out[nout, 13] = cnt
        nout += 1
        if npos < pcap:
            pside[npos] = sd
            pte[npos] = te
            ptx[npos] = t[kx]
            npos += 1
            st[0] = npos
        else:
            st[1] += 1
        if block == 1:
            sf = int((te - lat - w0) // STEP)
            if sf < 0:
                sf = 0
            if sf >= ns:
                sf = ns - 1
            if fthr[sf] == fthr[sf]:
                fs = fade_sec(fstat, fthr, sf, ns)
                nu = (w0 + fs * STEP + lat) if fs >= 0 else BIG
                bs = te + lat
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
        has[best] = next_entry_b(t, p, kx + 1, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
        cand[best, :] = res
    return nout
