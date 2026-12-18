#!/usr/bin/env python3
"""TK-1125 P7 (kernel): `wick_r3_kernel.gen_r3` with the exit rule as an argument. The engine state (target guard, GATE, one order per price across windows, CAP, re-entry (a)) and the refusal order are `gen_r3`'s, line by line;
the only change is the walker: `wick_e2_kernel.walk_rule2` with the parameter row `rp` (NP2 = 16) instead of `walk_rule` with zeros. rp all 0 = the centre exit = `gen_r3` fill by fill (the unit test of `test_wick_p7.py`);
rp[10] = 1, rp[11] = L = the centre FROZEN at the leg start, L seconds before the decision second (E2's `ctrfrzLs`): the resting limit sits at gc[decision second - L] for the whole life, no stop, no time-out, a position the target never reaches is closed at the end of the window's tape (how 3).
The ledger of the coin's open positions carries the exit time of every fill, so under a frozen centre a position stays in the one-price check and in the cap for as long as the exit takes (up to the end of the tape).
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!» · «повторный вход - не знаю» (re-entry stays a measured column, never in a recommended cell).
nrej = (target guard, gate, one price, cap). out rows (NOUT = 20) as `gen_r3`."""
import numba
import numpy as np

from coin_fit import STEP
from wick_e2_kernel import walk_rule2
from wick_h9_kernel import next_entry_b

NOUT = 20


@numba.njit(cache=True)
def gen_p7(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, lat, turn, twait, led_t, led_p, led_s, led_n,
           r10a, r60a, share_min, cap_n, cap_mode, reentry, rp, out, nrej):
    n = t.shape[0]
    ns = gc.shape[0]
    nr = ladder.shape[0]
    nk = 2 * nr
    has = np.zeros(nk, np.bool_)
    ck = np.zeros((nk, 8))
    nth = np.zeros(nk, np.int64)
    res = np.zeros(8)
    nan = np.nan
    for key in range(nk):
        sdi0 = 0 if key < nr else 1
        sd0 = 1.0 if sdi0 == 0 else -1.0
        has[key] = next_entry_b(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi0, sd0, ladder[key % nr], tick, 0, 1.0, lat, turn, twait, res)
        ck[key, :] = res
    nc = 0
    while True:
        best = -1
        bi = n + 5
        for key in range(nk):
            if has[key] and int(ck[key, 0]) < bi:
                bi = int(ck[key, 0])
                best = key
        if best < 0:
            break
        sdi = 0 if best < nr else 1
        sd = 1.0 if sdi == 0 else -1.0
        r = best % nr
        ie = bi
        te = t[ie]
        entry_p = ck[best, 1]
        dist = sd * (ck[best, 4] - entry_p)
        sf = int((te - lat - w0) // STEP)
        if sf < 0:
            sf = 0
        if sf >= ns:
            sf = ns - 1
        share = np.nan
        if r60a[sf] > 0.0:
            share = r10a[sf] / r60a[sf]
        refuse = 0                                                 # 1 target guard, 2 one price, 3 cap, 4 gate
        nsame = 0
        if dist <= 0.0:
            refuse = 1
            nrej[0] += 1
        elif share_min > 0.0 and share < share_min:
            refuse = 4
            nrej[1] += 1
        else:
            m = 0
            for q in range(led_n[0]):                              # open positions of the coin at te (an exit time <= te is closed); the ledger is pruned as it is read
                if led_t[q] > te:
                    led_t[m] = led_t[q]
                    led_p[m] = led_p[q]
                    led_s[m] = led_s[q]
                    m += 1
            led_n[0] = m
            for q in range(m):
                if led_s[q] == sd:
                    nsame += 1
                    if abs(led_p[q] - entry_p) < 0.5 * tick:
                        refuse = 2
            if refuse == 2:
                nrej[2] += 1
            elif cap_n > 0 and nsame >= cap_n:
                refuse = 3
                nrej[3] += 1
        if refuse == 4 or (refuse == 3 and cap_mode == 0):         # dropped, not re-armed
            has[best] = False
            continue
        if refuse != 0:                                            # re-armed at the next decision second
            jn = int(send[sf])
            if jn <= ie:
                jn = ie + 1
            has[best] = next_entry_b(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, 0, 1.0, lat, turn, twait, res)
            ck[best, :] = res
            continue
        kx, xp, how, net, mfe, mae, cutf = walk_rule2(t, p, n, ie, entry_p, sd, tick, lat, gc, w0, ck[best, 3], ck[best, 5], dist, ck[best, 7], sf, nan, nan, nan, rp)
        if nc < out.shape[0]:
            out[nc, 0] = r
            out[nc, 1] = sd
            out[nc, 2] = ie
            out[nc, 3] = te
            out[nc, 4] = entry_p
            out[nc, 5] = ck[best, 3]
            out[nc, 6] = ck[best, 4]
            out[nc, 7] = ck[best, 6]
            out[nc, 8] = ck[best, 7]
            out[nc, 9] = ck[best, 5]
            out[nc, 10] = sf
            out[nc, 11] = kx
            out[nc, 12] = t[kx]
            out[nc, 13] = how
            out[nc, 14] = net
            out[nc, 15] = mfe
            out[nc, 16] = mae
            out[nc, 17] = nth[best]
            out[nc, 18] = share
            out[nc, 19] = nsame
        nc += 1
        if led_n[0] < led_t.shape[0]:
            led_t[led_n[0]] = t[kx]
            led_p[led_n[0]] = entry_p
            led_s[led_n[0]] = sd
            led_n[0] += 1
        if reentry == 1 and int(how) == 0:                         # reading (a): the same rung re-armed at the next print after a centre exit
            nth[best] += 1
            has[best] = next_entry_b(t, p, kx + 1, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, 0, 1.0, lat, turn, twait, res)
            ck[best, :] = res
        else:
            has[best] = False                                      # no re-entry of a freed rung
    return nc
