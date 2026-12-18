#!/usr/bin/env python3
# TK-1125 P1b: VERBATIM COPY of wick_p1a_kernel.py at the P1a branch t3/grid-phase-step-noise-band @ f2ad68351 (P1a is not on the base of P1b; a copy under another name cannot collide with it).
# P1b uses `machines_p1a` with gprice = 1 (ONE ORDER PER PRICE, across the coin's windows through the ledger) and reentry = 0 (NO RE-ENTRY), the same base rules as P1a, so that the P1a noise band applies.
# When P1a lands, delete this copy and import wick_p1a_kernel (one import line of wick_p1b.py).
"""TK-1125 P1a kernel: the h6c ladder with ONE ORDER PER PRICE and NO RE-ENTRY, and a grid filter whose step, gain and time constants are arguments.
Owner: «по калману и шагу сказать нечего кроме того что не великоват ли шаг» · «от секунды до секунды это что значит? почему не по ивентам?» · «одна заявка на цену … бессмысленно по 2 или 3 на одну цену» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная»

`machines_p1a` is `wick_n1_kernel.machines_n1` with the rule fixed to the far one (the live-centre exit: `wick_k8_kernel.exit_k8` with take = stop = 0 = `wick_kernel.exit_trade3`) and two switches:
  gprice = 1   ONE ORDER PER PRICE (N1 guard 8): a rung whose fill price equals the entry price of a same-side position of the coin that is still open is not filled; the refused rung is re-armed at the next decision second.
               The open positions include the ones of the coin's EARLIER windows (`lg_t`, `lg_p`, `lg_n`: exit time, entry price, count per side).
  reentry = 0  NO RE-ENTRY: a rung is filled at most once per window; after its fill (and its exit) it is not armed again. reentry = 1 re-arms at the print after the exit, as `machines4` / `machines_n1` do.
gprice = 0, reentry = 1, empty ledger = `machines_n1` with gm = 0 fill by fill (the unit test); gprice = 1, reentry = 1 = gm = 8.
`grid_filter_p` is `coin_fit.grid_filter` with the step, the gain and the time constants as arguments (equal to it at step 1000, kg 0.05, cl 4, nw 1800, smin 300, rec 10).
out columns (18, as machines_n1): vid, sd, rung, t_in, p_in, t_out, p_out, how, net, level, centre, sigma, unit, rule (0), mfe, mae, t_res, nmsg."""
import numba
import numpy as np

from coin_fit import MK, STEP, TK
from wick_k8_kernel import exit_k8
from wick_h9_kernel import next_entry_b

KMAX = 64


@numba.njit(cache=True)
def grid_filter_p(t, p, w0, ns, step, kg, cl, nw, smin, rec):
    """y[s] = the last print before u_s = w0 + step s; c[s] = the Kalman centre after y[s]; sg[s] = sigma known at u_s (NaN before smin steps). nw = the sigma window in steps, rec = the steps between two recomputations of sigma. Causal."""
    n = t.shape[0]
    y = np.empty(ns + 1)
    c = np.empty(ns + 1)
    sg = np.full(ns + 1, np.nan)
    inn = np.zeros(ns + 1)
    j = 0
    last = p[0]
    for s in range(ns + 1):
        u = w0 + s * step
        while j < n and t[j] < u:
            last = p[j]
            j += 1
        y[s] = last
    c[0] = y[0]
    sig = np.nan
    for s in range(1, ns + 1):
        e = y[s] - c[s - 1]
        inn[s] = abs(e)
        if s >= smin:
            if s % rec == 0 or sig != sig:
                lo = max(1, s - nw + 1)
                sig = 1.4826 * np.median(inn[lo:s + 1])
            fl = 2e-4 * c[s - 1]
            sg[s] = sig if sig > fl else fl
            lim = cl * sg[s]
            if e > lim:
                e = lim
            elif e < -lim:
                e = -lim
        c[s] = c[s - 1] + kg * e
    return y, c, sg


@numba.njit(cache=True)
def machines_p1a(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, ladder, tick, mode, f, vid, prm, gprice, reentry, lg_t, lg_p, lg_n, out, nout, nrej):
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
    op_to = np.zeros((2, KMAX))                                    # open positions per side: exit time, entry price
    op_pin = np.zeros((2, KMAX))
    op_n = np.zeros(2, np.int64)
    for sdi in range(2):
        for q in range(min(int(lg_n[sdi]), KMAX)):
            op_to[sdi, q] = lg_t[sdi, q]
            op_pin[sdi, q] = lg_p[sdi, q]
        op_n[sdi] = min(int(lg_n[sdi]), KMAX)
    for key in range(nk):
        sdi0 = 0 if key < nr else 1
        sd0 = 1.0 if sdi0 == 0 else -1.0
        has[key] = next_entry_b(t, p, i0, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi0, sd0, ladder[key % nr], tick, mode, f, lat, turn, twait, res)
        cand[key, :] = res
    cap = out.shape[0]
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
        entry_p = cand[best, 1]
        fee_in = MK if cand[best, 2] == 0.0 else TK
        unit = cand[best, 7]
        m = 0
        for q in range(op_n[sdi]):
            if op_to[sdi, q] > te:
                op_to[sdi, m] = op_to[sdi, q]
                op_pin[sdi, m] = op_pin[sdi, q]
                m += 1
        op_n[sdi] = m
        refuse = 0
        if gprice == 1:
            for q in range(m):
                if abs(op_pin[sdi, q] - entry_p) < 0.5 * tick:
                    refuse = 3
            if refuse != 0:
                nrej[0] += 1
        if refuse != 0:
            s2 = int((te - lat - w0) // STEP)
            if s2 < 0:
                s2 = 0
            if s2 >= ns:
                s2 = ns - 1
            jn = int(send[s2])
            if jn <= ie:
                jn = ie + 1
            has[best] = next_entry_b(t, p, jn, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
            cand[best, :] = res
            continue
        kx, xp, how, net, mfe, mae, nmsg = exit_k8(t, p, n, ie, entry_p, cand[best, 5], sd, fee_in, tick, lat, timeout, live, f, cand[best, 3], gc, w0, tlat, 0.0, 0.0)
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
            out[nout, 12] = unit
            out[nout, 13] = 0
            out[nout, 14] = mfe
            out[nout, 15] = mae
            out[nout, 16] = t[kx]
            out[nout, 17] = nmsg
        if op_n[sdi] < KMAX and nout < cap:
            op_to[sdi, op_n[sdi]] = t[kx]
            op_pin[sdi, op_n[sdi]] = entry_p
            op_n[sdi] += 1
        nout += 1
        if reentry == 1:
            has[best] = next_entry_b(t, p, kx + 1, i1, w0, gy, gc, gs, lbase, lunit, dfloor, act, send, smin, smax, sdi, sd, ladder[r], tick, mode, f, lat, turn, twait, res)
            cand[best, :] = res
        else:
            has[best] = False
    return nout
