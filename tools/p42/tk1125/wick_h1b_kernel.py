#!/usr/bin/env python3
"""TK-1125 H1b kernel: the H1 kernel (`wick_h1_kernel.machines5`) with a block that reads the STATE of the same-side stack in the moment, and not the tape alone.

block = 0   no block (v2 rule a).
block = 1   the H1 rule (a), unchanged: from the first same-side fill + lat until the tape of the burst has faded (the control: reproduces the stored H1 fills).
block = 2   H1b: a candidate fill of a side at te is NOT taken when, at the decision time td = te - lat (the cancel needs lat to arrive), the same-side stack is UNDER WATER and the tape is ALIVE:
              stack = the same-side positions open at td (filled at or before td, their exit after td);
              under water = the sum over them of sd * (mark - entry) / entry < 0, mark = the last print BEFORE td;
              alive = at least one of them has a burst that has not faded at td (the fade second, the same definition as H1: the tape up to the decision only).
            A stack that has closed (its targets were reached) or is above water takes the candidate: the re-arm after a bounce stands inside a long burst.
block = 3   as 2, and the oldest open position of the stack is at least `agemin` old at td (agemin = the coin's own p50 hold: a stack that has stayed open longer than half of the coin's own positions do);
            agemin NaN = not measured = no block.
A blocked rung is armed fresh: the scan restarts at the next grid second (a new touch is needed).
STATE ACROSS WINDOWS (the verifier's finding on H1, where the block was reset at each window start): `bst` (bfrom x2, buntil x2) and the stack arrays + `st[0]` = the number of stored positions are passed in and
updated in place, so a stack or a block that is still open at the end of a window is still there at the start of the next window of the same coin; the caller prunes the closed ones and caps a block at the end of the tape of the window.
`tpull` and the exit are those of `wick_h1_kernel.exit_trade5` (pull of the resting target to the nearest bounce when the burst is still alive tpull ms after the fill).
block = 0 and tpull = NaN reproduces `wick_kernel.machines3` (v2 rule a); block = 1 with the same tpull reproduces `wick_h1_kernel.machines5`."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from wick_h1_kernel import BIG, exit_trade5, fade_sec, next_entry


@numba.njit(cache=True)
def stack_state(t, p, td, sd, npos, pside, pte, pep, ptx, pfd):
    """(open positions, sum of the returns in bps of the open same-side positions at td, any burst alive at td, age of the oldest open position in ms) at the decision time td, from prints before td and from the fills made by td."""
    mi = int(np.searchsorted(t, td)) - 1
    cnt = 0
    ret = 0.0
    alive = False
    age = 0.0
    if mi < 0:
        return cnt, ret, alive, age
    mark = p[mi]
    for m in range(npos):
        if pside[m] == sd and pte[m] <= td and ptx[m] > td:
            cnt += 1
            ret += sd * (mark - pep[m]) / pep[m] * 1e4
            if pfd[m] > td:
                alive = True
            if td - pte[m] > age:
                age = td - pte[m]
    return cnt, ret, alive, age


@numba.njit(cache=True)
def machines6(t, p, i0, i1, w0, gy, gc, gs, act, send, smin, smax, ladder, tick, mode, f, vid, lat, turn, twait, block, bdelay, agemin, tpull, fstat, fthr, bst, pside, pte, pep, ptx, pfd, st, out, nout):
    """All rungs of both sides, fills taken in time order. out rows: vid, sd, rung, t_in, p_in, t_out, p_out, how, net, level, centre, fade_ms (te -> start of the fade second, NaN = never / no reference), tpull,
    n_open (the same-side stack at td), ret_bps (its sum of returns at td)."""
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
    bfrom = bst[0:2]
    buntil = bst[2:4]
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
        if block == 1 and te >= bfrom[sdi] and te < buntil[sdi]:
            j = int(np.searchsorted(t, buntil[sdi]))
            if j >= i1:
                has[best] = False
                continue
            has[best] = next_entry(t, p, j, i1, w0, gy, gc, gs, act, send, smin, smax, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
            cand[best, :] = res
            continue
        td = te - lat
        cnt, ret, alive, age = stack_state(t, p, td, sd, npos, pside, pte, pep, ptx, pfd)
        if block >= 2 and cnt > 0 and ret < 0.0 and alive and (block == 2 or (agemin == agemin and age >= agemin)):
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
            out[nout, 11] = fade_ms
            out[nout, 12] = tpull
            out[nout, 13] = cnt
            out[nout, 14] = ret
        if npos < pcap:
            pside[npos] = sd
            pte[npos] = te
            pep[npos] = entry_p
            ptx[npos] = t[kx]
            pfd[npos] = (w0 + fs * STEP) if fs >= 0 else (BIG if fthr[sf] == fthr[sf] else 0.0)      # no reference = the life of the burst is not measured = not alive (as H1: no reference, no rule)
            npos += 1
            st[0] = npos
        else:
            st[1] += 1
        nout += 1
        if block == 1 and fthr[sf] == fthr[sf] and bdelay == bdelay:
            nu = (w0 + fs * STEP + lat) if fs >= 0 else BIG
            bs = te + lat
            if bdelay > lat:
                bs = te + bdelay
            if te < buntil[sdi]:
                if nu > buntil[sdi]:
                    buntil[sdi] = nu
            else:
                bfrom[sdi] = bs
                buntil[sdi] = nu
        has[best] = next_entry(t, p, kx + 1, i1, w0, gy, gc, gs, act, send, smin, smax, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
        cand[best, :] = res
    return nout
