#!/usr/bin/env python3
"""TK-1125 R3: the stack cap and the re-entry on the E1 composed base (kernel; the 1-s grid clock, the centre exit, maker 0.014 %, taker 0.035 %, 4 ms).
Owner: «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «повторный вход - не знаю» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «одна заявка на цену … бессмысленно по 2 или 3 на одну цену».

`gen_r3` is `wick_e1_kernel.gen_candidates` with the engine state of the critic's run plan R3 (the cap and the re-entry change the engine state, so they are not flags):
  order of the refusals of one fill, at its entry ms:  target guard (dist <= 0)  ->  GATE (approach share R10 / R60 of the decision second < share_min)  ->  one order per price (the coin's open positions across windows)  ->  CAP
  gate          refused = dropped, the rung is freed and not re-armed (the model of R0 / E1's flags, so that the gate cell is the R0 cell); share_min = 0 is no gate; share = NaN (R60 <= 0) is kept (as `~(share < th)` in E1)
  one price     refused, the rung is re-armed at the next decision second (the base)
  cap           `cap_n` = at most that many same-side positions of the coin open at the entry ms, counted over the open ledger of the coin ACROSS windows (0 = none).
                cap_mode 1: the refused rung is re-armed at the next decision second (the engine: a standing order waits for a free slot); cap_mode 0: dropped, not re-armed (the model of E1's cap flags, the critic's cap 4 line)
  re-entry (a)  reentry = 1: after a CENTRE exit (how 0) the same rung is re-armed at the next print (the price returned, a new spike) and its next fill goes through the SAME refusals as a first fill (target guard, gate, one price, cap);
                reentry = 0: every rung fills at most once per window (the E1 base). Re-entry stays a test reading; reading (b) (after a take / stop) does not exist here: the exit is the centre exit only.
Every accepted fill is walked once with the centre exit (`walk_rule` with every parameter 0) and enters the ledger with its exit time.
nrej = (target guard, gate, one price, cap). out rows (NOUT): rung, side, ie, t_in, entry price, level, centre, sigma, unit, target, decision second, exit index, exit time, how, net bps, mfe bps, mae bps, nth fill of the rung, approach share, same-side positions open at the entry."""
import numba
import numpy as np

from coin_fit import STEP
from wick_e1_kernel import NP, walk_rule
from wick_h9_kernel import next_entry_b

NOUT = 20


@numba.njit(cache=True)
def gen_r3(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, lat, turn, twait, led_t, led_p, led_s, led_n,
           r10a, r60a, share_min, cap_n, cap_mode, reentry, out, nrej):
    n = t.shape[0]
    ns = gc.shape[0]
    nr = ladder.shape[0]
    nk = 2 * nr
    has = np.zeros(nk, np.bool_)
    ck = np.zeros((nk, 8))
    nth = np.zeros(nk, np.int64)
    res = np.zeros(8)
    zero = np.zeros(NP)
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
        kx, xp, how, net, mfe, mae, cutf = walk_rule(t, p, n, ie, entry_p, sd, tick, lat, gc, w0, ck[best, 3], ck[best, 5], dist, ck[best, 7], zero)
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
